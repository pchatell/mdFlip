//! MdFlip application layer.
//!
//! Use cases (open, save, render, toggle mode…) and the ports they need,
//! as traits implemented by `mdflip-infrastructure`. Depends only on
//! `mdflip-domain`. See `docs/architecture.md`.

mod open_document;
mod ports;
mod recent_files;
mod session;

pub use open_document::{ChosenDocument, OpenDocument, OpenFailure};
pub use ports::{FilePicker, FileStore, SettingsError, SettingsStore};
pub use recent_files::{ListRecentFiles, OpenRecentFile, RecentOpenFailure, RecordRecentFile};
pub use session::Session;
