//! IPC commands: the only entry points of the UI into the backend.
//!
//! Contract decided in #60 (ADR 0007), #56 (ADR 0008), #68 (ADR 0009),
//! #78 (ADR 0010), #90 (ADR 0011), #73 (ADR 0014, `close_document`
//! delivered by #92) and #117 (ADR 0018, `save_document`); `watch_launches`
//! is in `launch`. Images are inlined in
//! the `html` field of the open payloads, whose shape is unchanged (#77,
//! ADR 0012).
//! Payloads are camelCase JSON.

use crate::dialog::DialogPicker;
use crate::opener::OpenerPlugin;
use mdflip_application::{
    ChooseTheme, ChosenDocument, CloseDocument, ExternalOpener, FollowLink, FollowedLink, GetTheme,
    ListRecentFiles, OpenDocument, OpenFailure, OpenRecentFile, RecentOpenFailure, RecordRecentFile,
    RenderPreview, RenderedHtml, SaveDocument, SaveFailure, Session, SettingsError, SettingsStore,
    ShowDocument,
};
use mdflip_domain::{Document, DocumentError, DocumentId, Settings, ThemeChoice};
use mdflip_infrastructure::{ComrakRenderer, StdFileStore, StdImageStore};
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::{Manager as _, State, WebviewWindow};

/// A document the user opened, with its preview.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenedDocument {
    /// Names the tab of the document in `follow_link`, `show_document` and
    /// `close_document`.
    pub id: u64,
    pub path: String,
    pub file_name: String,
    pub content: String,
    /// The sanitized rendering of `content`, the only HTML the UI injects.
    pub html: String,
}

impl OpenedDocument {
    fn new(id: DocumentId, document: &Document, html: RenderedHtml) -> Self {
        Self {
            id: id.get(),
            path: document.path().display().to_string(),
            file_name: document.file_name(),
            content: document.content().to_owned(),
            html: html.into_string(),
        }
    }
}

