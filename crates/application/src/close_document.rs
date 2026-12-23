//! Use case: close the document of a tab (ADR 0014).

use crate::Session;
use mdflip_domain::DocumentId;

/// Closes an open document, chosen by its tab. The id comes from the
/// webview: one that names no open document is ignored.
#[derive(Debug, Default, Clone, Copy)]
pub struct CloseDocument;

impl CloseDocument {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Returns the id of the document now displayed: the right-hand
    /// neighbour of the displayed tab closed, else its left-hand one, the
    /// same tab when another one was closed, `None` once nothing is open.
    pub fn execute(self, session: &mut Session, id: DocumentId) -> Option<DocumentId> {
        session.close(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ChosenDocument;
    use mdflip_domain::Document;
    use std::path::PathBuf;

    fn open(session: &mut Session, path: &str) -> DocumentId {
        ChosenDocument::new(PathBuf::from(path), Document::new(path, path))
            .show(session)
            .id
    }

    #[test]
    fn closing_the_displayed_tab_displays_its_neighbour() {
        let mut session = Session::new();
        let notes = open(&mut session, "/docs/notes.md");
        let todo = open(&mut session, "/docs/todo.md");

        assert_eq!(CloseDocument::new().execute(&mut session, todo), Some(notes));
        assert_eq!(session.current_id(), Some(notes));
        assert_eq!(session.document(todo), None);
        assert_eq!(session.window_title(), "notes.md - MdFlip");
    }

    #[test]
    fn closing_another_tab_keeps_the_displayed_one() {
        let mut session = Session::new();
        let notes = open(&mut session, "/docs/notes.md");
        let todo = open(&mut session, "/docs/todo.md");

        assert_eq!(CloseDocument::new().execute(&mut session, notes), Some(todo));
        assert_eq!(session.documents().count(), 1);
        assert_eq!(session.window_title(), "todo.md - MdFlip");
    }

    #[test]
    fn closing_the_last_document_empties_the_session() {
        let mut session = Session::new();
        let notes = open(&mut session, "/docs/notes.md");

        assert_eq!(CloseDocument::new().execute(&mut session, notes), None);
        assert!(session.current().is_none());
        assert_eq!(session.window_title(), "MdFlip");
    }

    #[test]
    fn an_unknown_tab_is_ignored() {
        let mut session = Session::new();
        let notes = open(&mut session, "/docs/notes.md");

        assert_eq!(
            CloseDocument::new().execute(&mut session, DocumentId::new(42)),
            Some(notes)
        );
        assert_eq!(session.documents().count(), 1);
        assert_eq!(
            CloseDocument::new().execute(&mut Session::new(), DocumentId::new(1)),
            None
        );
    }

    #[test]
    fn a_closed_file_opened_again_gets_a_new_tab() {
        let mut session = Session::new();
        open(&mut session, "/docs/notes.md");
        let todo = open(&mut session, "/docs/todo.md");
        CloseDocument::new().execute(&mut session, todo);

        let again = ChosenDocument::new(
            PathBuf::from("/docs/todo.md"),
            Document::new("/docs/todo.md", "new"),
        )
        .show(&mut session);
        assert!(again.new_tab);
        assert_ne!(again.id, todo);
        assert_eq!(again.document.content(), "new");
    }
}
