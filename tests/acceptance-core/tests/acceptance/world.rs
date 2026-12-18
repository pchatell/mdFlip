//! State shared by the steps of one scenario.

use cucumber::World;
use std::path::PathBuf;
use tempfile::TempDir;
use xtask::acceptance::Gate;
use xtask::github::Issue;

#[derive(Debug, World)]
#[world(init = Self::new)]
pub struct AcceptanceWorld {
    /// Scratch directory, removed after the scenario.
    pub dir: TempDir,
    pub harness: HarnessState,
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

impl AcceptanceWorld {
    fn new() -> Self {
        Self {
            dir: TempDir::new().expect("cannot create a temporary directory"),
            harness: HarnessState::default(),
        }
    }
}
