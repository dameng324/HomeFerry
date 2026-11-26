use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::private;

const MANIFEST: &str = "homeferry-backup.json";
const DATABASES: [&str; 2] = ["xiaomi-session.redb", "hap.redb"];
const FORMAT: u32 = 1;
const MAX_MANIFEST: u64 = 4096;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: u32,
    version: String,
    created_at: u64,
    databases: BTreeMap<String, String>,
}

pub(crate) fn command(state: &Path, args: &[std::ffi::OsString]) -> io::Result<()> {
    match args {
        [verb, path] if verb == "backup" => {
            let backup = create(state, Path::new(path))?;
            describe(&backup);
            println!("Backup created. Keep the directory private.");
        }
        [verb, path] if verb == "inspect-backup" => describe(&inspect(Path::new(path))?),
        [verb, path, confirm] if verb == "restore" && confirm == OsStr::new("--confirm") => {
            restore(Path::new(path), state)?;
            println!(
                "Restore complete. Start HomeFerry using this state directory after stopping the original instance."
            );
        }
        _ => {
            return Err(io::Error::other(
                "Usage: homeferry backup <directory> | inspect-backup <directory> | restore <directory> --confirm. Restore uses a new HOMEFERRY_STATE_DIR.",
            ));
        }
    }
    Ok(())
}

fn describe(manifest: &Manifest) {
    println!(
        "HomeFerry backup format {} from version {}. Created at Unix time {}.",
        manifest.format, manifest.version, manifest.created_at
    );
    if manifest.databases.contains_key("hap.redb") {
        println!(
            "Contains Apple Home pairing material, bridge identity and accessory allocations."
        );
    }
    println!(
        "Contains Xiaomi device selections and any saved Xiaomi authorization. Expired authorization requires a new scan."
    );
    println!(
        "Restore requires a new state directory. Keep the original directory until you verify the recovered bridge."
    );
}

fn create(state: &Path, destination: &Path) -> io::Result<Manifest> {
    // Keep shared read locks until both databases have been copied. The service opens them exclusively.
    let mut locks = Vec::new();
    for name in DATABASES {
        let path = state.join(name);
        match private::validate_file(&path) {
            Ok(()) => locks.push((name, open_database(&path)?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound && name == "hap.redb" => (),
            Err(error) => return Err(error),
        }
    }
    in_new_directory(destination, |destination| {
        let mut manifest = Manifest {
            format: FORMAT,
            version: env!("CARGO_PKG_VERSION").to_owned(),
            created_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            databases: BTreeMap::new(),
        };
        for &(name, _) in &locks {
            let source = state.join(name);
            let target = destination.join(name);
            copy_file(&source, &target)?;
            manifest
                .databases
                .insert(name.to_owned(), checksum(&target)?);
        }
        let mut file = private::create_file(&destination.join(MANIFEST))?;
        serde_json::to_writer_pretty(&mut file, &manifest).map_err(io::Error::other)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        Ok(manifest)
    })
}

fn inspect(source: &Path) -> io::Result<Manifest> {
    let metadata = fs::symlink_metadata(source)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(io::Error::other("Expected a backup directory"));
    }
    private::directory(source)?;
    let path = source.join(MANIFEST);
    private::validate_file(&path)?;
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_MANIFEST + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_MANIFEST {
        return Err(io::Error::other("Backup manifest exceeds the size limit"));
    }
    let manifest: Manifest =
        serde_json::from_slice(&bytes).map_err(|_| io::Error::other("Invalid backup manifest"))?;
    if manifest.format != FORMAT
        || !manifest.databases.contains_key(DATABASES[0])
        || manifest
            .databases
            .keys()
            .any(|name| !DATABASES.contains(&name.as_str()))
        || manifest.version.len() > 64
        || !manifest
            .version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-".contains(&b))
    {
        return Err(io::Error::other("Unsupported HomeFerry backup format"));
    }
    for (name, expected) in &manifest.databases {
        let path = source.join(name);
        private::validate_file(&path)?;
        let _database = open_database(&path)?;
        if checksum(&path)? != *expected {
            return Err(io::Error::other("Backup database checksum mismatch"));
        }
    }
    Ok(manifest)
}

fn restore(source: &Path, destination: &Path) -> io::Result<()> {
    let manifest = inspect(source)?;
    in_new_directory(destination, |destination| {
        for (name, expected) in manifest.databases {
            let target = destination.join(&name);
            copy_file(&source.join(name), &target)?;
            if checksum(&target)? != expected {
                return Err(io::Error::other("Backup changed during restore"));
            }
            open_database(&target)?;
        }
        Ok(())
    })
}

fn open_database(path: &Path) -> io::Result<redb::ReadOnlyDatabase> {
    redb::Database::builder().open_read_only(path).map_err(|error| {
        io::Error::other(match error {
            redb::DatabaseError::DatabaseAlreadyOpen => "Stop HomeFerry before copying its state",
            _ => "Cannot read the state database. Check file permissions and backup compatibility.",
        })
    })
}

fn in_new_directory<T>(path: &Path, write: impl FnOnce(&Path) -> io::Result<T>) -> io::Result<T> {
    private::create_directory(path).map_err(|error| {
        if error.kind() == io::ErrorKind::AlreadyExists {
            io::Error::new(error.kind(), "Choose a new directory for this operation")
        } else {
            error
        }
    })?;
    let result = write(path);
    if result.is_err() {
        let _ = fs::remove_dir_all(path);
    }
    result
}

fn copy_file(source: &Path, target: &Path) -> io::Result<()> {
    private::validate_file(source)?;
    let mut input = File::open(source)?;
    let mut output = private::create_file(target)?;
    io::copy(&mut input, &mut output)?;
    output.sync_all()
}

fn checksum(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = zeroize::Zeroizing::new([0; 8192]);
    loop {
        let count = file.read(&mut buffer[..])?;
        if count == 0 {
            return Ok(format!("{:x}", hash.finalize()));
        }
        hash.update(&buffer[..count]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_and_restore_preserve_state_and_reject_existing_or_corrupt_destinations() {
        let temp = tempfile::tempdir().unwrap();
        let state = temp.path().join("state");
        let archive = temp.path().join("backup");
        let recovered = temp.path().join("recovered");
        let live = private::database(&state, DATABASES[0]).unwrap();
        assert!(create(&state, &archive).is_err());
        assert!(!archive.exists());
        drop(live);
        drop(private::database(&state, DATABASES[1]).unwrap());
        create(&state, &archive).unwrap();
        restore(&archive, &recovered).unwrap();
        for name in DATABASES {
            assert_eq!(
                checksum(&state.join(name)).unwrap(),
                checksum(&recovered.join(name)).unwrap()
            );
        }
        assert_eq!(
            restore(&archive, &state).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let manifest = inspect(&archive).unwrap();
        let mut unsupported = manifest;
        unsupported.format = 42;
        fs::write(
            archive.join(MANIFEST),
            serde_json::to_vec(&unsupported).unwrap(),
        )
        .unwrap();
        assert!(restore(&archive, &recovered).is_err());
        unsupported.format = FORMAT;
        fs::write(
            archive.join(MANIFEST),
            serde_json::to_vec(&unsupported).unwrap(),
        )
        .unwrap();
        fs::write(archive.join(DATABASES[1]), b"broken database").unwrap();
        let invalid = temp.path().join("invalid");
        assert!(restore(&archive, &invalid).is_err());
        assert!(!invalid.exists());
    }
}