/// Why the chosen file could not be opened, or a tab could not be saved
/// (`CannotWrite`, or `NotFound` with no file name for an unknown tab).
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenError {
    pub kind: ErrorKind,
    pub file_name: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum ErrorKind {
    NotFound,
    CannotRead,
    NotUtf8,
    CannotWrite,
}

impl From<DocumentError> for ErrorKind {
    fn from(error: DocumentError) -> Self {
        match error {
            DocumentError::NotFound => Self::NotFound,
            DocumentError::CannotRead => Self::CannotRead,
            DocumentError::NotUtf8 => Self::NotUtf8,
            DocumentError::CannotWrite => Self::CannotWrite,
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

impl From<SaveFailure> for OpenError {
    fn from(failure: SaveFailure) -> Self {
        Self {
            kind: failure.error.into(),
            file_name: failure.file_name(),
        }
    }
}

/// Why a file named by the webview (a recent file, a link) could not be
/// opened: as [`OpenError`], plus its path. A `NotFound` recent file has
/// been removed from the list.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PathOpenError {
    pub kind: ErrorKind,
    pub file_name: String,
    pub path: String,
}

impl From<RecentOpenFailure> for PathOpenError {
    fn from(failure: RecentOpenFailure) -> Self {
        failure.failure.into()
    }
}

impl From<OpenFailure> for PathOpenError {
    fn from(failure: OpenFailure) -> Self {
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
/// reads and renders the chosen file in a new tab (or shows its tab when it
/// is already open), records it in the recent files and sets the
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

/// `open_recent_file(path)`: reopens a file of the recent files list in a
/// tab, like `open_document`, renders it and sets the window title. Only a listed path is read. A file that no longer
/// exists is removed from the list and reported as `NotFound`; on any
/// failure the displayed document is unchanged.
#[tauri::command]
pub async fn open_recent_file(
    window: WebviewWindow,
    session: State<'_, Mutex<Session>>,
    settings: State<'_, SettingsState>,
    path: String,
) -> Result<OpenedDocument, PathOpenError> {
    let chosen = read_recent(&**settings.lock(), Path::new(&path)).map_err(|failure| {
        eprintln!("MdFlip: {failure}");
        PathOpenError::from(failure)
    })?;
    Ok(show(&window, &session, &settings, chosen))
}

/// What following a link did, sent as `{ kind: "external" | "ignored" }`
/// or `{ kind: "document", document }`.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FollowedLinkPayload {
    External,
    Ignored,
    Document { document: OpenedDocument },
}

/// `follow_link(id, href)`: follows a link clicked in the preview of the
/// document `id`. An `http(s)` or `mailto` URL opens in the system's
/// default program; a relative `.md` or `.markdown` file, resolved from the
/// folder of the document `id`, opens in a new tab like `open_document`
/// (rendered, recorded in the recent files, window title); anything else,
/// anchors included, is ignored. On failure the displayed document is
/// unchanged. A relative link of an unknown `id` is ignored.
///
/// The session lock is not held while the file is read.
#[tauri::command]
pub async fn follow_link(
    window: WebviewWindow,
    session: State<'_, Mutex<Session>>,
    settings: State<'_, SettingsState>,
    id: u64,
    href: String,
) -> Result<FollowedLinkPayload, PathOpenError> {
    let source = session
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .document(DocumentId::new(id))
        .map(|document| document.path().to_path_buf());
    let opener = OpenerPlugin::new(window.app_handle());
    let followed = follow(&opener, source.as_deref(), &href).map_err(|failure| {
        eprintln!("MdFlip: {failure}");
        PathOpenError::from(failure)
    })?;
    Ok(match followed {
        FollowedLink::External { error } => {
            if let Some(error) = error {
                eprintln!("MdFlip: {error}");
            }
            FollowedLinkPayload::External
        }
        FollowedLink::Ignored => FollowedLinkPayload::Ignored,
        FollowedLink::Document(chosen) => FollowedLinkPayload::Document {
            document: show(&window, &session, &settings, chosen),
        },
    })
}

/// `show_document(id)`: displays the open document `id`, the tab the reader
/// chose, and sets the window title. An unknown `id` is ignored.
// Tauri hands `State` over by value.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn show_document(window: WebviewWindow, session: State<'_, Mutex<Session>>, id: u64) {
    if let Some(title) = show_tab(&session, DocumentId::new(id)) {
        set_title(&window, &title);
    }
}

/// Displays the tab `id`; the new window title, or `None` for an unknown id.
fn show_tab(session: &Mutex<Session>, id: DocumentId) -> Option<String> {
    let mut session = session.lock().unwrap_or_else(PoisonError::into_inner);
    ShowDocument::new().execute(&mut session, id)?;
    Some(session.window_title())
}

/// `close_document(id)`: closes the open document `id` and sets the window
/// title for the document now displayed: the right-hand neighbour of the
/// displayed tab closed, else its left-hand one, the same one when another
/// tab was closed, none once the last is closed. The UI applies the same
/// rule to the tabs it holds. An unknown `id` is ignored.
// Tauri hands `State` over by value.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn close_document(window: WebviewWindow, session: State<'_, Mutex<Session>>, id: u64) {
    set_title(&window, &close_tab(&session, DocumentId::new(id)));
}

/// Closes the tab `id`; the new window title.
fn close_tab(session: &Mutex<Session>, id: DocumentId) -> String {
    let mut session = session.lock().unwrap_or_else(PoisonError::into_inner);
    CloseDocument::new().execute(&mut session, id);
    session.window_title()
}

/// `save_document(id, content)`: writes `content`, the text edited in the
/// tab `id`, to the file the session holds for that tab (the webview never
/// sends a path), which then keeps it as the tab's saved text. The file is
/// replaced through a temporary file (ADR 0018). Fails with
/// `{ kind: "CannotWrite", fileName }` when the file cannot be written, or
/// `{ kind: "NotFound", fileName: "" }` for an unknown `id`; the tab then
/// keeps the text it had.
///
/// Async so that the write runs off the main thread.
#[tauri::command]
pub async fn save_document(
    session: State<'_, Mutex<Session>>,
    id: u64,
    content: String,
) -> Result<(), OpenError> {
    save(&session, DocumentId::new(id), &content)
}

fn save(session: &Mutex<Session>, id: DocumentId, content: &str) -> Result<(), OpenError> {
    let mut session = session.lock().unwrap_or_else(PoisonError::into_inner);
    SaveDocument::new(&StdFileStore)
        .execute(&mut session, id, content)
        .map_err(|failure| {
            eprintln!("MdFlip: {failure}");
            OpenError::from(failure)
        })
}

fn set_title(window: &WebviewWindow, title: &str) {
    if let Err(error) = window.set_title(title) {
        eprintln!("MdFlip: cannot set the window title: {error}");
    }
}

/// `get_theme()`: the theme the reader chose, `"light"`, `"dark"` or
/// `"system"` (the default, also for a file written before #34).
// Tauri hands `State` over by value.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn get_theme(settings: State<'_, SettingsState>) -> &'static str {
    theme(&**settings.lock())
}

/// `set_theme(choice)`: keeps the theme the reader chose, `"light"`,
/// `"dark"` or `"system"`, with the recent files unchanged. Any other value
/// is refused and saves nothing; a failed save is an error too. Both errors
/// are a sentence for the log.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn set_theme(settings: State<'_, SettingsState>, choice: String) -> Result<(), String> {
    choose_theme(&**settings.lock(), &choice).map_err(|error| {
        eprintln!("MdFlip: {error}");
        error
    })
}

