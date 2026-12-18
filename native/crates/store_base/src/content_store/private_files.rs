//! Unix permissions for content stores. SQLite uses the database mode for its journals.
//! The caller owns an existing parent directory. Rerail owns its database and the directories it allocates for cache data.

use std::fs;
use std::io;
use std::path::Path;

/// Retries a file mutation while Windows briefly refuses a handle held by an indexer, virus scanner, or a pending
/// deletion. Other errors and other platforms fail immediately. Two seconds, like the TS store's rename helper;
/// a permanently held file still fails with its original OS error rather than hiding a failed publication.
pub fn retry_held_file_io<T>(operation: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    retry_held_file_io_with(operation, cfg!(windows), std::thread::sleep)
}

fn retry_held_file_io_with<T>(
    mut operation: impl FnMut() -> io::Result<T>,
    windows: bool,
    mut pause: impl FnMut(std::time::Duration),
) -> io::Result<T> {
    for attempt in 0..=40 {
        match operation() {
            Err(error)
                if windows && matches!(error.raw_os_error(), Some(5 | 32 | 33)) && attempt < 40 =>
            {
                pause(std::time::Duration::from_millis(50));
            }
            outcome => return outcome,
        }
    }
    unreachable!("the last attempt always returns")
}

/// The files SQLite keeps beside a database, by the suffix it appends to the database's name.
#[cfg(unix)]
const JOURNAL_SUFFIXES: [&str; 3] = ["-wal", "-shm", "-journal"];

/// Creates a directory reserved for the cache (`0700`), and refuses one that group or world may write or search: the
/// files it holds are mapped (`rerail_blocks::mapped`).
pub fn prepare_cache_directory(path: &Path) -> io::Result<()> {
    rerail_blocks::mapped::make_folder(path)
}

/// Refuses a folder mapped files may not be in (`rerail_blocks::mapped::check_folder`): the launch's check.
pub fn check_mapped_folder(dir: &Path) -> io::Result<()> {
    rerail_blocks::mapped::check_folder(dir)
}

/// Prepares a database at a caller-supplied path. Only new parent directories get a mode here.
pub fn prepare(path: &Path) -> io::Result<()> {
    // SQLite maps the database (`mmap_size`): its folder the user's alone, refused otherwise (`rerail_blocks::mapped`).
    match path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        Some(folder) => rerail_blocks::mapped::make_folder(folder)?,
        None => rerail_blocks::mapped::check_folder_of(path)?,
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // The database is created here only when absent; an existing one is never opened by this code, because
        // closing any descriptor of it would drop the POSIX locks this process's other connections hold on it.
        if fs::symlink_metadata(path).is_err() {
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path)
            {
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        keep_private(path, false)?;
        for suffix in JOURNAL_SUFFIXES {
            let mut journal = path.as_os_str().to_owned();
            journal.push(suffix);
            keep_private(Path::new(&journal), false)?;
        }
    }
    Ok(())
}

/// Takes group and other read away from a regular file (to `0600`) this user owns, and refuses one another user owns
/// or group or world may write (a mapped file's rules, `rerail_blocks::mapped`). The path is judged with `lstat`, so a
/// symlink is left alone, and changed by path, never through a descriptor of its own: closing any descriptor of a
/// database file drops every POSIX lock this process holds on it, SQLite's included. A missing path is left alone.
#[cfg(unix)]
fn keep_private(path: &Path, directory: bool) -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied
            ) =>
        {
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    if metadata.is_file() {
        // SAFETY: `geteuid` reads the process's effective user id; it cannot fail and touches no memory.
        if metadata.uid() != unsafe { libc::geteuid() } {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "{}: a mapped database of user {}, not this user's",
                    path.display(),
                    metadata.uid()
                ),
            ));
        }
        if metadata.mode() & 0o022 != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "{}: a mapped database of mode {:o}: group or world may write it",
                    path.display(),
                    metadata.mode() & 0o7777
                ),
            ));
        }
    }
    // SAFETY: as above.
    if metadata.uid() != unsafe { libc::geteuid() } || metadata.mode() & 0o077 == 0 {
        return Ok(());
    }
    let mode = if directory && metadata.is_dir() {
        0o700
    } else if !directory && metadata.is_file() {
        0o600
    } else {
        return Ok(());
    };
    fs::set_permissions(path, fs::Permissions::from_mode(mode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publication_waits_out_windows_handles_without_losing_the_file() {
        for code in [5, 32, 33] {
            let dir = tempfile::tempdir().unwrap();
            let from = dir.path().join("writing");
            let to = dir.path().join("published");
            fs::write(&from, b"new").unwrap();
            fs::write(&to, b"old").unwrap();
            let mut tries = 0;
            retry_held_file_io_with(
                || {
                    tries += 1;
                    if tries <= 2 {
                        return Err(io::Error::from_raw_os_error(code));
                    }
                    fs::rename(&from, &to)
                },
                true,
                |_| {
                    assert_eq!(fs::read(&from).unwrap(), b"new");
                    assert_eq!(fs::read(&to).unwrap(), b"old");
                },
            )
            .unwrap();
            assert_eq!(fs::read(&to).unwrap(), b"new");
            assert!(!from.exists());
        }
    }

    #[test]
    fn permanent_and_non_windows_errors_keep_their_os_error_and_bound() {
        for (windows, code, expected_tries) in [
            (true, 5, 41),
            (true, 32, 41),
            (true, 33, 41),
            (true, 2, 1),
            (false, 5, 1),
        ] {
            let mut tries = 0;
            let mut waited = std::time::Duration::ZERO;
            let result: io::Result<()> = retry_held_file_io_with(
                || {
                    tries += 1;
                    Err(io::Error::from_raw_os_error(code))
                },
                windows,
                |pause| waited += pause,
            );
            assert_eq!(result.unwrap_err().raw_os_error(), Some(code));
            assert_eq!(tries, expected_tries);
            assert_eq!(
                waited,
                std::time::Duration::from_millis((expected_tries - 1) * 50)
            );
        }
    }
}
