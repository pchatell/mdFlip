//! Use case: render a document for the preview, the mode a file opens in.

use crate::{ImageStore, MarkdownRenderer, PreviewImage, RenderedHtml};
use mdflip_domain::{Document, ImageSource, MAX_IMAGE_BYTES, data_url, image_mime, resolve_image};
use std::path::Path;

/// Renders a document to sanitized HTML for the preview, its local images
/// inlined (ADR 0012).
pub struct RenderPreview<'a, R: ?Sized, I: ?Sized> {
    renderer: &'a R,
    images: &'a I,
}

impl<'a, R: MarkdownRenderer + ?Sized, I: ImageStore + ?Sized> RenderPreview<'a, R, I> {
    #[must_use]
    pub fn new(renderer: &'a R, images: &'a I) -> Self {
        Self { renderer, images }
    }

    /// The HTML of the document. An empty document gives empty HTML, not an
    /// error.
    ///
    /// An `http(s)` image is left to the webview. A relative image is read
    /// from the document's folder or one of its subfolders and inlined as a
    /// `data:` URL; one that is missing, unreadable, of an unsupported
    /// format or larger than [`MAX_IMAGE_BYTES`], and any other source, is
    /// shown as a placeholder. Nothing outside the document's folder is read.
    #[must_use]
    pub fn execute(&self, document: &Document) -> RenderedHtml {
        self.renderer
            .render(document.content(), &|src| self.image(document.path(), src))
    }

