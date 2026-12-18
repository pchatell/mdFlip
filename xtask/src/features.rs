//! Feature files: extraction from GitHub issues, layer tags and drift check.
//!
//! The Gherkin block of a story issue is the source of truth. It is copied to
//! `features/<epic>/<issue>-<slug>.feature`, where the developer adds one
//! layer tag per scenario (or one for the whole feature). The check compares
//! both, ignoring tags and comments.

use crate::github::Issue;
use anyhow::{Context, Result, anyhow};
use gherkin::{Feature, GherkinEnv, Scenario};
use std::fmt;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Where a scenario is executed. See "Tests d'acceptation" in `docs/architecture.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    /// cucumber-rs against the application layer (`tests/acceptance-core`).
    Core,
    /// playwright-bdd against the UI with a mocked backend (`tests/acceptance-ui`).
    Ui,
    /// WebdriverIO and tauri-driver against the built app (`tests/e2e`).
    E2e,
    /// Checked by hand at release time. Only allowed in `features/packaging/`.
    Manual,
}

impl Layer {
    pub const ALL: [Layer; 4] = [Layer::Core, Layer::Ui, Layer::E2e, Layer::Manual];

    #[must_use]
    pub fn tag(self) -> &'static str {
        match self {
            Layer::Core => "core",
            Layer::Ui => "ui",
            Layer::E2e => "e2e",
            Layer::Manual => "manual",
        }
    }

    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Layer> {
        let tag = tag.strip_prefix('@').unwrap_or(tag);
        Layer::ALL.into_iter().find(|layer| layer.tag() == tag)
    }
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}", self.tag())
    }
}

/// Epic folder that may hold `@manual` scenarios.
pub const MANUAL_EPIC: &str = "packaging";

/// The content of the first ```` ```gherkin ```` block of an issue body.
#[must_use]
pub fn extract_gherkin(body: &str) -> Option<String> {
    let mut lines = body.lines().skip_while(|line| line.trim() != "```gherkin");
    lines.next()?;
    let block: Vec<&str> = lines.take_while(|line| line.trim() != "```").collect();
    Some(block.join("\n").trim_end().to_owned() + "\n")
}

/// Lines that carry meaning: trimmed, without blank lines, tags or comments.
#[must_use]
pub fn normalize(gherkin: &str) -> Vec<String> {
    gherkin
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('@') && !line.starts_with('#'))
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