fn theme(store: &(impl SettingsStore + ?Sized)) -> &'static str {
    GetTheme::new(store).execute().as_str()
}

fn choose_theme(store: &(impl SettingsStore + ?Sized), choice: &str) -> Result<(), String> {
    let choice: ThemeChoice = choice.parse().map_err(|error| format!("{error}"))?;
    ChooseTheme::new(store)
        .execute(choice)
        .map_err(|error| error.to_string())
}

fn follow(
    opener: &(impl ExternalOpener + ?Sized),
    current: Option<&Path>,
    href: &str,
) -> Result<FollowedLink, OpenFailure> {
    FollowLink::new(&StdFileStore, opener).execute(current, href)
}

fn read_recent(
    store: &(impl SettingsStore + ?Sized),
    path: &Path,
) -> Result<ChosenDocument, RecentOpenFailure> {
    OpenRecentFile::new(&StdFileStore, store).execute(path)
}

/// Displays a document read from disk: renders it, opens it in a tab of the
/// session (or shows its tab when the file is already open), records it in
/// the recent files and sets the window title.
///
/// The document is rendered before any lock is taken. When its file was
/// already open, the payload carries the document of that tab, rendered
/// after the lock is released.
///
/// The file is recorded while the session lock is still held, so that two
/// near-simultaneous opens record their files in the order they are shown:
/// the newest recent file is always the displayed document. Lock order is
/// session, then settings; no command takes them the other way round.
pub(crate) fn show(
    window: &WebviewWindow,
    session: &Mutex<Session>,
    settings: &SettingsState,
    chosen: ChosenDocument,
) -> OpenedDocument {
    let html = render(chosen.document());
    let (id, shown, title) = {
        let mut session = session.lock().unwrap_or_else(PoisonError::into_inner);
        let shown = chosen.show(&mut session);
        record(&**settings.lock(), shown.document.path());
        let id = shown.id;
        let shown = if shown.new_tab {
            Ok(OpenedDocument::new(id, shown.document, html))
        } else {
            Err(shown.document.clone())
        };
        (id, shown, session.window_title())
    };
    set_title(window, &title);
    shown.unwrap_or_else(|open| OpenedDocument::new(id, &open, render(&open)))
}

