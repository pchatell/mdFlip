//! MdFlip domain layer.
//!
//! Entities, value objects and pure business rules. This crate depends on
//! nothing but `std`, and every other layer depends on it. See
//! `docs/architecture.md`.

mod document;
mod image;
mod launch;
mod link;
mod open_documents;
mod recent_files;
mod settings;
mod theme;

pub use document::{APP_NAME, Document, DocumentError, FileFilter, MARKDOWN_FILTER, file_name, window_title};
pub use image::{ImageSource, MAX_IMAGE_BYTES, data_url, image_mime, resolve_image};
pub use launch::launch_file;
pub use link::{EXTERNAL_SCHEMES, LinkTarget, resolve_link};
pub use open_documents::{DocumentId, OpenDocuments, Opened};
pub use recent_files::RecentFiles;
pub use settings::Settings;
pub use theme::{ThemeChoice, UnknownTheme};
