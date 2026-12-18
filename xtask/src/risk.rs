//! Deterministic risk of a pull request.
//!
//! The rules live in `.github/risk-rules.toml`. A pull request is high risk
//! as soon as one signal fires; the reviewer agent may raise a low risk to
//! high, never the reverse. See "Classification du risque" in `docs/harness.md`.

use crate::features;
use anyhow::{Context, Result};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// Scenario tags that take a scenario out of the automated gate.
pub const WEAKENING_TAGS: &[&str] = &["@skip", "@ignore", "@wip", "@manual"];

#[derive(Debug, Clone, Deserialize)]
pub struct SensitivePaths {
    pub paths: Vec<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    /// Lines added + removed above which a pull request is too big to review well.
    pub max_diff_lines: usize,
    /// Paths left out of the diff size: tests, lockfiles, generated files.
    #[serde(default)]
    pub size_exclude: Vec<String>,
    /// Slowdown of a measured timing, in percent, that counts as a regression.
    pub perf_regression_pct: f64,
    #[serde(default)]
    pub sensitive: Vec<SensitivePaths>,
}

impl Rules {
    /// Reads the rules file.
    ///
    /// # Errors
    /// When the file cannot be read or parsed.
    pub fn load(path: &Path) -> Result<Rules> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))
    }
}

fn glob_set(patterns: &[String]) -> Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        builder.add(Glob::new(pattern).with_context(|| format!("invalid glob `{pattern}`"))?);
    }
    Ok(builder.build()?)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
}

/// One file of the pull request, as `git diff` sees it.
#[derive(Debug, Clone)]
pub struct FileChange {
    pub path: String,
    pub status: FileStatus,
    /// Lines added + removed (0 for binary files).
    pub lines: usize,
    /// Text before the change, for `.feature` files and lockfiles.
    pub before: Option<String>,
    /// Text after the change, for `.feature` files and lockfiles.
    pub after: Option<String>,
}

impl FileChange {
    #[must_use]
    pub fn new(path: &str, status: FileStatus, lines: usize) -> FileChange {
        FileChange {
            path: path.to_owned(),
            status,
            lines,
            before: None,
            after: None,
        }
    }
}

/// What the check looks at.
#[derive(Debug, Clone, Default)]
pub struct ChangeSet {
    /// The work item of the pull request.
    pub issue: Option<u64>,
    pub files: Vec<FileChange>,
    /// Timings of this branch and of `develop`, by measure name.
    pub perf: Option<(BTreeMap<String, f64>, BTreeMap<String, f64>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    Low,
    High,
}

#[derive(Debug, Clone, Serialize)]
pub struct Assessment {
    pub risk: Risk,
    pub reasons: Vec<String>,
}

impl Assessment {
    /// Markdown for the pull request comment.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let mut out = match self.risk {
            Risk::Low => "## Deterministic risk: low\n\nNo sensitive change found.\n".to_owned(),
            Risk::High => "## Deterministic risk: high\n\n".to_owned(),
        };
        for reason in &self.reasons {
            let _ = writeln!(out, "- {reason}");
        }
        out
    }
}

/// Package names of a `Cargo.lock`.
#[must_use]
pub fn cargo_packages(lock: &str) -> BTreeSet<String> {
    let Ok(table) = toml::from_str::<toml::Table>(lock) else {
        return BTreeSet::new();
    };
    table
        .get("package")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|package| package.get("name")?.as_str().map(str::to_owned))
        .collect()
}

/// Package names of a `pnpm-lock.yaml` (keys of its `packages:` section).
#[must_use]
pub fn pnpm_packages(lock: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut in_packages = false;
    for line in lock.lines() {
        if !line.starts_with(' ') && !line.is_empty() {
            in_packages = line.trim_end() == "packages:";
            continue;
        }
        let Some(key) = line.strip_prefix("  ") else {
            continue;
        };
        if !in_packages || key.starts_with(' ') || !key.trim_end().ends_with(':') {
            continue;
        }
        let key = key.trim_end().trim_end_matches(':').trim_matches(['\'', '"']);
        // `name@version` or `@scope/name@version`.
        let split = key[1..].find('@').map_or(key.len(), |i| i + 1);
        names.insert(key[..split].to_owned());
    }
    names
}

fn added<'a>(before: &'a BTreeSet<String>, after: &'a BTreeSet<String>) -> Vec<&'a str> {
    after.difference(before).map(String::as_str).collect()
}

