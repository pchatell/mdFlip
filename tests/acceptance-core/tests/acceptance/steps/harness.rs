//! Steps of "Set up the repository foundation and CI" (issue #37): the
//! acceptance gate and the features check, run on fixture files.

// cucumber hands captured parameters over by value.
#![allow(clippy::needless_pass_by_value)]

use crate::world::AcceptanceWorld;
use cucumber::{given, then, when};
use std::fmt::Write as _;
use std::fs;
use xtask::acceptance::{self, Status};
use xtask::features;
use xtask::github::{Issue, Label};

const FEATURE: &str = "Fixture";

fn fixture_feature(scenarios: &[String]) -> String {
    let mut text = format!("@issue-12 @core\nFeature: {FEATURE}\n");
    for name in scenarios {
        let _ = write!(text, "\n  Scenario: {name}\n    Given a step\n");
    }
    text
}

fn write_report(world: &AcceptanceWorld, passed: &[String]) {
    let elements: Vec<String> = passed
        .iter()
        .map(|name| {
            format!(r#"{{"name":"{name}","type":"scenario","steps":[{{"result":{{"status":"passed"}}}}]}}"#)
        })
        .collect();
    let report = format!(r#"[{{"name":"{FEATURE}","elements":[{}]}}]"#, elements.join(","));
    let dir = world.dir.path().join("reports");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("core.json"), report).unwrap();
}

#[given(expr = "a feature file with the scenarios {string} and {string}")]
fn feature_file_with(world: &mut AcceptanceWorld, first: String, second: String) {
    world.harness.scenarios = vec![first, second];
    let path = world.dir.path().join("features/files/12-fixture.feature");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, fixture_feature(&world.harness.scenarios)).unwrap();
    world.harness.feature_file = Some(path);
}

#[given("both scenarios passed in their test runner")]
fn both_passed(world: &mut AcceptanceWorld) {
    let passed = world.harness.scenarios.clone();
    write_report(world, &passed);
}

#[given(expr = "only {string} passed in its test runner")]
fn only_passed(world: &mut AcceptanceWorld, name: String) {
    write_report(world, &[name]);
}

#[when("the acceptance gate runs")]
fn gate_runs(world: &mut AcceptanceWorld) {
    let reports = acceptance::read_reports(&world.dir.path().join("reports")).unwrap();
    let gate = acceptance::evaluate(&world.dir.path().join("features"), &reports).unwrap();
    world.harness.gate = Some(gate);
}

#[then(expr = "the gate passes with {int} of {int} scenarios covered")]
fn gate_passes(world: &mut AcceptanceWorld, covered: usize, total: usize) {
    let gate = world.harness.gate.as_ref().expect("the gate did not run");
    assert!(gate.passes(), "the gate failed:\n{}", gate.to_markdown());
    assert_eq!(gate.count(Status::Covered), covered);
    assert_eq!(gate.rows.len(), total);
    assert!(
        gate.to_markdown()
            .contains(&format!("{covered} of {total} automated scenarios passed"))
    );
}

#[then(expr = "the gate fails and lists {string} as uncovered")]
fn gate_fails(world: &mut AcceptanceWorld, name: String) {
    let gate = world.harness.gate.as_ref().expect("the gate did not run");
    assert!(!gate.passes(), "the gate passed");
    let summary = gate.to_markdown();
    let uncovered = summary
        .split("### Uncovered scenarios")
        .nth(1)
        .expect("no uncovered section");
    assert!(uncovered.contains(&format!("\"{name}\"")), "{summary}");
}

#[given(expr = "an issue whose Gherkin has a scenario named {string}")]
fn issue_with_scenario(world: &mut AcceptanceWorld, name: String) {
    world.harness.issue = Some(Issue {
        number: 12,
        title: "Fixture".into(),
        body: Some(format!(
            "## Acceptance criteria\n```gherkin\nFeature: {FEATURE}\n\n  Scenario: {name}\n    Given a step\n```\n"
        )),
        labels: vec![Label {
            name: "epic:files".into(),
        }],
    });
}

#[given(expr = "its feature file names that scenario {string}")]
fn feature_file_names(world: &mut AcceptanceWorld, name: String) {
    let path = world.dir.path().join("features/files/12-fixture.feature");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, fixture_feature(&[name])).unwrap();
    world.harness.feature_file = Some(path);
}

#[when("the features check runs")]
fn check_runs(world: &mut AcceptanceWorld) {
    let path = world.harness.feature_file.clone().expect("no feature file");
    let text = fs::read_to_string(&path).unwrap();
    let issue = world.harness.issue.as_ref().expect("no issue");
    world.harness.problems = features::check_feature(&path, &text, issue);
}

#[then("the check fails and names the feature file")]
fn check_fails(world: &mut AcceptanceWorld) {
    let path = world.harness.feature_file.as_ref().unwrap().display().to_string();
    assert!(!world.harness.problems.is_empty(), "the check passed");
    assert!(
        world.harness.problems.iter().all(|p| p.starts_with(&path)),
        "{:?}",
        world.harness.problems
    );
}
