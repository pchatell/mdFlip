//! [`FileStore`] over `std::fs`.

use mdflip_application::FileStore;
use mdflip_domain::DocumentError;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

/// Reads and writes files on the local file system.
#[derive(Debug, Default, Clone, Copy)]
pub struct StdFileStore;

impl FileStore for StdFileStore {
    fn read_to_string(&self, path: &Path) -> Result<String, DocumentError> {
        let bytes = std::fs::read(path).map_err(|error| document_error(error.kind()))?;
        String::from_utf8(bytes).map_err(|_| DocumentError::NotUtf8)
    }

    /// `std::fs::canonicalize`: an absolute path with `.`, `..` and symbolic
    /// links resolved. On Windows it is a verbatim path (`\\?\C:\...`) with
    /// the case of the disk, so it is only compared, never shown.
    ///
    /// When it fails (the file was deleted or cannot be reached), the path
    /// is kept as given: the "open at most once" rule is then best effort,
    /// and another spelling of that file may get a second tab.
    fn canonical_path(&self, path: &Path) -> PathBuf {
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }

    /// Writes a temporary file next to the file, then renames it over the
    /// file (decision #117, ADR 0018): the file holds either its old text or
    /// the new one, never part of it.
    ///
    /// A rename needs write access to the folder only, so the file's own
    /// rights are checked first: a read-only file, or one the user may not
    /// write, is refused and left as it is. A symbolic link is resolved, so
    /// the file it points to is replaced and the link stays. The new file
    /// gets the permissions of the old one; its owner, ACLs and extended
    /// attributes are those a new file gets, and a hard link to the old file
    /// keeps the old text.
    fn write(&self, path: &Path, text: &str) -> Result<(), DocumentError> {
        let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let permissions = writable_permissions(&target)?;
        let temp = temp_path(&target).ok_or(DocumentError::CannotWrite)?;
        replace(&temp, &target, text, permissions.as_ref()).map_err(|error| {
            let _ = fs::remove_file(&temp);
            eprintln!("MdFlip: cannot save {}: {error}", target.display());
            DocumentError::CannotWrite
        })
    }
}

/// The permissions of the file at `path` when the user may write it, `None`
/// when there is no file there (it is then created).
fn writable_permissions(path: &Path) -> Result<Option<Permissions>, DocumentError> {
    // Opening for writing, without truncating, asks the system whether this
    // user may write the file (a read-only attribute on Windows, the mode
    // bits on Linux), and changes nothing in it.
    let file = match OpenOptions::new().write(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(DocumentError::CannotWrite),
    };
    let permissions = file
        .metadata()
        .map_err(|_| DocumentError::CannotWrite)?
        .permissions();
    // Root may open any file for writing: the read-only flag still stands.
    if permissions.readonly() {
        return Err(DocumentError::CannotWrite);
    }
    Ok(Some(permissions))
}

/// The temporary file of a save of `path`: hidden, in the same folder, so
/// that the rename stays on one file system.
fn temp_path(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?;
    let mut temp = std::ffi::OsString::from(".");
    temp.push(name);
    temp.push(".mdflip-save");
    Some(path.with_file_name(temp))
}

/// Writes `text` to `temp`, flushed to the disk, with `permissions`, then
/// renames it over `target`.
fn replace(temp: &Path, target: &Path, text: &str, permissions: Option<&Permissions>) -> io::Result<()> {
    let mut file = create_new(temp)?;
    file.write_all(text.as_bytes())?;
    if let Some(permissions) = permissions {
        file.set_permissions(permissions.clone())?;
    }
    file.sync_all()?;
    drop(file);
    fs::rename(temp, target)
}

/// Creates `path`, never through an existing file or link: a temporary file
/// left by an interrupted save is removed first.
fn create_new(path: &Path) -> io::Result<File> {
    let open = || OpenOptions::new().write(true).create_new(true).open(path);
    match open() {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            fs::remove_file(path)?;
            open()
        }
        result => result,
    }
}

