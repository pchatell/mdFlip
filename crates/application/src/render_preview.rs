//! Use case: render a document for the preview, the mode a file opens in.

use crate::{MarkdownRenderer, RenderedHtml};
use mdflip_domain::Document;

/// Renders a document to sanitized HTML for the preview.
pub struct RenderPreview<'a, R: ?Sized> {
    renderer: &'a R,
}

impl<'a, R: MarkdownRenderer + ?Sized> RenderPreview<'a, R> {
    #[must_use]
    pub fn new(renderer: &'a R) -> Self {
        Self { renderer }
    }

    /// The HTML of the document. An empty document gives empty HTML, not an
    /// error.
    #[must_use]
    pub fn execute(&self, document: &Document) -> RenderedHtml {
        self.renderer.render(document.content())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Wraps the text in a paragraph and remembers what it rendered.
    #[derive(Default)]
    struct FakeRenderer(RefCell<Vec<String>>);

    impl MarkdownRenderer for FakeRenderer {
        fn render(&self, markdown: &str) -> RenderedHtml {
            self.0.borrow_mut().push(markdown.to_owned());
            if markdown.is_empty() {
                RenderedHtml::default()
            } else {
                RenderedHtml::new(format!("<p>{markdown}</p>"))
            }
        }
    }

    #[test]
    fn renders_the_content_of_the_document() {
        let renderer = FakeRenderer::default();
        let html = RenderPreview::new(&renderer).execute(&Document::new("a.md", "text"));
        assert_eq!(html.as_str(), "<p>text</p>");
        assert_eq!(*renderer.0.borrow(), ["text"]);
    }

    #[test]
    fn an_empty_document_gives_empty_html() {
        let renderer = FakeRenderer::default();
        let html = RenderPreview::new(&renderer).execute(&Document::new("empty.md", ""));
        assert_eq!(html, RenderedHtml::default());
    }
}
