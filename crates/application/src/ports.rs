//! Ports: what the use cases need from the outside world.

use mdflip_domain::{DocumentError, FileFilter};
use std::path::{Path, PathBuf};

/// Reads files.
pub trait FileStore {
    /// The whole file as UTF-8 text.
    ///
    /// # Errors
    ///
    /// [`DocumentError`] when the file is missing, unreadable or not UTF-8.
    fn read_to_string(&self, path: &Path) -> Result<String, DocumentError>;
}

/// Lets the user choose a file to open (a native dialog in the app).
pub trait FilePicker {
    /// The chosen file, or `None` when the user cancels.
    fn pick_file(&self, filter: &FileFilter) -> Option<PathBuf>;
}
