use std::{fs, io, path::Path};

pub(crate) fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::getrandom(&mut bytes).map_err(|_| io::Error::other("OS randomness unavailable"))?;
    Ok(bytes)
}

/// Each deployment needs a private directory owned by the service account.
pub(crate) fn directory(directory: &Path) -> io::Result<()> {
    match create_directory(directory) {
        Ok(()) => (),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
        Err(error) => return Err(error),
    }
    let metadata = fs::symlink_metadata(directory)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() || !private_permissions(&metadata) {
        return Err(io::Error::other(
            "state directory must be private and not a symlink",
        ));
    }
    Ok(())
}

pub(crate) fn create_directory(directory: &Path) -> io::Result<()> {
    let builder = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = fs::DirBuilder::new();
            builder.mode(0o700);
            builder
        }
        #[cfg(windows)]
        fs::DirBuilder::new()
    };
    builder.create(directory)
}

pub(crate) fn validate_file(path: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || !private_permissions(&metadata) {
        return Err(io::Error::other(
            "expected a private regular file without symbolic links",
        ));
    }
    Ok(())
}

pub(crate) fn create_file(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

pub(crate) fn database(directory_path: &Path, filename: &str) -> io::Result<redb::Database> {
    directory(directory_path)?;
    let path = directory_path.join(filename);
    let access_error = |error: io::Error| {
        io::Error::new(
            error.kind(),
            format!(
                "Cannot access {filename} in HOMEFERRY_STATE_DIR ({error}). Check ownership, permissions and disk space."
            ),
        )
    };
    match create_file(&path) {
        Ok(file) => drop(file),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
        Err(error) => return Err(access_error(error)),
    }
    validate_file(&path).map_err(access_error)?;
    redb::Database::create(&path).map_err(|error| {
        let hint = match error {
            redb::DatabaseError::DatabaseAlreadyOpen => {
                "Stop the other HomeFerry process using this state directory."
            }
            _ => "Check permissions, disk space and database integrity.",
        };
        io::Error::other(format!(
            "Cannot open {filename} in HOMEFERRY_STATE_DIR. {hint}"
        ))
    })
}

#[cfg(unix)]
fn private_permissions(metadata: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o077 == 0
}

#[cfg(windows)]
fn private_permissions(_: &fs::Metadata) -> bool {
    // ACLs are inherited from the operator-provided private directory.
    true
}