/// Lowercase ASCII slug of a title, words joined by `-`.
#[must_use]
pub fn slug(title: &str) -> String {
    title
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// `features/<epic>/<issue>-<slug>.feature` for an issue.
///
/// # Errors
/// When the issue has no `epic:` label.
pub fn feature_path(root: &Path, issue: &Issue) -> Result<PathBuf> {
    let epic = issue
        .label_value("epic")
        .ok_or_else(|| anyhow!("issue #{} has no epic: label", issue.number))?;
    Ok(root
        .join(epic)
        .join(format!("{}-{}.feature", issue.number, slug(&issue.title))))
}

/// The issue number a feature file belongs to, from its `<issue>-` prefix.
#[must_use]
pub fn issue_number(path: &Path) -> Option<u64> {
    let name = path.file_name()?.to_str()?;
    name.split('-').next()?.parse().ok()
}

/// Keywords that start a scenario.
pub const SCENARIO_KEYWORDS: &[&str] = &["Scenario:", "Scenario Outline:", "Scenario Template:", "Example:"];

/// The acceptance criterion tag of the `index`-th scenario (from 1) of an issue: `ac-9.2`.
#[must_use]
pub fn ac_tag(issue: u64, index: usize) -> String {
    format!("ac-{issue}.{index}")
}

/// Puts an `@ac-<issue>.<n>` line above each scenario, numbered in order.
#[must_use]
pub fn add_ac_tags(gherkin: &str, issue: u64) -> String {
    let mut out = String::new();
    let mut index = 0;
    for line in gherkin.lines() {
        let trimmed = line.trim_start();
        if SCENARIO_KEYWORDS
            .iter()
            .any(|keyword| trimmed.starts_with(keyword))
        {
            index += 1;
            let indent = &line[..line.len() - trimmed.len()];
            let _ = writeln!(out, "{indent}@{}", ac_tag(issue, index));
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// A new feature file for an issue: its tags line, then its Gherkin with `@ac` tags.
///
/// # Errors
/// When the issue body has no Gherkin block.
pub fn render_feature(issue: &Issue) -> Result<String> {
    let gherkin = issue
        .body
        .as_deref()
        .and_then(extract_gherkin)
        .ok_or_else(|| anyhow!("issue #{} has no ```gherkin block", issue.number))?;
    let mut tags = vec![format!("@issue-{}", issue.number)];
    if let Some(priority) = issue.label_value("priority") {
        tags.push(format!("@{priority}"));
    }
    Ok(format!(
        "{}\n{}",
        tags.join(" "),
        add_ac_tags(&gherkin, issue.number)
    ))
}

/// Every `.feature` file under `root`, sorted.
///
/// # Errors
/// When a directory cannot be read.
pub fn find_feature_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if root.is_dir() {
        visit(root, &mut files)?;
    }
    files.sort();
    Ok(files)
}

fn visit(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let path = entry?.path();
        if path.is_dir() {
            visit(&path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "feature") {
            files.push(path);
        }
    }
    Ok(())
}

/// One scenario as the acceptance gate expects it to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectedScenario {
    pub feature: String,
    pub name: String,
    pub layer: Option<Layer>,
    /// 1, or the number of `Examples` rows of a `Scenario Outline`.
    pub runs: usize,
    /// Its acceptance criterion tag, `ac-<issue>.<n>`, if it has one.
    pub ac: Option<String>,
}

/// Parses a feature file's text.
///
/// # Errors
/// When the Gherkin is invalid.
pub fn parse(text: &str, path: &Path) -> Result<Feature> {
    // The parser wants a trailing newline.
    let text = if text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    };
    Feature::parse(text, GherkinEnv::default())
        .map_err(|error| anyhow!("{}: invalid Gherkin: {error}", path.display()))
}

fn layers_of(tags: &[String]) -> Vec<Layer> {
    tags.iter().filter_map(|tag| Layer::from_tag(tag)).collect()
}

fn effective_layer(
    feature_tags: &[String],
    rule_tags: &[String],
    scenario: &Scenario,
) -> Result<Option<Layer>, String> {
    for tags in [&scenario.tags, rule_tags, feature_tags] {
        match layers_of(tags).as_slice() {
            [] => {}
            [layer] => return Ok(Some(*layer)),
            many => {
                let names: Vec<String> = many.iter().map(ToString::to_string).collect();
                return Err(format!("has several layer tags: {}", names.join(" ")));
            }
        }
    }
    Ok(None)
}

/// The layer a scenario runs in: its own layer tag, else its rule's, else its feature's.
/// `None` when no tag or several tags at the same level.
#[must_use]
pub fn scenario_layer(feature_tags: &[String], rule_tags: &[String], scenario: &Scenario) -> Option<Layer> {
    effective_layer(feature_tags, rule_tags, scenario).ok().flatten()
}

fn runs(scenario: &Scenario) -> usize {
    if scenario.examples.is_empty() {
        return 1;
    }
    scenario
        .examples
        .iter()
        .filter_map(|examples| examples.table.as_ref())
        .map(|table| table.rows.len().saturating_sub(1))
        .sum()
}

/// The scenarios of a feature, with their layer and number of runs.
/// Also returns the problems found with layer tags.
#[must_use]
pub fn expected_scenarios(feature: &Feature) -> (Vec<ExpectedScenario>, Vec<String>) {
    let mut scenarios = Vec::new();
    let mut problems = Vec::new();
    let empty = Vec::new();
    let all = feature.scenarios.iter().map(|scenario| (&empty, scenario)).chain(
        feature
            .rules
            .iter()
            .flat_map(|rule| rule.scenarios.iter().map(move |scenario| (&rule.tags, scenario))),
    );
    for (rule_tags, scenario) in all {
        let layer = match effective_layer(&feature.tags, rule_tags, scenario) {
            Ok(layer) => layer,
            Err(problem) => {
                problems.push(format!("scenario \"{}\" {problem}", scenario.name));
                None
            }
        };
        if layer.is_none() && problems.iter().all(|p| !p.contains(&scenario.name)) {
            problems.push(format!(
                "scenario \"{}\" has no layer tag (@core, @ui, @e2e or @manual)",
                scenario.name
            ));
        }
        scenarios.push(ExpectedScenario {
            feature: feature.name.clone(),
            name: scenario.name.clone(),
            layer,
            runs: runs(scenario),
            ac: scenario
                .tags
                .iter()
                .map(|tag| tag.trim_start_matches('@'))
                .find(|tag| tag.starts_with("ac-"))
                .map(str::to_owned),
        });
    }
    (scenarios, problems)
}

/// Every scenario must carry `@ac-<issue>.<n>`, numbered in the order of the file.
#[must_use]
pub fn ac_problems(feature: &Feature, issue: u64) -> Vec<String> {
    let mut all: Vec<&Scenario> = feature
        .scenarios
        .iter()
        .chain(feature.rules.iter().flat_map(|rule| &rule.scenarios))
        .collect();
    all.sort_by_key(|scenario| scenario.position.line);
    all.iter()
        .enumerate()
        .filter_map(|(i, scenario)| {
            let expected = ac_tag(issue, i + 1);
            let has = scenario
                .tags
                .iter()
                .any(|tag| tag.trim_start_matches('@') == expected);
            (!has).then(|| format!("scenario \"{}\" misses the tag @{expected}", scenario.name))
        })
        .collect()
}

/// Problems of one feature file compared with its issue. Empty when it is in step.
#[must_use]
pub fn check_feature(path: &Path, text: &str, issue: &Issue) -> Vec<String> {
    let mut problems = Vec::new();
    match issue.body.as_deref().and_then(extract_gherkin) {
        None => problems.push(format!("issue #{} has no ```gherkin block", issue.number)),
        Some(gherkin) => {
            let expected = normalize(&gherkin);
            let actual = normalize(text);
            if expected != actual {
                let line = expected
                    .iter()
                    .zip(&actual)
                    .position(|(a, b)| a != b)
                    .unwrap_or_else(|| expected.len().min(actual.len()));
                problems.push(format!(
                    "differs from the Gherkin of issue #{} (first difference: issue \"{}\", file \"{}\")",
                    issue.number,
                    expected.get(line).map_or("<end>", String::as_str),
                    actual.get(line).map_or("<end>", String::as_str),
                ));
            }
        }
    }
    let issue_tag = format!("@issue-{}", issue.number);
    if !text
        .lines()
        .any(|line| line.split_whitespace().any(|tag| tag == issue_tag))
    {
        problems.push(format!("misses the {issue_tag} tag"));
    }
    match parse(text, path) {
        Err(error) => problems.push(error.to_string()),
        Ok(feature) => {
            let (scenarios, layer_problems) = expected_scenarios(&feature);
            problems.extend(layer_problems);
            problems.extend(ac_problems(&feature, issue.number));
            let in_manual_epic = path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|epic| epic == MANUAL_EPIC);
            for scenario in scenarios.iter().filter(|s| s.layer == Some(Layer::Manual)) {
                if !in_manual_epic {
                    problems.push(format!(
                        "scenario \"{}\" is @manual outside features/{MANUAL_EPIC}/",
                        scenario.name
                    ));
                }
            }
        }
    }
    problems
        .into_iter()
        .map(|problem| format!("{}: {problem}", path.display()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::Label;

    fn issue(body: &str) -> Issue {
        Issue {
            number: 12,
            title: "Open a Markdown file from disk".into(),
            body: Some(body.into()),
            labels: vec![
                Label {
                    name: "epic:files".into(),
                },
                Label {
                    name: "priority:P0".into(),
                },
            ],
        }
    }

    const BODY: &str = "## Acceptance criteria\n```gherkin\nFeature: Open\n\n  Scenario: Open a file\n    When I open \"notes.md\"\n    Then I see it\n```\n## Notes\n";

    #[test]
    fn extracts_the_gherkin_block() {
        let gherkin = extract_gherkin(BODY).unwrap();
        assert!(gherkin.starts_with("Feature: Open"));
        assert!(gherkin.ends_with("Then I see it\n"));
        assert_eq!(extract_gherkin("no block"), None);
    }

    #[test]
    fn builds_path_and_content_from_the_issue() {
        let issue = issue(BODY);
        let path = feature_path(Path::new("features"), &issue).unwrap();
        assert_eq!(
            path,
            Path::new("features/files/12-open-a-markdown-file-from-disk.feature")
        );
        assert_eq!(issue_number(&path), Some(12));
        assert!(
            render_feature(&issue)
                .unwrap()
                .starts_with("@issue-12 @P0\nFeature: Open\n\n  @ac-12.1\n  Scenario: Open a file")
        );
    }

    #[test]
    fn a_tagged_copy_of_the_issue_is_in_step() {
        let issue = issue(BODY);
        let text = "@issue-12 @P0 @core\nFeature: Open\n\n  @ac-12.1\n  Scenario: Open a file\n    When I open \"notes.md\"\n    Then I see it\n";
        assert_eq!(
            check_feature(Path::new("features/files/12-x.feature"), text, &issue),
            Vec::<String>::new()
        );
    }

    #[test]
    fn reports_drift_and_missing_layer() {
        let issue = issue(BODY);
        let text = "@issue-12\nFeature: Open\n\n  Scenario: Open a document\n    When I open \"notes.md\"\n    Then I see it\n";
        let problems = check_feature(Path::new("features/files/12-x.feature"), text, &issue);
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems[0].contains("differs from the Gherkin of issue #12"));
        assert!(problems[1].contains("no layer tag"));
        assert!(problems[2].contains("misses the tag @ac-12.1"));
    }

    #[test]
    fn manual_is_only_allowed_in_packaging() {
        let issue = issue(BODY);
        let text = "@issue-12 @manual\nFeature: Open\n\n  @ac-12.1\n  Scenario: Open a file\n    When I open \"notes.md\"\n    Then I see it\n";
        assert_eq!(
            check_feature(Path::new("features/packaging/12-x.feature"), text, &issue).len(),
            0
        );
        assert_eq!(
            check_feature(Path::new("features/files/12-x.feature"), text, &issue).len(),
            1
        );
    }

    #[test]
    fn counts_outline_runs_and_scenario_layers() {
        let text = "@ui\nFeature: F\n\n  @core\n  Scenario: A\n    Given x\n\n  Scenario Outline: B <n>\n    Given <n>\n\n    Examples:\n      | n |\n      | 1 |\n      | 2 |\n";
        let feature = parse(text, Path::new("f.feature")).unwrap();
        let (scenarios, problems) = expected_scenarios(&feature);
        assert!(problems.is_empty());
        assert_eq!((scenarios[0].layer, scenarios[0].runs), (Some(Layer::Core), 1));
        assert_eq!((scenarios[1].layer, scenarios[1].runs), (Some(Layer::Ui), 2));
    }
}
