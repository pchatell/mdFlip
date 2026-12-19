//! IPC commands: the only entry points of the UI into the backend.
//!
//! Contract decided in #60 (ADR 0007), #56 (ADR 0008) and #68 (ADR 0009).
//! Payloads are camelCase JSON.

use crate::dialog::DialogPicker;
use mdflip_application::{
    ChosenDocument, ListRecentFiles, OpenDocument, OpenFailure, OpenRecentFile, RecentOpenFailure,
    RecordRecentFile, RenderPreview, RenderedHtml, Session, SettingsError, SettingsStore,
};
use mdflip_domain::{Document, DocumentError, Settings};
use mdflip_infrastructure::{ComrakRenderer, StdFileStore};
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::{State, WebviewWindow};

/// A document the user opened, with its preview.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenedDocument {
    pub path: String,
    pub file_name: String,
    pub content: String,
    /// The sanitized rendering of `content`, the only HTML the UI injects.
    pub html: String,
}

impl OpenedDocument {
    fn new(document: &Document, html: RenderedHtml) -> Self {
        Self {
            path: document.path().display().to_string(),
            file_name: document.file_name(),
            content: document.content().to_owned(),
            html: html.into_string(),
        }
    }
}

/// Why the chosen file could not be opened.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenError {
    pub kind: ErrorKind,
    pub file_name: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum ErrorKind {
    NotFound,
    CannotRead,
    NotUtf8,
}

impl From<DocumentError> for ErrorKind {
    fn from(error: DocumentError) -> Self {
        match error {
            DocumentError::NotFound => Self::NotFound,
            DocumentError::CannotRead => Self::CannotRead,
            DocumentError::NotUtf8 => Self::NotUtf8,
        }
    }
}

impl From<OpenFailure> for OpenError {
    fn from(failure: OpenFailure) -> Self {
        Self {
            kind: failure.error.into(),
            file_name: failure.file_name(),
        }
    }
}

/// Why a recent file could not be reopened: as [`OpenError`], plus the
/// path of the entry. A `NotFound` entry has been removed from the list.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecentOpenError {
    pub kind: ErrorKind,
    pub file_name: String,
    pub path: String,
}

impl From<RecentOpenFailure> for RecentOpenError {
    fn from(failure: RecentOpenFailure) -> Self {
        let failure = failure.failure;
        Self {
            kind: failure.error.into(),
            file_name: failure.file_name(),
            path: failure.path.display().to_string(),
        }
    }
}

/// The settings store of the app, shared by the commands. Its lock is held
/// for one load-change-save at a time.
pub struct SettingsState(Mutex<Box<dyn SettingsStore + Send>>);

impl SettingsState {
    pub fn new(store: impl SettingsStore + Send + 'static) -> Self {
        Self(Mutex::new(Box::new(store)))
    }

    fn lock(&self) -> MutexGuard<'_, Box<dyn SettingsStore + Send>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Stands in for the settings file when the app has no config folder:
/// nothing is remembered, and every save says why.
#[derive(Debug)]
pub struct NoSettingsFolder(pub String);

impl SettingsStore for NoSettingsFolder {
    fn load(&self) -> Settings {
        Settings::default()
    }

    fn save(&self, _settings: &Settings) -> Result<(), SettingsError> {
        Err(SettingsError(format!("no config folder: {}", self.0)))
    }
}

/// Set while the open dialog is shown, so that a second `open_document`
/// call does not open a second dialog. Separate from the session lock, which
/// is never held across the dialog.
#[derive(Debug, Default)]
pub struct OpenDialogGuard(AtomicBool);

impl OpenDialogGuard {
    /// Marks the dialog as open, or returns `None` when it already is. The
    /// mark is cleared when the returned token is dropped.
    fn try_enter(&self) -> Option<OpenDialogToken<'_>> {
        self.0
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| OpenDialogToken(&self.0))
    }
}

struct OpenDialogToken<'a>(&'a AtomicBool);

impl Drop for OpenDialogToken<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// `open_document()`: shows the native open dialog filtered on Markdown,
/// reads and renders the chosen file, records it in the recent files and sets the
/// window title. Resolves to `null` when
/// the dialog is cancelled, or when a dialog is already open. On failure the
/// displayed document is unchanged.
///
/// Async so that it runs off the main thread, which the blocking dialog
/// needs. The session lock is taken only to show the document read.
#[tauri::command]
pub async fn open_document(
    window: WebviewWindow,
    session: State<'_, Mutex<Session>>,
    settings: State<'_, SettingsState>,
    guard: State<'_, OpenDialogGuard>,
) -> Result<Option<OpenedDocument>, OpenError> {
    let Some(_token) = guard.try_enter() else {
        return Ok(None);
    };
    let picker = DialogPicker::new(&window);
    let Some(chosen) = OpenDocument::new(&picker, &StdFileStore)
        .choose_and_read()
        .map_err(|failure| {
            eprintln!("MdFlip: {failure}");
            OpenError::from(failure)
        })?
    else {
        return Ok(None);
    };
    Ok(Some(show(&window, &session, &settings, chosen)))
}

/// `list_recent_files()`: the recently opened files, newest first, as
/// absolute paths.
// Tauri hands `State` over by value.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn list_recent_files(settings: State<'_, SettingsState>) -> Vec<String> {
    recent_paths(&**settings.lock())
}

fn recent_paths(store: &(impl SettingsStore + ?Sized)) -> Vec<String> {
    ListRecentFiles::new(store)
        .execute()
        .iter()
        .map(|path| path.display().to_string())
        .collect()
}