/// A missing file is `NotFound`; any other I/O failure (permissions, a
/// folder, a device error) means the file cannot be read.
fn document_error(kind: io::ErrorKind) -> DocumentError {
    match kind {
        io::ErrorKind::NotFound => DocumentError::NotFound,
        _ => DocumentError::CannotRead,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn reads_a_utf8_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("notes.md");
        fs::write(&path, "# Notes\n\nÉté ✓\n").unwrap();
        assert_eq!(StdFileStore.read_to_string(&path).unwrap(), "# Notes\n\nÉté ✓\n");
    }

    #[test]
    fn a_missing_file_is_not_found() {
        let dir = TempDir::new().unwrap();
        let error = StdFileStore
            .read_to_string(&dir.path().join("missing.md"))
            .unwrap_err();
        assert_eq!(error, DocumentError::NotFound);
    }

    #[test]
    fn a_folder_cannot_be_read() {
        let dir = TempDir::new().unwrap();
        assert_eq!(
            StdFileStore.read_to_string(dir.path()).unwrap_err(),
            DocumentError::CannotRead
        );
    }

    #[test]
    fn a_binary_file_is_not_utf8() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("image.md");
        fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        assert_eq!(
            StdFileStore.read_to_string(&path).unwrap_err(),
            DocumentError::NotUtf8
        );
    }

    #[test]
    fn two_spellings_of_a_file_have_one_canonical_path() {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        let path = dir.path().join("notes.md");
        fs::write(&path, "# Notes").unwrap();
        let canonical = StdFileStore.canonical_path(&path);

        assert!(canonical.is_absolute());
        for spelling in [
            dir.path().join(".").join("notes.md"),
            dir.path().join("sub").join("..").join("notes.md"),
        ] {
            assert_eq!(
                StdFileStore.canonical_path(&spelling),
                canonical,
                "{}",
                spelling.display()
            );
        }
        assert_ne!(StdFileStore.canonical_path(&dir.path().join("sub")), canonical);
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_has_the_canonical_path_of_its_target() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("notes.md");
        fs::write(&path, "# Notes").unwrap();
        let link = dir.path().join("link.md");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert_eq!(
            StdFileStore.canonical_path(&link),
            StdFileStore.canonical_path(&path)
        );
    }

    #[test]
    fn a_missing_file_keeps_its_path() {
        let dir = TempDir::new().unwrap();
        let missing = dir.path().join("missing.md");
        assert_eq!(StdFileStore.canonical_path(&missing), missing);
    }

    #[test]
    fn permission_denied_means_cannot_read() {
        assert_eq!(
            document_error(io::ErrorKind::PermissionDenied),
            DocumentError::CannotRead
        );
        assert_eq!(document_error(io::ErrorKind::NotFound), DocumentError::NotFound);
    }

    #[test]
    fn a_save_replaces_the_whole_file_and_leaves_no_temporary_file() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("notes.md");
        fs::write(&path, "# Notes\n\nA much longer text than the new one.\n").unwrap();

        StdFileStore.write(&path, "# Notes\n\nÉté ✓\n").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "# Notes\n\nÉté ✓\n");
        let names: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["notes.md"]);
    }

    #[test]
    fn a_missing_file_is_created_again() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("gone.md");
        StdFileStore.write(&path, "back").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "back");
    }

    #[test]
    fn a_temporary_file_left_by_an_interrupted_save_is_replaced() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("notes.md");
        fs::write(&path, "old").unwrap();
        let temp = temp_path(&path).unwrap();
        fs::write(&temp, "left over").unwrap();

        StdFileStore.write(&path, "new").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert!(!temp.exists());
    }

    #[test]
    fn the_temporary_file_is_hidden_next_to_the_file() {
        assert_eq!(
            temp_path(Path::new("/docs/notes.md")),
            Some(PathBuf::from("/docs/.notes.md.mdflip-save"))
        );
        assert_eq!(temp_path(Path::new("/")), None);
    }

    #[test]
    fn a_read_only_file_cannot_be_written_and_is_left_as_it_is() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("notes.md");
        fs::write(&path, "# Notes\n").unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&path, permissions.clone()).unwrap();

        assert_eq!(
            StdFileStore.write(&path, "changed").unwrap_err(),
            DocumentError::CannotWrite
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "# Notes\n");
        assert!(fs::metadata(&path).unwrap().permissions().readonly());
        assert!(!temp_path(&path).unwrap().exists());

        // TempDir cannot remove a read-only file on Windows.
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&path, permissions).unwrap();
    }

    #[test]
    fn a_file_in_a_missing_folder_cannot_be_written() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("gone").join("notes.md");
        assert_eq!(
            StdFileStore.write(&path, "text").unwrap_err(),
            DocumentError::CannotWrite
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_save_keeps_the_permissions_of_the_file() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("notes.md");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();

        StdFileStore.write(&path, "new").unwrap();

        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o640);
    }

    #[cfg(unix)]
    #[test]
    fn a_save_through_a_symbolic_link_replaces_its_target_and_keeps_the_link() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("notes.md");
        fs::write(&path, "old").unwrap();
        let link = dir.path().join("link.md");
        std::os::unix::fs::symlink(&path, &link).unwrap();

        StdFileStore.write(&link, "new").unwrap();

        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    }

    #[cfg(unix)]
    #[test]
    fn a_file_the_user_may_not_write_cannot_be_written() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("locked.md");
        fs::write(&path, "old").unwrap();
        // Writable by its group only: not read-only, but not by this user.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o464)).unwrap();
        if OpenOptions::new().write(true).open(&path).is_ok() {
            // Running as root or in that group: nothing to observe.
            return;
        }
        assert_eq!(
            StdFileStore.write(&path, "new").unwrap_err(),
            DocumentError::CannotWrite
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    }

    #[cfg(unix)]
    #[test]
    fn a_file_without_read_permission_cannot_be_read() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("locked.md");
        fs::write(&path, "secret").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&path).is_ok() {
            // Running as root: permissions are not enforced, nothing to observe.
            return;
        }
        assert_eq!(
            StdFileStore.read_to_string(&path).unwrap_err(),
            DocumentError::CannotRead
        );
    }
}
