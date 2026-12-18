//! Reads issues through the GitHub CLI (`gh`), which handles authentication
//! locally and in GitHub Actions (`GH_TOKEN`).

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::process::Command;

/// Default repository, overridden by `GITHUB_REPOSITORY` in GitHub Actions.
pub const DEFAULT_REPOSITORY: &str = "pchatell/mdFlip";

#[derive(Debug, Clone, Deserialize)]
pub struct Label {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub labels: Vec<Label>,
}

impl Issue {
    /// Value of the first label `<family>:<value>`, if any.
    #[must_use]
    pub fn label_value(&self, family: &str) -> Option<&str> {
        let prefix = format!("{family}:");
        self.labels
            .iter()
            .find_map(|label| label.name.strip_prefix(&prefix))
    }
}

/// Repository to read from: `GITHUB_REPOSITORY` or [`DEFAULT_REPOSITORY`].
#[must_use]
pub fn repository() -> String {
    std::env::var("GITHUB_REPOSITORY").unwrap_or_else(|_| DEFAULT_REPOSITORY.to_owned())
}

/// Fetches one issue.
///
/// # Errors
/// When `gh` is missing, not authenticated, or the issue does not exist.
pub fn fetch_issue(number: u64) -> Result<Issue> {
    let path = format!("repos/{}/issues/{number}", repository());
    let output = Command::new("gh")
        .args(["api", &path])
        .output()
        .context("failed to run `gh`: install the GitHub CLI and run `gh auth login`")?;
    if !output.status.success() {
        bail!(
            "`gh api {path}` failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    serde_json::from_slice(&output.stdout).with_context(|| format!("unexpected answer for issue #{number}"))
}

fn gh_api(path: &str) -> Result<Vec<u8>> {
    let output = Command::new("gh")
        .args(["api", path])
        .output()
        .context("failed to run `gh`: install the GitHub CLI and run `gh auth login`")?;
    if !output.status.success() {
        bail!(
            "`gh api {path}` failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(output.stdout)
}

/// Every open issue of the repository, pull requests left out.
///
/// # Errors
/// When `gh` fails or answers something unexpected.
pub fn fetch_open_issues() -> Result<Vec<Issue>> {
    let mut issues = Vec::new();
    for page in 1.. {
        let path = format!(
            "repos/{}/issues?state=open&per_page=100&page={page}",
            repository()
        );
        let items: Vec<serde_json::Value> =
            serde_json::from_slice(&gh_api(&path)?).context("unexpected answer for the issue list")?;
        let count = items.len();
        for item in items
            .into_iter()
            .filter(|item| item.get("pull_request").is_none())
        {
            issues.push(serde_json::from_value(item).context("unexpected issue in the list")?);
        }
        if count < 100 {
            break;
        }
    }
    Ok(issues)
}

#[derive(Deserialize)]
struct State {
    state: String,
}

/// Is an issue closed? A missing issue counts as open.
///
/// # Errors
/// When `gh` fails.
pub fn is_closed(number: u64) -> Result<bool> {
    let path = format!("repos/{}/issues/{number}", repository());
    let state: State = serde_json::from_slice(&gh_api(&path)?)
        .with_context(|| format!("unexpected answer for issue #{number}"))?;
    Ok(state.state == "closed")
}
