//! Ports: what the use cases need from the outside world.

use mdflip_domain::{DocumentError, FileFilter, Settings};
use std::fmt;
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

/// Keeps the reader's settings across restarts.
pub trait SettingsStore {
    /// The saved settings, or the defaults when nothing usable is saved
    /// (no file yet, a missing field, a corrupt file).
    fn load(&self) -> Settings;

    /// Replaces the saved settings.
    ///
    /// # Errors
    ///
    /// [`SettingsError`] when the settings cannot be written.
    fn save(&self, settings: &Settings) -> Result<(), SettingsError>;
}

/// The settings could not be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError(pub String);

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot save the settings: {}", self.0)
    }
}

impl std::error::Error for SettingsError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_settings_error_explains_itself() {
        assert_eq!(
            SettingsError("disk full".into()).to_string(),
            "cannot save the settings: disk full"
        );
    }
}
