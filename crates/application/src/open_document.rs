//! Use case: open a Markdown file chosen by the user.

use crate::{FilePicker, FileStore, Session};
use mdflip_domain::{Document, DocumentError, DocumentId, MARKDOWN_FILTER, file_name};
use std::fmt;
use std::path::PathBuf;

/// A file the user chose but that could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFailure {
    pub path: PathBuf,
    pub error: DocumentError,
}

impl OpenFailure {
    /// The name of the file, without its folder.
    #[must_use]
    pub fn file_name(&self) -> String {
        file_name(&self.path)
    }
}

impl fmt::Display for OpenFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot open {}: {}", self.path.display(), self.error)
    }
}

impl std::error::Error for OpenFailure {}

/// A document read from disk, not yet displayed: by
/// [`OpenDocument::choose_and_read`], [`crate::OpenRecentFile`] or
/// [`crate::FollowLink`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenDocument {
    /// The canonical path of the file, which tells whether it is already
    /// open under another spelling (`./`, `..`, a symbolic link).
    key: PathBuf,
    document: Document,
}

impl ChosenDocument {
    pub(crate) fn new(key: PathBuf, document: Document) -> Self {
        Self { key, document }
    }

    /// Reads the file at `path` through `store`.
    pub(crate) fn read(store: &(impl FileStore + ?Sized), path: PathBuf) -> Result<Self, OpenFailure> {
        match store.read_to_string(&path) {
            Ok(content) => Ok(Self::new(
                store.canonical_path(&path),
                Document::new(path, content),
            )),
            Err(error) => Err(OpenFailure { path, error }),
        }
    }

    /// The document read, to render it before it is displayed.
    #[must_use]
    pub fn document(&self) -> &Document {
        &self.document
    }

    /// Displays the document in a new tab, or the tab of its file when it
    /// is already open; returns the tab now displayed.
    pub fn show(self, session: &mut Session) -> ShownDocument<'_> {
        session.open(self)
    }

    pub(crate) fn into_parts(self) -> (PathBuf, Document) {
        (self.key, self.document)
    }
}

/// The tab displayed after an open: its id and the document it holds. When
/// the file was already open, that is the document of its tab, not the
/// one just read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShownDocument<'s> {
    pub id: DocumentId,
    pub document: &'s Document,
    /// Whether the document got a new tab; `false` when its tab was
    /// already open.
    pub new_tab: bool,
}

/// Asks the user for a Markdown file, reads it and displays it in a tab.
///
/// A failed read leaves the displayed document as it was.
pub struct OpenDocument<'a, P: ?Sized, S: ?Sized> {
    picker: &'a P,
    store: &'a S,
}

impl<'a, P: FilePicker + ?Sized, S: FileStore + ?Sized> OpenDocument<'a, P, S> {
    #[must_use]
    pub fn new(picker: &'a P, store: &'a S) -> Self {
        Self { picker, store }
    }