/// The preview of a document read from disk, its local images inlined.
fn render(document: &Document) -> RenderedHtml {
    RenderPreview::new(&ComrakRenderer, &StdImageStore).execute(document)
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
        let value = serde_json::to_value(OpenedDocument::new(DocumentId::new(3), &document, html)).unwrap();
        let path = PathBuf::from("docs/notes.md").display().to_string();
        assert_eq!(
            value,
            json!({
                "id": 3,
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
            (DocumentError::CannotWrite, "CannotWrite"),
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
        let value = serde_json::to_value(PathOpenError::from(failure)).unwrap();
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
        assert_eq!(
            render(chosen.document()).as_str(),
            "<h1 id=\"user-content-a\">A</h1>\n"
        );
        assert_eq!(chosen.show(&mut session).document.content(), "# A");

        let failure = read_recent(&store, &b).unwrap_err();
        assert_eq!(failure.failure.error, DocumentError::NotFound);
        assert_eq!(recent_paths(&store), [a.display().to_string()]);
    }

    #[test]
    fn a_followed_link_is_sent_with_its_kind() {
        assert_eq!(
            serde_json::to_value(FollowedLinkPayload::External).unwrap(),
            json!({ "kind": "external" })
        );
        assert_eq!(
            serde_json::to_value(FollowedLinkPayload::Ignored).unwrap(),
            json!({ "kind": "ignored" })
        );
        let document = OpenedDocument::new(
            DocumentId::new(1),
            &Document::new("a.md", "# A"),
            RenderedHtml::new("<h1>A</h1>"),
        );
        assert_eq!(
            serde_json::to_value(FollowedLinkPayload::Document { document }).unwrap(),
            json!({
                "kind": "document",
                "document": { "id": 1, "path": "a.md", "fileName": "a.md", "content": "# A", "html": "<h1>A</h1>" }
            })
        );
    }

    #[test]
    fn a_link_failure_is_sent_with_the_resolved_path() {
        let failure = OpenFailure {
            path: PathBuf::from("docs/missing.md"),
            error: DocumentError::NotFound,
        };
        let path = PathBuf::from("docs/missing.md").display().to_string();
        assert_eq!(
            serde_json::to_value(PathOpenError::from(failure)).unwrap(),
            json!({ "kind": "NotFound", "fileName": "missing.md", "path": path })
        );
    }

    /// Opens nothing, and remembers what it was asked.
    #[derive(Default)]
    struct NoBrowser(std::cell::RefCell<Vec<String>>);

    impl ExternalOpener for NoBrowser {
        fn open_url(&self, url: &str) -> Result<(), mdflip_application::OpenerError> {
            self.0.borrow_mut().push(url.to_owned());
            Ok(())
        }
    }

    #[test]
    fn a_link_reads_the_file_next_to_the_document() {
        let dir = tempfile::TempDir::new().unwrap();
        let index = dir.path().join("index.md");
        fs::write(dir.path().join("other.md"), "# Other").unwrap();
        let browser = NoBrowser::default();

        let Ok(FollowedLink::Document(chosen)) = follow(&browser, Some(&index), "other.md") else {
            panic!("other.md was not read");
        };
        assert_eq!(chosen.document().path(), dir.path().join("other.md"));
        assert_eq!(
            render(chosen.document()).as_str(),
            "<h1 id=\"user-content-other\">Other</h1>\n"
        );

        let failure = follow(&browser, Some(&index), "missing.md").unwrap_err();
        assert_eq!(failure.error, DocumentError::NotFound);
        assert_eq!(
            follow(&browser, Some(&index), "https://example.com"),
            Ok(FollowedLink::External { error: None })
        );
        assert_eq!(*browser.0.borrow(), ["https://example.com"]);
    }

    #[test]
    fn showing_a_tab_gives_the_new_title_and_an_unknown_tab_none() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        for name in ["a.md", "b.md"] {
            fs::write(dir.path().join(name), format!("# {name}")).unwrap();
        }
        let session = Mutex::new(Session::new());
        let a = {
            let mut session = session.lock().unwrap();
            let a = read_recent_or_record(&store, &dir.path().join("a.md"))
                .show(&mut session)
                .id;
            read_recent_or_record(&store, &dir.path().join("b.md")).show(&mut session);
            a
        };
        assert_eq!(show_tab(&session, a), Some("a.md - MdFlip".to_owned()));
        assert_eq!(show_tab(&session, DocumentId::new(99)), None);
        assert_eq!(session.lock().unwrap().current_id(), Some(a));
    }

    #[test]
    fn closing_tabs_gives_the_title_of_the_document_left() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        for name in ["a.md", "b.md"] {
            fs::write(dir.path().join(name), format!("# {name}")).unwrap();
        }
        let session = Mutex::new(Session::new());
        let (a, b) = {
            let mut session = session.lock().unwrap();
            let a = read_recent_or_record(&store, &dir.path().join("a.md"))
                .show(&mut session)
                .id;
            let b = read_recent_or_record(&store, &dir.path().join("b.md"))
                .show(&mut session)
                .id;
            (a, b)
        };
        assert_eq!(close_tab(&session, DocumentId::new(99)), "b.md - MdFlip");
        assert_eq!(close_tab(&session, b), "a.md - MdFlip");
        assert_eq!(show_tab(&session, b), None);
        assert_eq!(close_tab(&session, a), "MdFlip");
        assert_eq!(session.lock().unwrap().current_id(), None);
    }

    #[test]
    fn a_save_writes_the_file_of_the_tab() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        let path = dir.path().join("notes.md");
        fs::write(&path, "# Notes\n").unwrap();
        let session = Mutex::new(Session::new());
        let id = read_recent_or_record(&store, &path)
            .show(&mut session.lock().unwrap())
            .id;

        save(&session, id, "# Notes\n\nMore.\n").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "# Notes\n\nMore.\n");
        assert_eq!(
            session.lock().unwrap().document(id).unwrap().content(),
            "# Notes\n\nMore.\n"
        );
    }

    #[test]
    fn a_failed_save_is_sent_with_its_kind_and_file_name() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        let path = dir.path().join("notes.md");
        fs::write(&path, "# Notes\n").unwrap();
        let session = Mutex::new(Session::new());
        let id = read_recent_or_record(&store, &path)
            .show(&mut session.lock().unwrap())
            .id;
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&path, permissions.clone()).unwrap();

        let error = save(&session, id, "changed").unwrap_err();
        assert_eq!(
            serde_json::to_value(error).unwrap(),
            json!({ "kind": "CannotWrite", "fileName": "notes.md" })
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "# Notes\n");
        assert_eq!(
            serde_json::to_value(save(&session, DocumentId::new(99), "x").unwrap_err()).unwrap(),
            json!({ "kind": "NotFound", "fileName": "" })
        );

        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        fs::set_permissions(&path, permissions).unwrap();
    }

    /// Records `path` in the recent files, then reads it as a recent file.
    fn read_recent_or_record(store: &JsonSettingsStore, path: &Path) -> ChosenDocument {
        record(store, path);
        read_recent(store, path).unwrap()
    }

    #[test]
    fn an_opened_document_shows_its_images() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        let guide = dir.path().join("guide.md");
        fs::create_dir(dir.path().join("img")).unwrap();
        fs::write(dir.path().join("img/logo.png"), b"foo").unwrap();
        fs::write(&guide, "![logo](img/logo.png) ![gone](missing.png)").unwrap();
        record(&store, &guide);
        let chosen = read_recent(&store, &guide).unwrap();
        assert_eq!(
            render(chosen.document()).as_str(),
            concat!(
                "<p><img src=\"data:image/png;base64,Zm9v\" alt=\"logo\"> ",
                "<span class=\"image-placeholder\">gone</span></p>\n"
            )
        );
    }

    #[test]
    fn a_chosen_theme_is_read_back_and_keeps_the_recent_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        assert_eq!(theme(&store), "system");
        record(&store, &dir.path().join("a.md"));
        for choice in ["dark", "light", "system"] {
            choose_theme(&store, choice).unwrap();
            assert_eq!(theme(&JsonSettingsStore::new(store.path())), choice);
        }
        assert_eq!(recent_paths(&store).len(), 1);
    }

    #[test]
    fn an_unknown_theme_is_refused_and_saves_nothing() {
        let dir = tempfile::TempDir::new().unwrap();
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        choose_theme(&store, "dark").unwrap();
        assert_eq!(
            choose_theme(&store, "sepia"),
            Err("unknown theme \"sepia\"".to_owned())
        );
        assert_eq!(theme(&store), "dark");
    }

    #[test]
    fn without_a_config_folder_nothing_is_remembered() {
        let store = NoSettingsFolder("no home".into());
        record(&store, &PathBuf::from("a.md"));
        assert!(recent_paths(&store).is_empty());
        let error = store.save(&Settings::default()).unwrap_err();
        assert_eq!(error.0, "no config folder: no home");
        assert_eq!(
            choose_theme(&store, "dark"),
            Err("cannot save the settings: no config folder: no home".to_owned())
        );
        assert_eq!(theme(&store), "system");
    }
}