    fn image(&self, document: &Path, src: &str) -> PreviewImage {
        let target = match ImageSource::parse(src) {
            ImageSource::Remote(_) => return PreviewImage::Remote,
            ImageSource::Unsupported => return PreviewImage::Placeholder,
            ImageSource::Local(target) => target,
        };
        let Some(path) = resolve_image(document, &target) else {
            return PreviewImage::Placeholder;
        };
        let Some(mime) = image_mime(&path) else {
            return PreviewImage::Placeholder;
        };
        self.images
            .read(&path, MAX_IMAGE_BYTES)
            .map_or(PreviewImage::Placeholder, |bytes| {
                PreviewImage::Inline(data_url(mime, &bytes))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ImageError;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::fmt::Write as _;
    use std::path::PathBuf;

    /// Wraps the text in a paragraph, then lists how each image `src` of
    /// `srcs` would be shown, and remembers what it rendered.
    #[derive(Default)]
    struct FakeRenderer {
        rendered: RefCell<Vec<String>>,
        srcs: Vec<&'static str>,
    }

    impl FakeRenderer {
        fn with_images(srcs: &[&'static str]) -> Self {
            Self {
                srcs: srcs.to_vec(),
                ..Self::default()
            }
        }
    }

    impl MarkdownRenderer for FakeRenderer {
        fn render(&self, markdown: &str, images: &dyn Fn(&str) -> PreviewImage) -> RenderedHtml {
            self.rendered.borrow_mut().push(markdown.to_owned());
            if markdown.is_empty() {
                return RenderedHtml::default();
            }
            let mut html = format!("<p>{markdown}</p>");
            for src in &self.srcs {
                let _ = write!(html, "\n{src}: {:?}", images(src));
            }
            RenderedHtml::new(html)
        }
    }

    /// Image files in memory, with the paths asked for.
    #[derive(Default)]
    struct FakeImages {
        files: HashMap<PathBuf, Result<Vec<u8>, ImageError>>,
        asked: RefCell<Vec<(PathBuf, u64)>>,
    }

    impl FakeImages {
        fn with(mut self, path: &str, file: Result<&[u8], ImageError>) -> Self {
            self.files.insert(PathBuf::from(path), file.map(<[u8]>::to_vec));
            self
        }
    }

    impl ImageStore for FakeImages {
        fn read(&self, path: &Path, max_bytes: u64) -> Result<Vec<u8>, ImageError> {
            self.asked.borrow_mut().push((path.to_path_buf(), max_bytes));
            self.files.get(path).cloned().unwrap_or(Err(ImageError::NotFound))
        }
    }

    fn shown(images: &FakeImages, document: &str, src: &'static str) -> PreviewImage {
        let renderer = FakeRenderer::with_images(&[src]);
        let html = RenderPreview::new(&renderer, images)
            .execute(&Document::new(document, "text"))
            .into_string();
        let images = html.split_once(": ").expect("one image").1;
        match images {
            "Remote" => PreviewImage::Remote,
            "Placeholder" => PreviewImage::Placeholder,
            inline => PreviewImage::Inline(
                inline
                    .strip_prefix("Inline(\"")
                    .and_then(|url| url.strip_suffix("\")"))
                    .expect("an inline image")
                    .to_owned(),
            ),
        }
    }

    #[test]
    fn renders_the_content_of_the_document() {
        let renderer = FakeRenderer::default();
        let html =
            RenderPreview::new(&renderer, &FakeImages::default()).execute(&Document::new("a.md", "text"));
        assert_eq!(html.as_str(), "<p>text</p>");
        assert_eq!(*renderer.rendered.borrow(), ["text"]);
    }

    #[test]
    fn an_empty_document_gives_empty_html() {
        let renderer = FakeRenderer::default();
        let html =
            RenderPreview::new(&renderer, &FakeImages::default()).execute(&Document::new("empty.md", ""));
        assert_eq!(html, RenderedHtml::default());
    }

    #[test]
    fn a_relative_image_is_read_from_the_folder_of_the_document_and_inlined() {
        let images = FakeImages::default().with("/notes/docs/img/logo.png", Ok(b"foo"));
        assert_eq!(
            shown(&images, "/notes/docs/guide.md", "img/logo.png"),
            PreviewImage::Inline("data:image/png;base64,Zm9v".into())
        );
        assert_eq!(
            *images.asked.borrow(),
            [(PathBuf::from("/notes/docs/img/logo.png"), MAX_IMAGE_BYTES)]
        );
    }

    #[test]
    fn a_percent_encoded_svg_gets_its_mime_type() {
        let images = FakeImages::default().with("/notes/my logo.SVG", Ok(b"<svg/>"));
        assert_eq!(
            shown(&images, "/notes/guide.md", "my%20logo.SVG"),
            PreviewImage::Inline("data:image/svg+xml;base64,PHN2Zy8+".into())
        );
    }

    #[test]
    fn an_image_that_cannot_be_read_is_a_placeholder() {
        let images = FakeImages::default()
            .with("/notes/locked.png", Err(ImageError::CannotRead))
            .with("/notes/huge.png", Err(ImageError::TooLarge));
        for src in ["missing.png", "locked.png", "huge.png"] {
            assert_eq!(
                shown(&images, "/notes/guide.md", src),
                PreviewImage::Placeholder,
                "{src}"
            );
        }
    }

    #[test]
    fn a_remote_image_is_left_to_the_webview() {
        let images = FakeImages::default();
        assert_eq!(
            shown(&images, "/notes/guide.md", "https://example.com/logo.png"),
            PreviewImage::Remote
        );
        assert!(images.asked.borrow().is_empty());
    }

    #[test]
    fn nothing_outside_the_folder_of_the_document_is_read() {
        let images = FakeImages::default()
            .with("/notes/logo.png", Ok(b"x"))
            .with("/etc/logo.png", Ok(b"x"))
            .with("/notes/docs/page.html", Ok(b"x"));
        for src in [
            "../logo.png",
            "/etc/logo.png",
            "file:///etc/logo.png",
            "data:image/png;base64,eA==",
            "javascript:alert(1)",
            "page.html",
            "",
        ] {
            assert_eq!(
                shown(&images, "/notes/docs/guide.md", src),
                PreviewImage::Placeholder,
                "{src:?}"
            );
        }
        assert!(
            images.asked.borrow().is_empty(),
            "read {:?}",
            images.asked.borrow()
        );
    }
}
