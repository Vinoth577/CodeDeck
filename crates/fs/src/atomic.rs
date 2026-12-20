//! Atomic private file writes and advisory file locks.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(1);
const TEMP_ATTEMPTS: u32 = 16;

/// Exclusive advisory lock held until dropped (released by the OS on exit).
pub struct FileLock {
    file: File,
}

impl Drop for FileLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

/// Blocks until an exclusive lock on `path` is held.
///
/// The lock file is created when missing. The lock is advisory but works
/// across processes, so a read-modify-write can be serialized by holding it
/// for the whole load -> mutate -> persist span.
pub fn lock_file(path: &Path) -> io::Result<FileLock> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)?;
    file.lock()?;
    Ok(FileLock { file })
}

/// Atomically writes `bytes` to `path` via a unique temporary file.
///
/// The temporary file is created with owner-only permissions (0600 on
/// Unix), flushed, then renamed over `path`. If any step fails the
/// temporary file is removed. A parent directory that this call had to
/// create is restricted to the owner; an existing directory keeps its
/// permissions.
pub fn write_private_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "target path has no parent directory",
            )
        })?;
    let created = !parent.exists();
    fs::create_dir_all(parent)?;
    if created {
        restrict_dir(parent);
    }
    let file_name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "target path has no file name"))?
        .to_string_lossy();
    let pid = std::process::id();
    for _ in 0..TEMP_ATTEMPTS {
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temp = parent.join(format!(".{file_name}.{pid}.{sequence}.tmp"));
        match write_private_file(&temp, bytes) {
            Ok(()) => {
                return fs::rename(&temp, path).inspect_err(|_| {
                    let _ = fs::remove_file(&temp);
                });
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "cannot allocate a unique temporary file",
    ))
}

fn write_private_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn restrict_dir(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o700));
    }
    #[cfg(not(unix))]
    let _ = path;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_path(name: &str) -> std::path::PathBuf {
        let directory =
            std::env::temp_dir().join(format!("codedeck-fs-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("create test directory");
        directory.join("data.json")
    }

    #[test]
    fn writes_bytes_atomically() {
        let path = temporary_path("write");
        write_private_atomic(&path, b"hello").expect("write private atomic");
        assert_eq!(std::fs::read(&path).expect("read written file"), b"hello");
    }

    #[cfg(unix)]
    #[test]
    fn writes_owner_only_file() {
        use std::os::unix::fs::PermissionsExt;
        let path = temporary_path("mode");
        write_private_atomic(&path, b"secret").expect("write private atomic");
        let mode = std::fs::metadata(&path)
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn preserves_existing_parent_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let directory =
            std::env::temp_dir().join(format!("codedeck-fs-parent-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("directory");
        std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o755))
            .expect("chmod parent");
        write_private_atomic(&directory.join("data.json"), b"x").expect("write");
        let mode = std::fs::metadata(&directory)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o755, "existing parent must keep its permissions");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn lock_is_exclusive_and_released_on_drop() {
        let path =
            std::env::temp_dir().join(format!("codedeck-fs-lock-{}.lock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let first = lock_file(&path).expect("first lock");
        let second = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .expect("open lock file");
        assert!(
            second.try_lock().is_err(),
            "second lock must not be granted"
        );
        drop(first);
        assert!(second.try_lock().is_ok(), "lock must be released on drop");
        let _ = second.unlock();
        let _ = std::fs::remove_file(&path);
    }
}
