//! The documents open in the window, one tab each (ADR 0014): their order,
//! which one is displayed, and the rule that a file is open at most once.

use crate::Document;
use std::path::{Path, PathBuf};

/// Names an open document for as long as it is open. Given by the backend,
/// never reused while the app runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocumentId(u64);

impl DocumentId {
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// What [`OpenDocuments::open`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opened {
    /// The document got a new tab, at the end.
    New(DocumentId),
    /// The file was already open: its tab is displayed, with the document
    /// it holds, and the one just read is dropped.
    Existing(DocumentId),
}

impl Opened {
    /// The tab now displayed.
    #[must_use]
    pub const fn id(self) -> DocumentId {
        match self {
            Self::New(id) | Self::Existing(id) => id,
        }
    }
}

#[derive(Debug)]
struct Entry {
    id: DocumentId,
    /// The canonical path of the file: two spellings of one file share it.
    key: PathBuf,
    document: Document,
}

/// The open documents, in the order they were opened, and the one
/// displayed. Starts empty.
#[derive(Debug, Default)]
pub struct OpenDocuments {
    entries: Vec<Entry>,
    displayed: Option<DocumentId>,
    last_id: u64,
}

impl OpenDocuments {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens `document`, whose file has the canonical path `key`, and
    /// displays it. A file already open is not opened twice: its tab is
    /// displayed instead. Returns what was done and the document displayed.
    pub fn open(&mut self, key: PathBuf, document: Document) -> (Opened, &Document) {
        let (opened, index) = if let Some(index) = self.entries.iter().position(|entry| entry.key == key) {
            (Opened::Existing(self.entries[index].id), index)
        } else {
            self.last_id += 1;
            let id = DocumentId(self.last_id);
            self.entries.push(Entry { id, key, document });
            (Opened::New(id), self.entries.len() - 1)
        };
        self.displayed = Some(opened.id());
        (opened, &self.entries[index].document)
    }

    /// Displays the document `id`. Returns it, or `None` when no open
    /// document has that id: the displayed one then stays.
    pub fn show(&mut self, id: DocumentId) -> Option<&Document> {
        let index = self.index_of(id)?;
        self.displayed = Some(id);
        Some(&self.entries[index].document)
    }

    /// Closes the document `id` and returns the id now displayed, if any.
    /// Closing the displayed tab displays its right-hand neighbour, or the
    /// left-hand one when it was the last of the row; closing another tab
    /// keeps the displayed one. An id that names no open document changes
    /// nothing. The ids of closed tabs are not given again.
    pub fn close(&mut self, id: DocumentId) -> Option<DocumentId> {
        if let Some(index) = self.index_of(id) {
            self.entries.remove(index);
            if self.displayed == Some(id) {
                let neighbour = self.entries.get(index).or_else(|| self.entries.last());
                self.displayed = neighbour.map(|entry| entry.id);
            }
        }
        self.displayed
    }

    /// The tab of the file with the canonical path `key`, if it is open.
    #[must_use]
    pub fn find(&self, key: &Path) -> Option<DocumentId> {
        self.entries
            .iter()
            .find(|entry| entry.key == key)
            .map(|entry| entry.id)
    }

    /// The open document `id`, if any.
    #[must_use]
    pub fn get(&self, id: DocumentId) -> Option<&Document> {
        self.index_of(id).map(|index| &self.entries[index].document)
    }

    /// The open document `id`, to change it (a save), if any.
    pub fn get_mut(&mut self, id: DocumentId) -> Option<&mut Document> {
        self.index_of(id).map(|index| &mut self.entries[index].document)
    }

    /// The id of the document displayed, if any.
    #[must_use]
    pub fn displayed_id(&self) -> Option<DocumentId> {
        self.displayed
    }

    /// The document displayed, if any.
    #[must_use]
    pub fn displayed(&self) -> Option<&Document> {
        self.displayed.and_then(|id| self.get(id))
    }

