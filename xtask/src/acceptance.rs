//! The acceptance gate: every scenario of `features/` must have run and passed
//! in the test runner of its layer.
//!
//! Each runner writes a Cucumber JSON report named after its layer
//! (`core.json`, `ui.json`, `e2e.json`; any `<layer>*.json` works). The gate
//! matches report entries to scenarios by feature name and scenario name
//! (`<placeholders>` of outlines match any value).

use crate::features::{self, ExpectedScenario, Layer};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct ReportFeature {
    pub name: String,
    #[serde(default)]
    pub elements: Vec<ReportElement>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReportElement {
    pub name: String,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub before: Vec<ReportStep>,
    #[serde(default)]
    pub steps: Vec<ReportStep>,
    #[serde(default)]
    pub after: Vec<ReportStep>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReportStep {
    pub result: StepResult,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StepResult {
    pub status: String,
}

impl ReportElement {
    fn is_scenario(&self) -> bool {
        self.kind.as_deref().is_none_or(|kind| kind == "scenario")
    }

    /// Passed when it ran at least one step and every step and hook passed.
    #[must_use]
    pub fn passed(&self) -> bool {
        !self.steps.is_empty()
            && self
                .before
                .iter()
                .chain(&self.steps)
                .chain(&self.after)
                .all(|step| step.result.status == "passed")
    }
}

/// All the runs found for one layer.
#[derive(Debug, Default, Clone)]
pub struct LayerReport {
    pub features: Vec<ReportFeature>,
}

/// Does a report name match a scenario name, `<placeholders>` matching anything?
#[must_use]
pub fn name_matches(template: &str, actual: &str) -> bool {
    if !template.contains('<') {
        return template == actual;
    }
    let mut parts = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find('<') {
        match rest[start..].find('>') {
            Some(end) => {
                parts.push(&rest[..start]);
                rest = &rest[start + end + 1..];
            }
            None => break,
        }
    }
    parts.push(rest);
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !actual.starts_with(first)
        || !actual[first.len()..].ends_with(last)
        || actual.len() < first.len() + last.len()
    {
        return false;
    }
    let mut middle = &actual[first.len()..actual.len() - last.len()];
    for part in &parts[1..parts.len() - 1] {
        match middle.find(part) {
            Some(index) => middle = &middle[index + part.len()..],
            None => return false,
        }
    }
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Covered,
    /// `@manual`: checked by hand at release time.
    Manual,
    Uncovered,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub file: PathBuf,
    pub issue: Option<u64>,
    pub scenario: ExpectedScenario,
    pub passed: usize,
    pub failed: usize,
    pub status: Status,
}

#[derive(Debug, Default, Clone)]
pub struct Gate {
    pub rows: Vec<Row>,
    pub problems: Vec<String>,
}

impl Gate {
    #[must_use]
    pub fn passes(&self) -> bool {
        self.problems.is_empty() && self.rows.iter().all(|row| row.status != Status::Uncovered)
    }

    #[must_use]
    pub fn count(&self, status: Status) -> usize {
        self.rows.iter().filter(|row| row.status == status).count()
    }

    /// Markdown summary, one line per feature file, then what is missing.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let total = self.rows.len();
        let automated = total - self.count(Status::Manual);
        let covered = self.count(Status::Covered);
        let mut out = String::new();
        let verdict = if self.passes() { "✅ passed" } else { "❌ failed" };
        let _ = writeln!(out, "## Acceptance gate: {verdict}\n");
        let _ = writeln!(
            out,
            "{covered} of {automated} automated scenarios passed, {} manual scenario(s) to check at release.\n",
            self.count(Status::Manual)
        );
        if !self.rows.is_empty() {
            let _ = writeln!(out, "| Issue | Feature | Covered | Manual | Uncovered |");
            let _ = writeln!(out, "| --- | --- | --- | --- | --- |");
            let mut files: Vec<&PathBuf> = self.rows.iter().map(|row| &row.file).collect();
            files.dedup();
            for file in files {
                let rows: Vec<&Row> = self.rows.iter().filter(|row| &row.file == file).collect();
                let count = |status| rows.iter().filter(|row| row.status == status).count();
                let issue = rows[0].issue.map_or_else(|| "?".to_owned(), |n| format!("#{n}"));
                let _ = writeln!(
                    out,
                    "| {issue} | {} | {} | {} | {} |",
                    rows[0].scenario.feature,
                    count(Status::Covered),
                    count(Status::Manual),
                    count(Status::Uncovered)
                );
            }
        }
        let uncovered: Vec<&Row> = self
            .rows
            .iter()
            .filter(|row| row.status == Status::Uncovered)
            .collect();
        if !uncovered.is_empty() {
            let _ = writeln!(out, "\n### Uncovered scenarios\n");
            for row in uncovered {
                let layer = row
                    .scenario
                    .layer
                    .map_or_else(|| "no layer".to_owned(), |l| l.to_string());
                let ac = row
                    .scenario
                    .ac
                    .as_deref()
                    .map_or_else(String::new, |ac| format!("@{ac} "));
                let _ = writeln!(
                    out,
                    "- {}: {ac}\"{}\" ({layer}): {} of {} run(s) passed, {} failed or not run",
                    row.file.display(),
                    row.scenario.name,
                    row.passed,
                    row.scenario.runs,
                    row.failed
                );
            }
        }
        if !self.problems.is_empty() {
            let _ = writeln!(out, "\n### Problems\n");
            for problem in &self.problems {
                let _ = writeln!(out, "- {problem}");
            }
        }
        out
    }
}

/// Reads every `<layer>*.json` report of a directory.
///
/// # Errors
/// When a report cannot be read or parsed.
pub fn read_reports(dir: &Path) -> Result<Vec<(Layer, LayerReport)>> {
    let mut reports: Vec<(Layer, LayerReport)> =
        Layer::ALL.iter().map(|l| (*l, LayerReport::default())).collect();
    if !dir.is_dir() {
        return Ok(reports);
    }
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("cannot read {}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    paths.sort();
    for path in paths {
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
        let Some(layer) = Layer::ALL.into_iter().find(|l| name.starts_with(l.tag())) else {
            continue;
        };
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
        let features: Vec<ReportFeature> = if text.trim().is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(&text)
                .with_context(|| format!("{} is not a Cucumber JSON report", path.display()))?
        };
        if let Some((_, report)) = reports.iter_mut().find(|(l, _)| *l == layer) {
            report.features.extend(features);
        }
    }
    Ok(reports)
}

/// Runs the gate over feature files and the runners' reports.
///
/// # Errors
/// When a feature file or report cannot be read.
pub fn evaluate(features_dir: &Path, reports: &[(Layer, LayerReport)]) -> Result<Gate> {
    let mut gate = Gate::default();
    for file in features::find_feature_files(features_dir)? {
        let text =
            std::fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;
        let feature = match features::parse(&text, &file) {
            Ok(feature) => feature,
            Err(error) => {
                gate.problems.push(error.to_string());
                continue;
            }
        };
        let (scenarios, problems) = features::expected_scenarios(&feature);
        gate.problems
            .extend(problems.into_iter().map(|p| format!("{}: {p}", file.display())));
        for scenario in scenarios {
            let (passed, failed) = match scenario.layer {
                None | Some(Layer::Manual) => (0, 0),
                Some(layer) => runs_of(reports, layer, &scenario),
            };
            let status = match scenario.layer {
                Some(Layer::Manual) => Status::Manual,
                Some(_) if failed == 0 && passed >= scenario.runs => Status::Covered,
                _ => Status::Uncovered,
            };
            gate.rows.push(Row {
                issue: features::issue_number(&file),
                file: file.clone(),
                scenario,
                passed,
                failed,
                status,
            });
        }
    }
    Ok(gate)
}

fn runs_of(reports: &[(Layer, LayerReport)], layer: Layer, scenario: &ExpectedScenario) -> (usize, usize) {
    let elements = reports
        .iter()
        .filter(|(l, _)| *l == layer)
        .flat_map(|(_, report)| &report.features)
        .filter(|feature| feature.name == scenario.feature)
        .flat_map(|feature| &feature.elements)
        .filter(|element| element.is_scenario() && name_matches(&scenario.name, &element.name));
    let (mut passed, mut failed) = (0, 0);
    for element in elements {
        if element.passed() {
            passed += 1;
        } else {
            failed += 1;
        }
    }
    (passed, failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_names_match_with_any_value() {
        assert!(name_matches("Open a file", "Open a file"));
        assert!(!name_matches("Open a file", "Open a document"));
        assert!(name_matches("Render <element> in <mode>", "Render table in dark"));
        assert!(name_matches(
            "Render <element> in <mode>",
            "Render <element> in <mode>"
        ));
        assert!(!name_matches(
            "Render <element> in <mode>",
            "Render table on dark"
        ));
    }

    #[test]
    fn a_step_not_passed_fails_the_element() {
        let json = r#"[{"name":"F","elements":[
            {"name":"A","type":"scenario","steps":[{"result":{"status":"passed"}}]},
            {"name":"B","type":"scenario","steps":[{"result":{"status":"passed"}},{"result":{"status":"undefined"}}]},
            {"name":"C","type":"scenario","steps":[]}]}]"#;
        let features: Vec<ReportFeature> = serde_json::from_str(json).unwrap();
        let passed: Vec<bool> = features[0].elements.iter().map(ReportElement::passed).collect();
        assert_eq!(passed, [true, false, false]);
    }
}