/// `open_recent_file(path)`: reopens a file of the recent files list,
/// renders it and sets the window title. Only a listed path is read. A file that no longer
/// exists is removed from the list and reported as `NotFound`; on any
/// failure the displayed document is unchanged.
#[tauri::command]
pub async fn open_recent_file(
    window: WebviewWindow,
    session: State<'_, Mutex<Session>>,
    settings: State<'_, SettingsState>,
    path: String,
) -> Result<OpenedDocument, RecentOpenError> {
    let chosen = read_recent(&**settings.lock(), Path::new(&path)).map_err(|failure| {
        eprintln!("MdFlip: {failure}");
        RecentOpenError::from(failure)
    })?;
    Ok(show(&window, &session, &settings, chosen))
}

fn read_recent(
    store: &(impl SettingsStore + ?Sized),
    path: &Path,
) -> Result<ChosenDocument, RecentOpenFailure> {
    OpenRecentFile::new(&StdFileStore, store).execute(path)
}

/// Displays a document read from disk: renders it, puts it in the session,
/// records it in the recent files and sets the window title.
///
/// The document is rendered before any lock is taken.
///
/// The file is recorded while the session lock is still held, so that two
/// near-simultaneous opens record their files in the order they are shown:
/// the newest recent file is always the displayed document. Lock order is
/// session, then settings; no command takes them the other way round.
fn show(
    window: &WebviewWindow,
    session: &Mutex<Session>,
    settings: &SettingsState,
    chosen: ChosenDocument,
) -> OpenedDocument {
    let html = render(&chosen);
    let (opened, title) = {
        let mut session = session.lock().unwrap_or_else(PoisonError::into_inner);
        let document = chosen.show(&mut session);
        record(&**settings.lock(), document.path());
        (OpenedDocument::new(document, html), session.window_title())
    };
    if let Err(error) = window.set_title(&title) {
        eprintln!("MdFlip: cannot set the window title: {error}");
    }
    opened
}

/// The preview of a document read from disk.
fn render(chosen: &ChosenDocument) -> RenderedHtml {
    RenderPreview::new(&ComrakRenderer).execute(chosen.document())
}

/// Records an opened file in the recent files. A failure only costs the
/// entry, so it is logged and the open goes on.
fn record(store: &(impl SettingsStore + ?Sized), path: &Path) {
    if let Err(error) = RecordRecentFile::new(store).execute(path) {
        eprintln!("MdFlip: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdflip_infrastructure::JsonSettingsStore;
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn the_dialog_guard_lets_one_dialog_open_at_a_time() {
        let guard = OpenDialogGuard::default();
        let token = guard.try_enter();
        assert!(token.is_some());
        assert!(guard.try_enter().is_none());
        drop(token);
        assert!(guard.try_enter().is_some());
    }

    #[test]
    fn an_opened_document_is_sent_as_camel_case_json() {
        let document = Document::new("docs/notes.md", "# Notes");
        let html = RenderedHtml::new("<h1>Notes</h1>\n");
        let value = serde_json::to_value(OpenedDocument::new(&document, html)).unwrap();
        let path = PathBuf::from("docs/notes.md").display().to_string();
        assert_eq!(
            value,
            json!({
                "path": path,
                "fileName": "notes.md",
                "content": "# Notes",
                "html": "<h1>Notes</h1>\n"
            })
        );
    }

    #[test]
    fn a_failure_is_sent_with_its_kind_and_file_name() {
        for (error, kind) in [
            (DocumentError::NotFound, "NotFound"),
            (DocumentError::CannotRead, "CannotRead"),
            (DocumentError::NotUtf8, "NotUtf8"),
        ] {
            let failure = OpenFailure {
                path: PathBuf::from("docs/locked.md"),
                error,
            };
            let value = serde_json::to_value(OpenError::from(failure)).unwrap();
            assert_eq!(value, json!({ "kind": kind, "fileName": "locked.md" }));
        }
    }

    #[test]
    fn a_recent_failure_is_sent_with_its_kind_file_name_and_path() {
        let failure = RecentOpenFailure {
            failure: OpenFailure {
                path: PathBuf::from("docs/a.md"),
                error: DocumentError::NotFound,
            },
            not_saved: None,
        };
        let value = serde_json::to_value(RecentOpenError::from(failure)).unwrap();
        let path = PathBuf::from("docs/a.md").display().to_string();
        assert_eq!(
            value,
            json!({ "kind": "NotFound", "fileName": "a.md", "path": path })
        );
    }

    #[test]
    fn recorded_files_are_listed_and_reopened_newest_first() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        let a = dir.path().join("a.md");
        let b = dir.path().join("b.md");
        fs::write(&a, "# A").unwrap();
        record(&store, &a);
        record(&store, &b);
        let listed = recent_paths(&store);
        assert_eq!(listed, [b.display().to_string(), a.display().to_string()]);

        let mut session = Session::new();
        let chosen = read_recent(&store, &a).unwrap();
        assert_eq!(render(&chosen).as_str(), "<h1>A</h1>\n");
        assert_eq!(chosen.show(&mut session).content(), "# A");

        let failure = read_recent(&store, &b).unwrap_err();
        assert_eq!(failure.failure.error, DocumentError::NotFound);
        assert_eq!(recent_paths(&store), [a.display().to_string()]);
    }

    #[test]
    fn without_a_config_folder_nothing_is_remembered() {
        let store = NoSettingsFolder("no home".into());
        record(&store, &PathBuf::from("a.md"));
        assert!(recent_paths(&store).is_empty());
        let error = store.save(&Settings::default()).unwrap_err();
        assert_eq!(error.0, "no config folder: no home");
    }
}
