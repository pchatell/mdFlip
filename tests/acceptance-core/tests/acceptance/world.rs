//! State shared by the steps of one scenario.

use acceptance_core::{RecordingOpener, ScriptedPicker};
use cucumber::World;
use mdflip_application::Session;
use mdflip_domain::DocumentId;
use std::path::PathBuf;
use tempfile::TempDir;
use xtask::acceptance::Gate;
use xtask::docs::DocMap;
use xtask::github::Issue;
use xtask::risk::Assessment;
use xtask::trace::PullRequest;

#[derive(Debug, World)]
#[world(init = Self::new)]
pub struct AcceptanceWorld {
    /// Scratch directory, removed after the scenario.
    pub dir: TempDir,
    pub harness: HarnessState,
    pub dev: DevHarnessState,
    pub files: FilesState,
    pub preview: PreviewState,
}

/// State of the repository-foundation scenarios (issue #37).
#[derive(Debug, Default)]
pub struct HarnessState {
    pub scenarios: Vec<String>,
    pub feature_file: Option<PathBuf>,
    pub issue: Option<Issue>,
    pub gate: Option<Gate>,
    pub problems: Vec<String>,
}

/// State of the automated development harness scenarios (issue #39).
#[derive(Debug, Default)]
pub struct DevHarnessState {
    pub tickets: Vec<Issue>,
    pub picked: Option<u64>,
    pub issue: Option<u64>,
    pub changed: Vec<String>,
    pub assessment: Option<Assessment>,
    pub pull_request: Option<PullRequest>,
    pub doc_map: Option<DocMap>,
    pub problems: Vec<String>,
}

/// State of the `files` epic scenarios (issues #9 and #16).
#[derive(Debug, Default)]
pub struct FilesState {
    /// The window's state, shared by the opens of one scenario.
    pub session: Session,
    /// The dialog of the last open.
    pub picker: Option<ScriptedPicker>,
    /// Result of the last open: `Ok(true)` opened, `Ok(false)` cancelled,
    /// `Err` the failure message.
    pub outcome: Option<Result<bool, String>>,
    /// The files opened through the dialog, in order.
    pub opened: Vec<String>,
    /// The file names last shown as recent files, newest first.
    pub recent: Option<Vec<String>>,
}

/// State of the `preview` epic scenarios (issues #18, #21 and #22), and of
/// following a link to a new tab (issue #91).
#[derive(Debug, Default)]
pub struct PreviewState {
    /// Result of the last open: the HTML shown, or the failure message.
    pub html: Option<Result<String, String>>,
    /// The system browser, for the links followed.
    pub browser: RecordingOpener,
    /// The target of the last link clicked.
    pub clicked: Option<String>,
    /// Result of the last link followed: `Err` the failure message.
    pub followed: Option<Result<(), String>>,
    /// The tab the last link was clicked in, and how many tabs were open.
    pub source: Option<(DocumentId, usize)>,
    /// The `src` of the image the document references (issue #21).
    pub image_src: Option<String>,
    /// The bytes of the image file written next to the document.
    pub image_bytes: Option<Vec<u8>>,
}

impl AcceptanceWorld {
    fn new() -> Self {
        Self {
            dir: TempDir::new().expect("cannot create a temporary directory"),
            harness: HarnessState::default(),
            dev: DevHarnessState::default(),
            files: FilesState::default(),
            preview: PreviewState::default(),
        }
    }
}