    /// The open documents, in the order they were opened.
    pub fn iter(&self) -> impl Iterator<Item = (DocumentId, &Document)> {
        self.entries.iter().map(|entry| (entry.id, &entry.document))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn index_of(&self, id: DocumentId) -> Option<usize> {
        self.entries.iter().position(|entry| entry.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(documents: &mut OpenDocuments, path: &str) -> Opened {
        documents.open(PathBuf::from(path), Document::new(path, path)).0
    }

    fn names(documents: &OpenDocuments) -> Vec<String> {
        documents
            .iter()
            .map(|(_, document)| document.file_name())
            .collect()
    }

    #[test]
    fn nothing_is_open_at_first() {
        let documents = OpenDocuments::new();
        assert!(documents.is_empty());
        assert_eq!(documents.len(), 0);
        assert_eq!(documents.displayed(), None);
        assert_eq!(documents.displayed_id(), None);
    }

    #[test]
    fn each_file_gets_a_tab_in_the_order_opened_and_the_last_is_displayed() {
        let mut documents = OpenDocuments::new();
        let notes = open(&mut documents, "/docs/notes.md");
        let todo = open(&mut documents, "/docs/todo.md");

        assert!(matches!(notes, Opened::New(_)));
        assert!(matches!(todo, Opened::New(_)));
        assert_ne!(notes.id(), todo.id());
        assert_eq!(names(&documents), ["notes.md", "todo.md"]);
        assert_eq!(documents.displayed_id(), Some(todo.id()));
        assert_eq!(documents.displayed().unwrap().file_name(), "todo.md");
    }

    #[test]
    fn a_file_already_open_displays_its_tab_and_keeps_its_document() {
        let mut documents = OpenDocuments::new();
        let notes = open(&mut documents, "/docs/notes.md").id();
        open(&mut documents, "/docs/todo.md");

        let (again, shown) = documents.open(
            PathBuf::from("/docs/notes.md"),
            Document::new("/docs/./notes.md", "read again"),
        );

        assert_eq!(again, Opened::Existing(notes));
        assert_eq!(shown.content(), "/docs/notes.md");
        assert_eq!(documents.len(), 2);
        assert_eq!(documents.displayed_id(), Some(notes));
        assert_eq!(documents.displayed().unwrap().content(), "/docs/notes.md");
    }

    #[test]
    fn showing_a_tab_displays_it() {
        let mut documents = OpenDocuments::new();
        let notes = open(&mut documents, "/docs/notes.md").id();
        open(&mut documents, "/docs/todo.md");

        assert_eq!(documents.show(notes).unwrap().file_name(), "notes.md");
        assert_eq!(documents.displayed_id(), Some(notes));
    }

    #[test]
    fn an_unknown_id_is_ignored() {
        let mut documents = OpenDocuments::new();
        let notes = open(&mut documents, "/docs/notes.md").id();

        assert_eq!(documents.show(DocumentId::new(99)), None);
        assert_eq!(documents.get(DocumentId::new(99)), None);
        assert_eq!(documents.displayed_id(), Some(notes));
    }

    fn ids(documents: &OpenDocuments) -> Vec<DocumentId> {
        documents.iter().map(|(id, _)| id).collect()
    }

    #[test]
    fn closing_the_displayed_tab_displays_its_right_hand_neighbour() {
        let mut documents = OpenDocuments::new();
        let a = open(&mut documents, "a.md").id();
        let b = open(&mut documents, "b.md").id();
        let c = open(&mut documents, "c.md").id();
        documents.show(b);

        assert_eq!(documents.close(b), Some(c));
        assert_eq!(documents.displayed_id(), Some(c));
        assert_eq!(ids(&documents), [a, c]);
    }

    #[test]
    fn closing_the_displayed_last_tab_displays_its_left_hand_neighbour() {
        let mut documents = OpenDocuments::new();
        let a = open(&mut documents, "a.md").id();
        let b = open(&mut documents, "b.md").id();

        assert_eq!(documents.close(b), Some(a));
        assert_eq!(documents.displayed().unwrap().file_name(), "a.md");
        assert_eq!(ids(&documents), [a]);
    }

    #[test]
    fn closing_another_tab_keeps_the_displayed_one() {
        let mut documents = OpenDocuments::new();
        let a = open(&mut documents, "a.md").id();
        let b = open(&mut documents, "b.md").id();

        assert_eq!(documents.close(a), Some(b));
        assert_eq!(documents.displayed_id(), Some(b));
        assert_eq!(documents.get(a), None);
        assert_eq!(documents.find(Path::new("a.md")), None);
    }

    #[test]
    fn closing_the_only_tab_leaves_nothing_displayed() {
        let mut documents = OpenDocuments::new();
        let a = open(&mut documents, "a.md").id();

        assert_eq!(documents.close(a), None);
        assert!(documents.is_empty());
        assert_eq!(documents.displayed(), None);
        assert_eq!(documents.close(a), None);
    }

    #[test]
    fn closing_an_unknown_tab_changes_nothing() {
        let mut documents = OpenDocuments::new();
        let a = open(&mut documents, "a.md").id();
        let b = open(&mut documents, "b.md").id();

        assert_eq!(documents.close(DocumentId::new(99)), Some(b));
        assert_eq!(ids(&documents), [a, b]);
    }

    #[test]
    fn a_closed_file_opened_again_gets_a_new_id() {
        let mut documents = OpenDocuments::new();
        let a = open(&mut documents, "a.md").id();
        let b = open(&mut documents, "b.md").id();
        documents.close(b);

        let again = open(&mut documents, "b.md");
        assert!(matches!(again, Opened::New(_)));
        assert_ne!(again.id(), b);
        assert_ne!(again.id(), a);
    }

    #[test]
    fn an_open_document_can_be_changed_through_its_id() {
        let mut documents = OpenDocuments::new();
        let a = open(&mut documents, "a.md").id();
        open(&mut documents, "b.md");

        documents.get_mut(a).unwrap().mark_saved("saved");
        assert_eq!(documents.get(a).unwrap().content(), "saved");
        assert!(documents.get_mut(DocumentId::new(99)).is_none());
    }

    #[test]
    fn ids_are_numbers_never_reused() {
        let mut documents = OpenDocuments::new();
        let first = open(&mut documents, "a.md").id();
        let second = open(&mut documents, "b.md").id();
        assert_eq!(first.get(), 1);
        assert_eq!(second, DocumentId::new(2));
        assert_eq!(documents.find(Path::new("b.md")), Some(second));
        assert_eq!(documents.find(Path::new("c.md")), None);
    }
}
