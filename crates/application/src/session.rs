//! The state of the window: the documents open in tabs and the one
//! displayed (ADR 0014).

use crate::{ChosenDocument, ShownDocument};
use mdflip_domain::{Document, DocumentId, OpenDocuments, Opened, window_title};

/// What the window shows. Starts empty.
#[derive(Debug, Default)]
pub struct Session {
    documents: OpenDocuments,
}

impl Session {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The document displayed, if any.
    #[must_use]
    pub fn current(&self) -> Option<&Document> {
        self.documents.displayed()
    }

    /// The id of the document displayed, if any.
    #[must_use]
    pub fn current_id(&self) -> Option<DocumentId> {
        self.documents.displayed_id()
    }

    /// The open document `id`, if any.
    #[must_use]
    pub fn document(&self, id: DocumentId) -> Option<&Document> {
        self.documents.get(id)
    }

    /// The open documents, one per tab, in the order they were opened.
    pub fn documents(&self) -> impl Iterator<Item = (DocumentId, &Document)> {
        self.documents.iter()
    }

    /// The window title for the document displayed.
    #[must_use]
    pub fn window_title(&self) -> String {
        window_title(self.current())
    }

    /// Opens a document read from disk in a new tab, or displays the tab of
    /// its file when it is already open.
    pub(crate) fn open(&mut self, chosen: ChosenDocument) -> ShownDocument<'_> {
        let (key, document) = chosen.into_parts();
        let (opened, document) = self.documents.open(key, document);
        ShownDocument {
            id: opened.id(),
            new_tab: matches!(opened, Opened::New(_)),
            document,
        }
    }

    /// Displays the open document `id`, or nothing when there is none.
    pub(crate) fn show(&mut self, id: DocumentId) -> Option<ShownDocument<'_>> {
        let document = self.documents.show(id)?;
        Some(ShownDocument {
            id,
            new_tab: false,
            document,
        })
    }

    /// The open document `id`, to record a save, if any.
    pub(crate) fn document_mut(&mut self, id: DocumentId) -> Option<&mut Document> {
        self.documents.get_mut(id)
    }

    /// Closes the open document `id`; returns the id now displayed, if any.
    pub(crate) fn close(&mut self, id: DocumentId) -> Option<DocumentId> {
        self.documents.close(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn chosen(path: &str, content: &str) -> ChosenDocument {
        ChosenDocument::new(PathBuf::from(path), Document::new(path, content))
    }

    #[test]
    fn a_new_session_shows_nothing() {
        let session = Session::new();
        assert!(session.current().is_none());
        assert!(session.current_id().is_none());
        assert_eq!(session.documents().count(), 0);
        assert_eq!(session.window_title(), "MdFlip");
    }

    #[test]
    fn opening_a_second_document_adds_a_tab_and_displays_it() {
        let mut session = Session::new();
        let a = session.open(chosen("a.md", "a")).id;
        let b = session.open(chosen("b.md", "b"));
        assert!(b.new_tab);
        let b = b.id;
        assert_eq!(session.current(), Some(&Document::new("b.md", "b")));
        assert_eq!(session.current_id(), Some(b));
        assert_eq!(session.document(a), Some(&Document::new("a.md", "a")));
        assert_eq!(session.documents().count(), 2);
        assert_eq!(session.window_title(), "b.md - MdFlip");
    }

    #[test]
    fn showing_a_tab_changes_the_window_title() {
        let mut session = Session::new();
        let a = session.open(chosen("a.md", "a")).id;
        session.open(chosen("b.md", "b"));

        let shown = session.show(a).expect("a.md is open");
        assert_eq!(shown.document.content(), "a");
        assert!(!shown.new_tab);
        assert_eq!(session.window_title(), "a.md - MdFlip");
    }

    #[test]
    fn showing_an_unknown_tab_changes_nothing() {
        let mut session = Session::new();
        let a = session.open(chosen("a.md", "a")).id;
        assert!(session.show(DocumentId::new(a.get() + 1)).is_none());
        assert_eq!(session.current_id(), Some(a));
        assert_eq!(session.window_title(), "a.md - MdFlip");
    }

    #[test]
    fn closing_the_displayed_tab_shows_its_neighbour_in_the_title() {
        let mut session = Session::new();
        let a = session.open(chosen("a.md", "a")).id;
        let b = session.open(chosen("b.md", "b")).id;

        assert_eq!(session.close(b), Some(a));
        assert_eq!(session.window_title(), "a.md - MdFlip");
        assert_eq!(session.close(a), None);
        assert_eq!(session.window_title(), "MdFlip");
    }
}
