//! MdFlip domain layer.
//!
//! Entities, value objects and pure business rules. This crate depends on
//! nothing but `std`, and every other layer depends on it. See
//! `docs/architecture.md`.

mod document;

pub use document::{APP_NAME, Document, DocumentError, FileFilter, MARKDOWN_FILTER, file_name, window_title};
