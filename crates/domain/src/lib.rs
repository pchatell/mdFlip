//! MdFlip domain layer.
//!
//! Entities, value objects and pure business rules. This crate depends on
//! nothing but `std`, and every other layer depends on it. See
//! `docs/architecture.md`.

mod document;
mod link;
mod recent_files;
mod settings;
mod theme;

pub use document::{APP_NAME, Document, DocumentError, FileFilter, MARKDOWN_FILTER, file_name, window_title};
pub use link::{EXTERNAL_SCHEMES, LinkTarget, resolve_link};
pub use recent_files::RecentFiles;
pub use settings::Settings;
pub use theme::{ThemeChoice, UnknownTheme};
