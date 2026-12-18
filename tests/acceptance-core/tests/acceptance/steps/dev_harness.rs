//! Steps of "Set up the automated development harness" (issue #39): the
//! dispatcher, the risk check, the traceability check and the documentation
//! check, run on fixtures.

// cucumber hands captured parameters over by value.
#![allow(clippy::needless_pass_by_value)]

use crate::world::AcceptanceWorld;
use cucumber::{given, then, when};
use std::path::Path;
use xtask::docs::{self, DocMap};
use xtask::github::{Issue, Label};
use xtask::next;
use xtask::risk::{self, ChangeSet, FileChange, FileStatus, Risk, Rules};
use xtask::trace::{self, Commit, PullRequest};

fn ticket(number: u64, priority: &str, body: &str) -> Issue {
    Issue {
        number,
        title: format!("Ticket {number}"),
        body: Some(body.into()),
        labels: ["status:ready", "type:story", &format!("priority:{priority}")]
            .iter()
            .map(|name| Label { name: (*name).into() })
            .collect(),
    }
}

fn number(text: &str) -> u64 {
    text.trim_start_matches('#').parse().expect("not an issue number")
}

#[given(regex = r"^the ready ticket (#\d+) in (P\d) and the ready ticket (#\d+) in (P\d)$")]
fn two_tickets(world: &mut AcceptanceWorld, first: String, p1: String, second: String, p2: String) {
    world.dev.tickets = vec![ticket(number(&first), &p1, ""), ticket(number(&second), &p2, "")];
}

#[given(regex = r"^the ready ticket (#\d+) in (P\d) that depends on the open issue (#\d+)$")]
fn ticket_with_dependency(world: &mut AcceptanceWorld, id: String, priority: String, dependency: String) {
    world.dev.tickets.push(ticket(
        number(&id),
        &priority,
        &format!("## Notes\nDepends on {dependency}.\n"),
    ));
}

#[given(regex = r"^the ready ticket (#\d+) in (P\d)$")]
fn one_ticket(world: &mut AcceptanceWorld, id: String, priority: String) {
    world.dev.tickets.push(ticket(number(&id), &priority, ""));
}

#[when("the dispatcher picks the next ticket")]
fn dispatcher_picks(world: &mut AcceptanceWorld) {
    let all_open = |_: u64| false;
    world.dev.picked = next::pick(&world.dev.tickets, &all_open).map(|issue| issue.number);
}

#[then(regex = r"^it picks (#\d+)$")]
fn it_picks(world: &mut AcceptanceWorld, id: String) {
    assert_eq!(world.dev.picked, Some(number(&id)));
}

#[given(regex = r#"^a pull request for (#\d+) that changes "([^"]+)"$"#)]
fn pull_request_changing(world: &mut AcceptanceWorld, id: String, path: String) {
    world.dev.issue = Some(number(&id));
    world.dev.changed = vec![path];
}

#[when("the risk check runs")]
fn risk_check_runs(world: &mut AcceptanceWorld) {
    let rules = Rules::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/risk-rules.toml"))
        .expect("cannot load the risk rules");
    let changes = ChangeSet {
        issue: world.dev.issue,
        files: world
            .dev
            .changed
            .iter()
            .map(|path| FileChange::new(path, FileStatus::Modified, 10))
            .collect(),
        perf: None,
    };
    world.dev.assessment = Some(risk::assess(&changes, &rules).expect("the risk check failed"));
}

#[then(expr = "the risk is high because of {string}")]
fn risk_is_high(world: &mut AcceptanceWorld, reason: String) {
    let assessment = world.dev.assessment.as_ref().expect("the risk check did not run");
    assert_eq!(assessment.risk, Risk::High);
    assert!(
        assessment.reasons.iter().any(|r| r.contains(&reason)),
        "{:?}",
        assessment.reasons
    );
}

#[then("the risk is low")]
fn risk_is_low(world: &mut AcceptanceWorld) {
    let assessment = world.dev.assessment.as_ref().expect("the risk check did not run");
    assert_eq!(assessment.risk, Risk::Low, "{:?}", assessment.reasons);
}

#[given(expr = "a pull request for {word} on the branch {string}")]
fn pull_request_on_branch(world: &mut AcceptanceWorld, id: String, branch: String) {
    let id = number(&id);
    world.dev.pull_request = Some(PullRequest {
        branch,
        title: format!("feat(files): #{id} open a markdown file from disk"),
        body: format!("Closes #{id}\n"),
        commits: Vec::new(),
    });
}

#[given(expr = "a commit titled {string}")]
fn commit_titled(world: &mut AcceptanceWorld, title: String) {
    let pr = world.dev.pull_request.as_mut().expect("no pull request");
    let refs = trace::work_item(pr)
        .map(|n| format!("Refs: #{n}\n"))
        .unwrap_or_default();
    pr.commits.push(Commit {
        sha: "a1b2c3d4e5f6".into(),
        title,
        body: refs,
    });
}

#[when("the traceability check runs")]
fn trace_check_runs(world: &mut AcceptanceWorld) {
    world.dev.problems = trace::check(world.dev.pull_request.as_ref().expect("no pull request"));
}

#[then(expr = "the check fails and names the commit {string}")]
fn check_names_commit(world: &mut AcceptanceWorld, title: String) {
    assert!(
        world
            .dev
            .problems
            .iter()
            .any(|p| p.contains(&format!("\"{title}\""))),
        "{:?}",
        world.dev.problems
    );
}

#[given(expr = "the documentation map links {string} to {string}")]
fn doc_map_links(world: &mut AcceptanceWorld, paths: String, doc: String) {
    world.dev.doc_map = Some(
        toml::from_str::<DocMap>(&format!("[[link]]\npaths = [\"{paths}\"]\ndoc = \"{doc}\"\n"))
            .expect("invalid documentation map"),
    );
}

#[given(expr = "a pull request that changes {string}")]
fn pull_request_changes(world: &mut AcceptanceWorld, path: String) {
    world.dev.changed = vec![path];
}

#[when("the documentation check runs")]
fn docs_check_runs(world: &mut AcceptanceWorld) {
    let map = world.dev.doc_map.as_ref().expect("no documentation map");
    world.dev.problems = docs::check_map(map, &world.dev.changed, "Closes #9").expect("the check failed");
}

#[then(expr = "the check fails and asks for {string}")]
fn check_asks_for(world: &mut AcceptanceWorld, line: String) {
    assert!(!world.dev.problems.is_empty(), "the check passed");
    assert!(
        world.dev.problems.iter().all(|p| p.contains(&line)),
        "{:?}",
        world.dev.problems
    );
}
