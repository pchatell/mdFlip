//! Use case: open a Markdown file chosen by the user.

use crate::{FilePicker, FileStore, Session};
use mdflip_domain::{Document, DocumentError, MARKDOWN_FILTER, file_name};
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

/// A document read by [`OpenDocument::choose_and_read`], not yet displayed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenDocument(Document);

impl ChosenDocument {
    pub(crate) fn new(document: Document) -> Self {
        Self(document)
    }

    /// The document read, to render it before it is displayed.
    #[must_use]
    pub fn document(&self) -> &Document {
        &self.0
    }

    /// Displays the document; returns it as now displayed.
    pub fn show(self, session: &mut Session) -> &Document {
        session.show(self.0)
    }
}

/// Asks the user for a Markdown file, reads it and displays it.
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

    /// Returns the document now displayed, or `None` when the user cancels
    /// the dialog (the session is then unchanged).
    ///
    /// # Errors
    ///
    /// [`OpenFailure`] when the chosen file cannot be read; the session is
    /// then unchanged.
    pub fn execute<'s>(&self, session: &'s mut Session) -> Result<Option<&'s Document>, OpenFailure> {
        Ok(self.choose_and_read()?.map(|chosen| chosen.show(session)))
    }

    /// Asks the user for a file and reads it, without touching the session:
    /// the caller then calls [`ChosenDocument::show`]. Lets a caller that shares the session
    /// between threads hold its lock only around [`Session::show`], not
    /// across the dialog. Returns `None` when the user cancels.
    ///
    /// # Errors
    ///
    /// [`OpenFailure`] when the chosen file cannot be read.
    pub fn choose_and_read(&self) -> Result<Option<ChosenDocument>, OpenFailure> {
        let Some(path) = self.picker.pick_file(&MARKDOWN_FILTER) else {
            return Ok(None);
        };
        match self.store.read_to_string(&path) {
            Ok(content) => Ok(Some(ChosenDocument::new(Document::new(path, content)))),
            Err(error) => Err(OpenFailure { path, error }),
        }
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

    #[derive(Default)]
    struct FakeStore(HashMap<PathBuf, Result<String, DocumentError>>);

    impl FakeStore {
        fn with(mut self, path: &str, result: Result<&str, DocumentError>) -> Self {
            self.0.insert(path.into(), result.map(str::to_owned));
            self
        }
    }

    impl FileStore for FakeStore {
        fn read_to_string(&self, path: &Path) -> Result<String, DocumentError> {
            self.0.get(path).cloned().unwrap_or(Err(DocumentError::NotFound))
        }
    }

    fn previous() -> Session {
        let mut session = Session::new();
        session.show(Document::new("/docs/previous.md", "previous"));
        session
    }

    #[test]
    fn opens_the_chosen_file() {
        let picker = FakePicker::choosing("/docs/notes.md");
        let store = FakeStore::default().with("/docs/notes.md", Ok("# Notes"));
        let mut session = Session::new();

        let opened = OpenDocument::new(&picker, &store).execute(&mut session).unwrap();

        assert_eq!(opened, Some(&Document::new("/docs/notes.md", "# Notes")));
        assert_eq!(session.current().unwrap().content(), "# Notes");
        assert_eq!(session.window_title(), "notes.md - MdFlip");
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
            chosen.show(&mut session),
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
