//! Use case: save the edited text of a tab to its file (#10, ADR 0018).

use crate::{FileStore, Session};
use mdflip_domain::{DocumentError, DocumentId, file_name};
use std::fmt;
use std::path::PathBuf;

/// A tab whose text could not be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFailure {
    /// The file of the tab; empty for an id that names no open document.
    pub path: PathBuf,
    pub error: DocumentError,
}

impl SaveFailure {
    /// The name of the file, without its folder; empty for an unknown tab.
    #[must_use]
    pub fn file_name(&self) -> String {
        if self.path.as_os_str().is_empty() {
            String::new()
        } else {
            file_name(&self.path)
        }
    }
}

impl fmt::Display for SaveFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.as_os_str().is_empty() {
            write!(f, "cannot save: {}", self.error)
        } else {
            write!(f, "cannot save {}: {}", self.path.display(), self.error)
        }
    }
}

impl std::error::Error for SaveFailure {}

/// Writes the text edited in a tab to the file the session holds for that
/// tab. The id comes from the webview, never a path: the webview cannot
/// choose which file is written.
pub struct SaveDocument<'a, S: ?Sized> {
    store: &'a S,
}

impl<'a, S: FileStore + ?Sized> SaveDocument<'a, S> {
    #[must_use]
    pub fn new(store: &'a S) -> Self {
        Self { store }
    }

    /// Writes `text` to the file of the tab `id`; the tab then holds `text`
    /// as its saved text.
    ///
    /// # Errors
    ///
    /// [`SaveFailure`] with [`DocumentError::CannotWrite`] when the file
    /// cannot be written, or [`DocumentError::NotFound`] and no path when no
    /// open document has that id. The tab then keeps the text it had.
    pub fn execute(&self, session: &mut Session, id: DocumentId, text: &str) -> Result<(), SaveFailure> {
        let Some(document) = session.document_mut(id) else {
            return Err(SaveFailure {
                path: PathBuf::new(),
                error: DocumentError::NotFound,
            });
        };
        self.store
            .write(document.path(), text)
            .map_err(|error| SaveFailure {
                path: document.path().to_path_buf(),
                error,
            })?;
        document.mark_saved(text);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ChosenDocument;
    use mdflip_domain::Document;
    use std::cell::RefCell;
    use std::collections::{HashMap, HashSet};
    use std::path::Path;

    /// Files in memory; those marked read-only refuse to be written.
    #[derive(Default)]
    struct MemoryStore {
        files: RefCell<HashMap<PathBuf, String>>,
        read_only: HashSet<PathBuf>,
    }

    impl FileStore for MemoryStore {
        fn read_to_string(&self, path: &Path) -> Result<String, DocumentError> {
            self.files
                .borrow()
                .get(path)
                .cloned()
                .ok_or(DocumentError::NotFound)
        }

        fn canonical_path(&self, path: &Path) -> PathBuf {
            path.to_path_buf()
        }

        fn write(&self, path: &Path, text: &str) -> Result<(), DocumentError> {
            if self.read_only.contains(path) {
                return Err(DocumentError::CannotWrite);
            }
            self.files
                .borrow_mut()
                .insert(path.to_path_buf(), text.to_owned());
            Ok(())
        }
    }

    fn open(session: &mut Session, path: &str, content: &str) -> DocumentId {
        ChosenDocument::new(PathBuf::from(path), Document::new(path, content))
            .show(session)
            .id
    }

    #[test]
    fn the_text_is_written_to_the_file_of_the_tab_and_becomes_its_saved_text() {
        let store = MemoryStore::default();
        let mut session = Session::new();
        let notes = open(&mut session, "/docs/notes.md", "# Notes\n");
        let todo = open(&mut session, "/docs/todo.md", "# Todo\n");

        SaveDocument::new(&store)
            .execute(&mut session, notes, "# Notes\n\nMore.\n")
            .unwrap();

        assert_eq!(
            store.read_to_string(Path::new("/docs/notes.md")).unwrap(),
            "# Notes\n\nMore.\n"
        );
        let saved = session.document(notes).unwrap();
        assert_eq!(saved.content(), "# Notes\n\nMore.\n");
        assert!(!saved.has_changes("# Notes\n\nMore.\n"));
        assert_eq!(session.document(todo).unwrap().content(), "# Todo\n");
        assert_eq!(session.current_id(), Some(todo), "saving displays no other tab");
        assert!(store.read_to_string(Path::new("/docs/todo.md")).is_err());
    }

    #[test]
    fn a_file_that_cannot_be_written_keeps_the_tab_as_it_was() {
        let store = MemoryStore {
            read_only: HashSet::from([PathBuf::from("/docs/notes.md")]),
            ..MemoryStore::default()
        };
        let mut session = Session::new();
        let notes = open(&mut session, "/docs/notes.md", "# Notes\n");

        let failure = SaveDocument::new(&store)
            .execute(&mut session, notes, "# Notes\n\nMore.\n")
            .unwrap_err();

        assert_eq!(failure.error, DocumentError::CannotWrite);
        assert_eq!(failure.file_name(), "notes.md");
        assert_eq!(
            failure.to_string(),
            format!(
                "cannot save {}: the file cannot be written",
                Path::new("/docs/notes.md").display()
            )
        );
        let document = session.document(notes).unwrap();
        assert_eq!(document.content(), "# Notes\n");
        assert!(document.has_changes("# Notes\n\nMore.\n"));
    }

    #[test]
    fn an_unknown_tab_writes_nothing() {
        let store = MemoryStore::default();
        let mut session = Session::new();
        open(&mut session, "/docs/notes.md", "# Notes\n");

        let failure = SaveDocument::new(&store)
            .execute(&mut session, DocumentId::new(99), "text")
            .unwrap_err();

        assert_eq!(failure.error, DocumentError::NotFound);
        assert_eq!(failure.file_name(), "");
        assert_eq!(failure.to_string(), "cannot save: the file does not exist");
        assert!(store.files.borrow().is_empty());
    }
}
