//! [`FilePicker`] over the native open dialog of `tauri-plugin-dialog`,
//! driven from Rust only: the webview has no dialog permission (ADR 0007).

use mdflip_application::FilePicker;
use mdflip_domain::FileFilter;
use std::path::PathBuf;
use tauri::{Runtime, WebviewWindow};
use tauri_plugin_dialog::DialogExt as _;

/// Opens the native file dialog over a window.
pub struct DialogPicker<'a, R: Runtime> {
    window: &'a WebviewWindow<R>,
}

impl<'a, R: Runtime> DialogPicker<'a, R> {
    pub fn new(window: &'a WebviewWindow<R>) -> Self {
        Self { window }
    }
}

impl<R: Runtime> FilePicker for DialogPicker<'_, R> {
    /// Blocks until the user answers: never call it on the main thread.
    fn pick_file(&self, filter: &FileFilter) -> Option<PathBuf> {
        self.window
            .dialog()
            .file()
            .set_parent(self.window)
            .add_filter(filter.name, filter.extensions)
            .blocking_pick_file()?
            .into_path()
            .ok()
    }
}
