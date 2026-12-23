//! [`FileStore`] over `std::fs`.

use mdflip_application::FileStore;
use mdflip_domain::DocumentError;
use std::io;
use std::path::{Path, PathBuf};

/// Reads files from the local file system.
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
