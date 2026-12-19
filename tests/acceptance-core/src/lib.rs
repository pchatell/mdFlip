//! Support code for the `@core` acceptance tests: in-memory adapters of the
//! application ports, shared by the step definitions in `tests/acceptance/`.

use mdflip_application::FilePicker;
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
