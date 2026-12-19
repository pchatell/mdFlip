//! MdFlip infrastructure layer.
//!
//! Adapters for the application ports: file system, Markdown renderer,
//! settings store, file watcher. See `docs/architecture.md`.

mod comrak_renderer;
mod json_settings_store;
mod std_file_store;

pub use comrak_renderer::ComrakRenderer;
pub use json_settings_store::JsonSettingsStore;
pub use std_file_store::StdFileStore;
