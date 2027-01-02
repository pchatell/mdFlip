//! Ports: what the use cases need from the outside world.

use mdflip_domain::{DocumentError, FileFilter, Settings};
use std::fmt;
use std::path::{Path, PathBuf};

/// Reads and writes files.
pub trait FileStore {
    /// The whole file as UTF-8 text.
    ///
    /// # Errors
    ///
    /// [`DocumentError`] when the file is missing, unreadable or not UTF-8.
    fn read_to_string(&self, path: &Path) -> Result<String, DocumentError>;

    /// The canonical form of `path`: absolute, with `.`, `..` and symbolic
    /// links resolved, so that two spellings of one file compare equal.
    /// `path` as it is when it cannot be resolved.
    fn canonical_path(&self, path: &Path) -> PathBuf;

    /// Replaces the whole file with `text`, as UTF-8 (#10, ADR 0018). The
    /// file is either left as it was or holds all of `text`, never part of
    /// it. A file that no longer exists is created again.
    ///
    /// # Errors
    ///
    /// [`DocumentError::CannotWrite`] when the file is read-only or cannot be
    /// written (folder rights, a full disk, an I/O error); the file is then
    /// unchanged.
    fn write(&self, path: &Path, text: &str) -> Result<(), DocumentError>;
}

/// Lets the user choose a file to open (a native dialog in the app).
pub trait FilePicker {
    /// The chosen file, or `None` when the user cancels.
    fn pick_file(&self, filter: &FileFilter) -> Option<PathBuf>;
}

/// HTML rendered from Markdown by a [`MarkdownRenderer`], already sanitized:
/// safe to show in the window as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderedHtml(String);

impl RenderedHtml {
    /// Wraps HTML that the renderer has sanitized.
    #[must_use]
    pub fn new(html: impl Into<String>) -> Self {
        Self(html.into())
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

/// How the preview shows one image of a document, decided by
/// [`RenderPreview`](crate::RenderPreview) from its `src`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewImage {
    /// An `http(s)` image: its `src` is kept, the webview loads it.
    Remote,
    /// A local image read from disk: its `src` becomes this `data:` URL.
    Inline(String),
    /// A missing, unreadable, unsupported or too large image: a placeholder
    /// showing its alt text takes its place.
    Placeholder,
}

/// Turns Markdown into HTML for the preview.
pub trait MarkdownRenderer {
    /// The HTML of `markdown`, with every script and dangerous attribute
    /// removed. Each image is shown as `images` says for its `src`. Never
    /// fails: an empty text gives empty HTML.
    fn render(&self, markdown: &str, images: &dyn Fn(&str) -> PreviewImage) -> RenderedHtml;
}

/// Reads the image files a document shows.
pub trait ImageStore {
    /// The bytes of the file, when it holds `max_bytes` at most.
    ///
    /// # Errors
    ///
    /// [`ImageError`] when the file is missing, unreadable or too large.
    fn read(&self, path: &Path, max_bytes: u64) -> Result<Vec<u8>, ImageError>;
}

/// Why an image file could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageError {
    NotFound,
    CannotRead,
    TooLarge,
}

/// Hands a URL to the system: the default browser for `http(s)`, the mail
/// client for `mailto`.
pub trait ExternalOpener {
    /// Opens `url` outside the app. The caller has checked its scheme.
    ///
    /// # Errors
    ///
    /// [`OpenerError`] when the system cannot open it.
    fn open_url(&self, url: &str) -> Result<(), OpenerError>;
}

/// The system could not open a URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenerError(pub String);

impl fmt::Display for OpenerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot open the link: {}", self.0)
    }
}

impl std::error::Error for OpenerError {}

/// Keeps the reader's settings across restarts.
pub trait SettingsStore {
    /// The saved settings, or the defaults when nothing usable is saved
    /// (no file yet, a missing field, a corrupt file).
    fn load(&self) -> Settings;

    /// Replaces the saved settings.
    ///
    /// # Errors
    ///
    /// [`SettingsError`] when the settings cannot be written.
    fn save(&self, settings: &Settings) -> Result<(), SettingsError>;
}

/// The settings could not be saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError(pub String);

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cannot save the settings: {}", self.0)
    }
}

impl std::error::Error for SettingsError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendered_html_gives_back_its_text() {
        let html = RenderedHtml::new("<p>a</p>");
        assert_eq!(html.as_str(), "<p>a</p>");
        assert_eq!(html.into_string(), "<p>a</p>");
        assert_eq!(RenderedHtml::default().as_str(), "");
    }

    #[test]
    fn an_opener_error_explains_itself() {
        assert_eq!(
            OpenerError("no browser".into()).to_string(),
            "cannot open the link: no browser"
        );
    }

    #[test]
    fn a_settings_error_explains_itself() {
        assert_eq!(
            SettingsError("disk full".into()).to_string(),
            "cannot save the settings: disk full"
        );
    }
}
