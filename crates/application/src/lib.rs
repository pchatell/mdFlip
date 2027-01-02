//! MdFlip application layer.
//!
//! Use cases (open, save, render, toggle mode…) and the ports they need,
//! as traits implemented by `mdflip-infrastructure`. Depends only on
//! `mdflip-domain`. See `docs/architecture.md`.

mod close_document;
mod follow_link;
mod open_document;
mod open_from_launch;
mod ports;
mod recent_files;
mod render_preview;
mod save_document;
mod session;
mod show_document;
mod theme;

pub use close_document::CloseDocument;
pub use follow_link::{FollowLink, FollowedLink};
pub use open_document::{ChosenDocument, OpenDocument, OpenFailure, ShownDocument};
pub use open_from_launch::OpenFromLaunch;
pub use ports::{
    ExternalOpener, FilePicker, FileStore, ImageError, ImageStore, MarkdownRenderer, OpenerError,
    PreviewImage, RenderedHtml, SettingsError, SettingsStore,
};
pub use recent_files::{ListRecentFiles, OpenRecentFile, RecentOpenFailure, RecordRecentFile};
pub use render_preview::RenderPreview;
pub use save_document::{SaveDocument, SaveFailure};
pub use session::Session;
pub use show_document::ShowDocument;
pub use theme::{ChooseTheme, GetTheme};
