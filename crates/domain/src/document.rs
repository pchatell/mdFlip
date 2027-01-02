//! A Markdown document opened from disk, and the rules around it.

use std::fmt;
use std::path::{Path, PathBuf};

/// Name of the application, shown in the window title.
pub const APP_NAME: &str = "MdFlip";

/// A file type filter offered by an open dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileFilter {
    /// Label shown in the dialog.
    pub name: &'static str,
    /// Extensions without the leading dot.
    pub extensions: &'static [&'static str],
}

/// The files MdFlip opens: Markdown, with the `.md` or `.markdown` extension.
pub const MARKDOWN_FILTER: FileFilter = FileFilter {
    name: "Markdown",
    extensions: &["md", "markdown"],
};

/// A document read from disk: where it comes from and its raw text, the
/// text last read or saved. An edited text that differs from it is an
/// unsaved change (#10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    path: PathBuf,
    content: String,
}

impl Document {
    #[must_use]
    pub fn new(path: impl Into<PathBuf>, content: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            content: content.into(),
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// The name of the file, without its folder.
    #[must_use]
    pub fn file_name(&self) -> String {
        file_name(&self.path)
    }

    /// Whether `text`, the text being edited, differs from the text last
    /// read or saved: the document then has unsaved changes.
    #[must_use]
    pub fn has_changes(&self, text: &str) -> bool {
        self.content != text
    }

    /// Records that `text` was written to the file: it is now the saved
    /// text, and editing it back to it leaves no unsaved change.
    pub fn mark_saved(&mut self, text: impl Into<String>) {
        self.content = text.into();
    }
}

/// Why a document could not be opened or saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentError {
    /// No file at that path.
    NotFound,
    /// The file exists but cannot be read (permissions, a folder, an I/O error).
    CannotRead,
    /// The file is not UTF-8 text.
    NotUtf8,
    /// The file cannot be written (read-only, folder rights, a full disk).
    CannotWrite,
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotFound => "the file does not exist",
            Self::CannotRead => "the file cannot be read",
            Self::NotUtf8 => "the file is not UTF-8 text",
            Self::CannotWrite => "the file cannot be written",
        })
    }
}

impl std::error::Error for DocumentError {}

/// The last component of a path, or the whole path when it has none
/// (a root, or a path ending in `..`).
#[must_use]
pub fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Whether the file has a Markdown extension (`.md`, `.markdown`, any case).
pub(crate) fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            MARKDOWN_FILTER
                .extensions
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
}

/// The window title: `<file name> - MdFlip`, or `MdFlip` with no document.
#[must_use]
pub fn window_title(document: Option<&Document>) -> String {
    match document {
        Some(document) => format!("{} - {APP_NAME}", document.file_name()),
        None => APP_NAME.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_keeps_its_path_and_content() {
        let document = Document::new("/docs/notes.md", "# Notes\n");
        assert_eq!(document.path(), Path::new("/docs/notes.md"));
        assert_eq!(document.content(), "# Notes\n");
    }

    #[test]
    fn the_file_name_drops_the_folder() {
        assert_eq!(file_name(Path::new("/docs/notes.md")), "notes.md");
        assert_eq!(file_name(Path::new("notes.md")), "notes.md");
        assert_eq!(Document::new("a/b/c.markdown", "").file_name(), "c.markdown");
    }

    #[test]
    fn a_path_without_a_file_name_is_shown_whole() {
        assert_eq!(file_name(Path::new("/")), "/");
        assert_eq!(file_name(Path::new("docs/..")), "docs/..");
    }

    #[test]
    fn the_window_title_shows_the_file_name() {
        let document = Document::new("/docs/notes.md", "");
        assert_eq!(window_title(Some(&document)), "notes.md - MdFlip");
    }

    #[test]
    fn the_window_title_without_a_document_is_the_app_name() {
        assert_eq!(window_title(None), "MdFlip");
    }

    #[test]
    fn the_markdown_filter_lists_md_and_markdown() {
        assert_eq!(MARKDOWN_FILTER.name, "Markdown");
        assert_eq!(MARKDOWN_FILTER.extensions, ["md", "markdown"]);
    }

    #[test]
    fn errors_read_as_sentences() {
        assert_eq!(DocumentError::NotFound.to_string(), "the file does not exist");
        assert_eq!(DocumentError::CannotRead.to_string(), "the file cannot be read");
        assert_eq!(DocumentError::NotUtf8.to_string(), "the file is not UTF-8 text");
        assert_eq!(
            DocumentError::CannotWrite.to_string(),
            "the file cannot be written"
        );
    }

    #[test]
    fn an_edited_text_other_than_the_saved_one_is_an_unsaved_change() {
        let document = Document::new("notes.md", "# Notes\n");
        assert!(!document.has_changes("# Notes\n"));
        assert!(document.has_changes("# Notes\n\nMore.\n"));
        assert!(document.has_changes(""));
    }

    #[test]
    fn a_saved_text_becomes_the_text_of_the_document() {
        let mut document = Document::new("notes.md", "# Notes\n");
        document.mark_saved("# Notes\n\nMore.\n");
        assert_eq!(document.content(), "# Notes\n\nMore.\n");
        assert!(!document.has_changes("# Notes\n\nMore.\n"));
        assert!(document.has_changes("# Notes\n"));
        assert_eq!(document.path(), Path::new("notes.md"));
    }
}