    /// Returns the tab now displayed, or `None` when the user cancels the
    /// dialog (the session is then unchanged).
    ///
    /// # Errors
    ///
    /// [`OpenFailure`] when the chosen file cannot be read; the session is
    /// then unchanged.
    pub fn execute<'s>(&self, session: &'s mut Session) -> Result<Option<ShownDocument<'s>>, OpenFailure> {
        Ok(self.choose_and_read()?.map(|chosen| chosen.show(session)))
    }

    /// Asks the user for a file and reads it, without touching the session:
    /// the caller then calls [`ChosenDocument::show`]. Lets a caller that shares the session
    /// between threads hold its lock only around [`ChosenDocument::show`], not
    /// across the dialog. Returns `None` when the user cancels.
    ///
    /// # Errors
    ///
    /// [`OpenFailure`] when the chosen file cannot be read.
    pub fn choose_and_read(&self) -> Result<Option<ChosenDocument>, OpenFailure> {
        let Some(path) = self.picker.pick_file(&MARKDOWN_FILTER) else {
            return Ok(None);
        };
        ChosenDocument::read(self.store, path).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdflip_domain::FileFilter;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::Path;

    #[derive(Default)]
    struct FakePicker {
        choice: Option<PathBuf>,
        asked: RefCell<Vec<FileFilter>>,
    }

    impl FakePicker {
        fn choosing(path: &str) -> Self {
            Self {
                choice: Some(PathBuf::from(path)),
                ..Self::default()
            }
        }
    }

    impl FilePicker for FakePicker {
        fn pick_file(&self, filter: &FileFilter) -> Option<PathBuf> {
            self.asked.borrow_mut().push(*filter);
            self.choice.clone()
        }
    }

    /// Files by path, and the canonical path of the other spellings of a
    /// file (`./`, `..`, a symbolic link).
    #[derive(Default)]
    struct FakeStore {
        files: HashMap<PathBuf, Result<String, DocumentError>>,
        canonical: HashMap<PathBuf, PathBuf>,
    }

    impl FakeStore {
        fn with(mut self, path: &str, result: Result<&str, DocumentError>) -> Self {
            self.files.insert(path.into(), result.map(str::to_owned));
            self
        }

        /// `alias` is another spelling of `path`, with the same content.
        fn alias(mut self, alias: &str, path: &str) -> Self {
            let content = self.files[Path::new(path)].clone();
            self.files.insert(alias.into(), content);
            self.canonical.insert(alias.into(), path.into());
            self
        }
    }

    impl FileStore for FakeStore {
        fn read_to_string(&self, path: &Path) -> Result<String, DocumentError> {
            self.files
                .get(path)
                .cloned()
                .unwrap_or(Err(DocumentError::NotFound))
        }

        fn canonical_path(&self, path: &Path) -> PathBuf {
            self.canonical
                .get(path)
                .cloned()
                .unwrap_or_else(|| path.to_path_buf())
        }

        fn write(&self, _path: &Path, _text: &str) -> Result<(), DocumentError> {
            Err(DocumentError::CannotWrite)
        }
    }

    fn open(session: &mut Session, store: &FakeStore, path: &str) -> DocumentId {
        OpenDocument::new(&FakePicker::choosing(path), store)
            .execute(session)
            .unwrap()
            .expect("the dialog was not cancelled")
            .id
    }

    fn previous() -> Session {
        let mut session = Session::new();
        let store = FakeStore::default().with("/docs/previous.md", Ok("previous"));
        open(&mut session, &store, "/docs/previous.md");
        session
    }

    #[test]
    fn opens_the_chosen_file() {
        let picker = FakePicker::choosing("/docs/notes.md");
        let store = FakeStore::default().with("/docs/notes.md", Ok("# Notes"));
        let mut session = Session::new();

        let opened = OpenDocument::new(&picker, &store).execute(&mut session).unwrap();

        let opened = opened.expect("the dialog was not cancelled");
        assert_eq!(opened.document, &Document::new("/docs/notes.md", "# Notes"));
        let id = opened.id;
        assert_eq!(session.current().unwrap().content(), "# Notes");
        assert_eq!(session.current_id(), Some(id));
        assert_eq!(session.window_title(), "notes.md - MdFlip");
    }

    #[test]
    fn a_second_file_opens_in_a_new_tab() {
        let store = FakeStore::default()
            .with("/docs/notes.md", Ok("# Notes"))
            .with("/docs/todo.md", Ok("# Todo"));
        let mut session = Session::new();

        let notes = open(&mut session, &store, "/docs/notes.md");
        let todo = open(&mut session, &store, "/docs/todo.md");

        assert_ne!(notes, todo);
        let names: Vec<_> = session.documents().map(|(_, d)| d.file_name()).collect();
        assert_eq!(names, ["notes.md", "todo.md"]);
        assert_eq!(session.current_id(), Some(todo));
        assert_eq!(session.window_title(), "todo.md - MdFlip");
    }

    #[test]
    fn a_file_already_open_shows_its_tab() {
        let store = FakeStore::default()
            .with("/docs/notes.md", Ok("# Notes"))
            .with("/docs/todo.md", Ok("# Todo"))
            .alias("/docs/./notes.md", "/docs/notes.md")
            .alias("/docs/sub/../notes.md", "/docs/notes.md")
            .alias("/home/reader/link-to-notes.md", "/docs/notes.md");
        let mut session = Session::new();
        let notes = open(&mut session, &store, "/docs/notes.md");
        open(&mut session, &store, "/docs/todo.md");

        for spelling in [
            "/docs/notes.md",
            "/docs/./notes.md",
            "/docs/sub/../notes.md",
            "/home/reader/link-to-notes.md",
        ] {
            let shown = OpenDocument::new(&FakePicker::choosing(spelling), &store)
                .execute(&mut session)
                .unwrap()
                .unwrap();
            assert_eq!((shown.id, shown.new_tab), (notes, false), "{spelling}");
            assert_eq!(session.documents().count(), 2, "{spelling}");
            assert_eq!(session.current_id(), Some(notes));
            assert_eq!(session.current().unwrap().path(), Path::new("/docs/notes.md"));
            assert_eq!(session.window_title(), "notes.md - MdFlip");
        }
    }

    #[test]
    fn asks_for_markdown_files() {
        let picker = FakePicker::default();
        OpenDocument::new(&picker, &FakeStore::default())
            .execute(&mut Session::new())
            .unwrap();
        assert_eq!(*picker.asked.borrow(), [MARKDOWN_FILTER]);
    }

    #[test]
    fn cancelling_keeps_the_previous_document() {
        let mut session = previous();
        let opened = OpenDocument::new(&FakePicker::default(), &FakeStore::default())
            .execute(&mut session)
            .unwrap();
        assert_eq!(opened, None);
        assert_eq!(session.current().unwrap().content(), "previous");
    }

    #[test]
    fn each_read_error_is_reported_and_keeps_the_previous_document() {
        for error in [
            DocumentError::NotFound,
            DocumentError::CannotRead,
            DocumentError::NotUtf8,
        ] {
            let picker = FakePicker::choosing("/docs/locked.md");
            let store = FakeStore::default().with("/docs/locked.md", Err(error));
            let mut session = previous();

            let failure = OpenDocument::new(&picker, &store)
                .execute(&mut session)
                .unwrap_err();

            assert_eq!(failure.error, error);
            assert_eq!(failure.file_name(), "locked.md");
            assert_eq!(
                session.current(),
                Some(&Document::new("/docs/previous.md", "previous"))
            );
            assert_eq!(session.window_title(), "previous.md - MdFlip");
        }
    }

    #[test]
    fn choose_and_read_leaves_the_session_until_shown() {
        let picker = FakePicker::choosing("/docs/notes.md");
        let store = FakeStore::default().with("/docs/notes.md", Ok("# Notes"));
        let mut session = previous();

        let chosen = OpenDocument::new(&picker, &store)
            .choose_and_read()
            .unwrap()
            .unwrap();
        assert_eq!(session.current().unwrap().content(), "previous");
        assert_eq!(chosen.document().content(), "# Notes");

        assert_eq!(
            chosen.show(&mut session).document,
            &Document::new("/docs/notes.md", "# Notes")
        );
        assert_eq!(session.window_title(), "notes.md - MdFlip");
        let cancelling = FakePicker::default();
        let cancelled = OpenDocument::new(&cancelling, &store).choose_and_read();
        assert_eq!(cancelled, Ok(None));
    }

    #[test]
    fn a_failure_names_the_path_and_the_reason() {
        let failure = OpenFailure {
            path: PathBuf::from("locked.md"),
            error: DocumentError::CannotRead,
        };
        assert_eq!(
            failure.to_string(),
            "cannot open locked.md: the file cannot be read"
        );
    }
}