/// Scenario names and the weakening tags found on each, in a feature file.
fn scenarios_with_tags(text: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut found = BTreeMap::new();
    let mut tags: BTreeSet<String> = BTreeSet::new();
    let mut feature_tags: BTreeSet<String> = BTreeSet::new();
    let mut in_feature = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('@') {
            tags.extend(
                line.split_whitespace()
                    .filter(|tag| WEAKENING_TAGS.contains(tag))
                    .map(str::to_owned),
            );
        } else if line.starts_with("Feature:") {
            feature_tags = std::mem::take(&mut tags);
            in_feature = true;
        } else if let Some(name) = ["Scenario:", "Scenario Outline:", "Example:", "Scenario Template:"]
            .iter()
            .find_map(|keyword| line.strip_prefix(keyword))
        {
            if in_feature {
                let mut all = std::mem::take(&mut tags);
                all.extend(feature_tags.iter().cloned());
                found.insert(name.trim().to_owned(), all);
            }
        } else if !line.is_empty() && !line.starts_with('#') {
            tags.clear();
        }
    }
    found
}

fn feature_signals(change: &FileChange, issue: Option<u64>, reasons: &mut Vec<String>) {
    let owner = features::issue_number(Path::new(&change.path));
    if owner.is_some() && owner != issue {
        let owner = owner.unwrap_or_default();
        reasons.push(format!(
            "changes the acceptance criteria of #{owner} ({})",
            change.path
        ));
        return;
    }
    let before = change
        .before
        .as_deref()
        .map(scenarios_with_tags)
        .unwrap_or_default();
    let after = change
        .after
        .as_deref()
        .map(scenarios_with_tags)
        .unwrap_or_default();
    for (name, old_tags) in &before {
        match after.get(name) {
            None => reasons.push(format!("removes the scenario \"{name}\" ({})", change.path)),
            Some(new_tags) => {
                for tag in new_tags.difference(old_tags) {
                    reasons.push(format!("tags the scenario \"{name}\" {tag} ({})", change.path));
                }
            }
        }
    }
    for (name, new_tags) in after.iter().filter(|(name, _)| !before.contains_key(*name)) {
        for tag in new_tags.iter().filter(|tag| tag.as_str() != "@manual") {
            reasons.push(format!("adds the scenario \"{name}\" as {tag} ({})", change.path));
        }
    }
}

fn is_test_file(path: &str) -> bool {
    path.starts_with("tests/")
        || path.contains("/tests/")
        || path.ends_with(".test.ts")
        || path.ends_with(".spec.ts")
        || path.ends_with("_test.rs")
}

