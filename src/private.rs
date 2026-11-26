use std::{fs, io, path::Path};

pub(crate) fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::getrandom(&mut bytes).map_err(|_| io::Error::other("OS randomness unavailable"))?;
    Ok(bytes)
}

/// Each deployment needs a private directory owned by the service account.
pub(crate) fn directory(directory: &Path) -> io::Result<()> {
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
    match builder.create(directory) {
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

pub(crate) fn database(directory_path: &Path, filename: &str) -> io::Result<redb::Database> {
    directory(directory_path)?;
    let path = directory_path.join(filename);
    let mut options = fs::OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options.open(&path) {
        Ok(file) => drop(file),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
        Err(error) => return Err(error),
    }
    let metadata = fs::symlink_metadata(&path)?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || !private_permissions(&metadata) {
        return Err(io::Error::other(
            "state database must be private and not a symlink",
        ));
    }
    redb::Database::create(&path)
        .map_err(|_| io::Error::other("cannot open private state database"))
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
