//! Support code for the `@core` acceptance tests: in-memory adapters of the
//! application ports, shared by the step definitions in `tests/acceptance/`.

use mdflip_application::{ExternalOpener, FilePicker, OpenerError};
use mdflip_domain::FileFilter;
use std::path::PathBuf;
use std::sync::Mutex;

/// A [`FilePicker`] that stands for the user in the open dialog: it records
/// the filters it was shown and picks a file chosen in advance.
#[derive(Debug, Default)]
pub struct ScriptedPicker {
    choice: Option<PathBuf>,
    shown: Mutex<Vec<FileFilter>>,
}

impl ScriptedPicker {
    /// A picker that chooses `path`.
    #[must_use]
    pub fn choosing(path: impl Into<PathBuf>) -> Self {
        Self {
            choice: Some(path.into()),
            shown: Mutex::default(),
        }
    }

    /// A picker whose user cancels the dialog.
    #[must_use]
    pub fn cancelling() -> Self {
        Self::default()
    }

    /// Every filter the dialog was opened with, in order.
    ///
    /// # Panics
    ///
    /// If a previous call panicked while holding the lock.
    #[must_use]
    pub fn filters_shown(&self) -> Vec<FileFilter> {
        self.shown.lock().unwrap().clone()
    }
}

impl FilePicker for ScriptedPicker {
    fn pick_file(&self, filter: &FileFilter) -> Option<PathBuf> {
        self.shown.lock().unwrap().push(*filter);
        self.choice.clone()
    }
}

/// An [`ExternalOpener`] that stands for the system browser: it records the
/// URLs it was asked to open.
#[derive(Debug, Default)]
pub struct RecordingOpener {
    opened: Mutex<Vec<String>>,
}

impl RecordingOpener {
    /// Every URL handed to the system, in order.
    ///
    /// # Panics
    ///
    /// If a previous call panicked while holding the lock.
    #[must_use]
    pub fn opened(&self) -> Vec<String> {
        self.opened.lock().unwrap().clone()
    }
}

impl ExternalOpener for RecordingOpener {
    fn open_url(&self, url: &str) -> Result<(), OpenerError> {
        self.opened.lock().unwrap().push(url.to_owned());
        Ok(())
    }
}
