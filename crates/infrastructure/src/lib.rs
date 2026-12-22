//! MdFlip infrastructure layer.
//!
//! Adapters for the application ports: file system, Markdown renderer,
//! settings store, file watcher. See `docs/architecture.md`.

mod comrak_renderer;
mod json_settings_store;
mod std_file_store;
mod std_image_store;

pub use comrak_renderer::{ComrakRenderer, IMAGE_PLACEHOLDER_CLASS};
pub use json_settings_store::JsonSettingsStore;
pub use std_file_store::StdFileStore;
pub use std_image_store::StdImageStore;
