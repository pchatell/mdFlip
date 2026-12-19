//! MdFlip infrastructure layer.
//!
//! Adapters for the application ports: file system, Markdown renderer,
//! settings store, file watcher. See `docs/architecture.md`.

mod std_file_store;

pub use std_file_store::StdFileStore;
