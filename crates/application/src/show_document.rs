//! Use case: display the document of a tab (ADR 0013).

use crate::{Session, ShownDocument};
use mdflip_domain::DocumentId;

/// Displays an open document, chosen by its tab. The id comes from the
/// webview: one that names no open document is ignored.
#[derive(Debug, Default, Clone, Copy)]
pub struct ShowDocument;

impl ShowDocument {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Returns the tab now displayed, or `None` when no open document has
    /// that id: the session is then unchanged.
    pub fn execute(self, session: &mut Session, id: DocumentId) -> Option<ShownDocument<'_>> {
        session.show(id)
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
    fn shows_the_document_of_a_tab() {
        let mut session = Session::new();
        let notes = open(&mut session, "/docs/notes.md");
        open(&mut session, "/docs/todo.md");

        let shown = ShowDocument::new().execute(&mut session, notes).unwrap();

        assert_eq!(shown.id, notes);
        assert_eq!(shown.document.file_name(), "notes.md");
        assert_eq!(session.current_id(), Some(notes));
        assert_eq!(session.window_title(), "notes.md - MdFlip");
    }

    #[test]
    fn an_unknown_tab_is_ignored() {
        let mut session = Session::new();
        let notes = open(&mut session, "/docs/notes.md");

        assert_eq!(
            ShowDocument::new().execute(&mut session, DocumentId::new(42)),
            None
        );
        assert_eq!(session.current_id(), Some(notes));
    }

    #[test]
    fn nothing_is_shown_in_an_empty_session() {
        assert_eq!(
            ShowDocument::new().execute(&mut Session::new(), DocumentId::new(1)),
            None
        );
    }
}
