//! The state of the window: the document currently displayed.

use mdflip_domain::{Document, window_title};

/// What the window shows. Starts empty.
#[derive(Debug, Default)]
pub struct Session {
    current: Option<Document>,
}

impl Session {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The document displayed, if any.
    #[must_use]
    pub fn current(&self) -> Option<&Document> {
        self.current.as_ref()
    }

    /// The window title for the document displayed.
    #[must_use]
    pub fn window_title(&self) -> String {
        window_title(self.current())
    }

    /// Displays `document` in place of the current one.
    pub(crate) fn show(&mut self, document: Document) -> &Document {
        self.current.insert(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_session_shows_nothing() {
        let session = Session::new();
        assert!(session.current().is_none());
        assert_eq!(session.window_title(), "MdFlip");
    }

    #[test]
    fn showing_a_document_replaces_the_current_one() {
        let mut session = Session::new();
        session.show(Document::new("a.md", "a"));
        session.show(Document::new("b.md", "b"));
        assert_eq!(session.current(), Some(&Document::new("b.md", "b")));
        assert_eq!(session.window_title(), "b.md - MdFlip");
    }
}