/// Runs every rule over a change set.
///
/// # Errors
/// When a glob of the rules is invalid.
pub fn assess(changes: &ChangeSet, rules: &Rules) -> Result<Assessment> {
    let mut reasons = Vec::new();
    for group in &rules.sensitive {
        let set = glob_set(&group.paths)?;
        let hits: Vec<&str> = changes
            .files
            .iter()
            .filter(|f| set.is_match(&f.path))
            .map(|f| f.path.as_str())
            .collect();
        if !hits.is_empty() {
            reasons.push(format!("{}: {}", group.reason, hits.join(", ")));
        }
    }
    for change in &changes.files {
        if change.path.starts_with("features/") && change.path.ends_with(".feature") {
            feature_signals(change, changes.issue, &mut reasons);
        }
        if change.status == FileStatus::Deleted && is_test_file(&change.path) {
            reasons.push(format!("deletes the test file {}", change.path));
        }
        let lock = match change.path.as_str() {
            "Cargo.lock" => Some(cargo_packages as fn(&str) -> BTreeSet<String>),
            "pnpm-lock.yaml" => Some(pnpm_packages as fn(&str) -> BTreeSet<String>),
            _ => None,
        };
        if let Some(parse) = lock {
            let before = parse(change.before.as_deref().unwrap_or_default());
            let after = parse(change.after.as_deref().unwrap_or_default());
            let new = added(&before, &after);
            if !new.is_empty() {
                reasons.push(format!(
                    "adds dependencies in {}: {}",
                    change.path,
                    new.join(", ")
                ));
            }
        }
    }
    let excluded = glob_set(&rules.size_exclude)?;
    let size: usize = changes
        .files
        .iter()
        .filter(|f| !excluded.is_match(&f.path))
        .map(|f| f.lines)
        .sum();
    if size > rules.max_diff_lines {
        reasons.push(format!(
            "large diff: {size} lines changed outside tests and generated files (limit {})",
            rules.max_diff_lines
        ));
    }
    if let Some((head, base)) = &changes.perf {
        for (measure, value) in head {
            if let Some(reference) = base.get(measure).filter(|r| **r > 0.0) {
                let slowdown = (value - reference) / reference * 100.0;
                if slowdown > rules.perf_regression_pct {
                    reasons.push(format!(
                        "performance: {measure} is {slowdown:.0} % slower than on develop ({reference} → {value})"
                    ));
                }
            }
        }
    }
    let risk = if reasons.is_empty() { Risk::Low } else { Risk::High };
    Ok(Assessment { risk, reasons })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/risk-rules.toml");
        Rules::load(&path).unwrap()
    }

    fn changes(issue: u64, files: Vec<FileChange>) -> ChangeSet {
        ChangeSet {
            issue: Some(issue),
            files,
            perf: None,
        }
    }

    #[test]
    fn code_of_the_story_is_low_risk() {
        let set = changes(
            9,
            vec![
                FileChange::new("crates/application/src/open_document.rs", FileStatus::Added, 120),
                FileChange::new(
                    "features/files/9-open-a-markdown-file-from-disk.feature",
                    FileStatus::Added,
                    20,
                ),
            ],
        );
        let assessment = assess(&set, &rules()).unwrap();
        assert_eq!(assessment.risk, Risk::Low, "{:?}", assessment.reasons);
    }

    #[test]
    fn sensitive_paths_and_other_stories_are_high_risk() {
        let set = changes(
            9,
            vec![
                FileChange::new("app/capabilities/default.json", FileStatus::Modified, 3),
                FileChange::new("features/files/12-save-a-file.feature", FileStatus::Modified, 2),
            ],
        );
        let assessment = assess(&set, &rules()).unwrap();
        assert_eq!(assessment.risk, Risk::High);
        assert!(
            assessment.reasons[0].starts_with("Tauri permissions"),
            "{:?}",
            assessment.reasons
        );
        assert!(assessment.reasons[1].contains("acceptance criteria of #12"));
    }

    #[test]
    fn weakened_scenarios_are_high_risk() {
        let mut change = FileChange::new("features/files/9-open.feature", FileStatus::Modified, 4);
        change.before = Some(
            "@issue-9 @core\nFeature: Open\n\n  Scenario: A\n    Given x\n\n  Scenario: B\n    Given y\n"
                .into(),
        );
        change.after = Some("@issue-9 @core\nFeature: Open\n\n  @skip\n  Scenario: A\n    Given x\n".into());
        let assessment = assess(&changes(9, vec![change]), &rules()).unwrap();
        assert_eq!(
            assessment.reasons,
            [
                "tags the scenario \"A\" @skip (features/files/9-open.feature)",
                "removes the scenario \"B\" (features/files/9-open.feature)"
            ]
        );
    }

    #[test]
    fn new_dependencies_are_high_risk() {
        let mut cargo = FileChange::new("Cargo.lock", FileStatus::Modified, 10);
        cargo.before = Some("version = 4\n[[package]]\nname = \"serde\"\nversion = \"1.0.0\"\n".into());
        cargo.after = Some(
            "version = 4\n[[package]]\nname = \"serde\"\nversion = \"1.0.1\"\n[[package]]\nname = \"regex\"\nversion = \"1.0.0\"\n"
                .into(),
        );
        let mut pnpm = FileChange::new("pnpm-lock.yaml", FileStatus::Modified, 10);
        pnpm.before =
            Some("lockfileVersion: '9.0'\npackages:\n\n  svelte@5.0.0:\n    resolution: {}\n".into());
        pnpm.after = Some(
            "lockfileVersion: '9.0'\npackages:\n\n  svelte@5.1.0:\n    resolution: {}\n\n  '@codemirror/view@6.0.0':\n    resolution: {}\n"
                .into(),
        );
        let assessment = assess(&changes(9, vec![cargo, pnpm]), &rules()).unwrap();
        assert_eq!(
            assessment.reasons,
            [
                "adds dependencies in Cargo.lock: regex",
                "adds dependencies in pnpm-lock.yaml: @codemirror/view"
            ]
        );
    }

    #[test]
    fn size_and_performance_limits() {
        let mut set = changes(
            9,
            vec![
                FileChange::new("crates/application/src/a.rs", FileStatus::Modified, 900),
                FileChange::new(
                    "tests/acceptance-core/tests/acceptance/steps/files.rs",
                    FileStatus::Added,
                    2000,
                ),
            ],
        );
        set.perf = Some((
            BTreeMap::from([("render_5000_lines_ms".into(), 12.0)]),
            BTreeMap::from([("render_5000_lines_ms".into(), 10.0)]),
        ));
        let assessment = assess(&set, &rules()).unwrap();
        assert_eq!(assessment.reasons.len(), 2, "{:?}", assessment.reasons);
        assert!(assessment.reasons[0].starts_with("large diff: 900 lines"));
        assert!(assessment.reasons[1].contains("render_5000_lines_ms is 20 % slower"));
    }

    #[test]
    fn deleting_a_test_is_high_risk() {
        let set = changes(
            9,
            vec![FileChange::new(
                "ui/src/core/mode.test.ts",
                FileStatus::Deleted,
                30,
            )],
        );
        assert_eq!(
            assess(&set, &rules()).unwrap().reasons,
            ["deletes the test file ui/src/core/mode.test.ts"]
        );
    }
}
