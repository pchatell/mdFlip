//! The daily digest: what waits for the owner, what the agents are doing.

use crate::github::Issue;
use std::fmt::Write as _;

/// Sections of the digest: title and the `status:` label they list, owner first.
pub const SECTIONS: &[(&str, &str)] = &[
    ("Waiting for you: story to clarify", "status:needs-clarification"),
    ("Waiting for you: decision to take", "status:needs-decision"),
    (
        "Waiting for you: pull request to approve",
        "status:needs-approval",
    ),
    ("Blocked after 3 fix loops", "status:blocked"),
    ("In progress", "status:in-progress"),
    ("In review", "status:in-review"),
];

/// Markdown digest of the open issues.
#[must_use]
pub fn render(issues: &[Issue], ready: usize) -> String {
    let mut out = String::from("## MdFlip digest\n");
    for (title, label) in SECTIONS {
        let items: Vec<&Issue> = issues
            .iter()
            .filter(|issue| issue.labels.iter().any(|l| l.name == *label))
            .collect();
        if items.is_empty() {
            continue;
        }
        let _ = writeln!(out, "\n### {title}\n");
        for issue in items {
            let _ = writeln!(out, "- #{} {}", issue.number, issue.title);
        }
    }
    let waiting = SECTIONS[..3]
        .iter()
        .map(|(_, label)| {
            issues
                .iter()
                .filter(|i| i.labels.iter().any(|l| l.name == *label))
                .count()
        })
        .sum::<usize>();
    if waiting == 0 {
        out.push_str("\nNothing waits for you.\n");
    }
    let _ = writeln!(out, "\n{ready} ticket(s) ready in the backlog.");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::Label;

    #[test]
    fn lists_what_waits_for_the_owner_first() {
        let issue = |number, label: &str| Issue {
            number,
            title: format!("T{number}"),
            body: None,
            labels: vec![Label { name: label.into() }],
        };
        let digest = render(
            &[issue(9, "status:in-progress"), issue(12, "status:needs-decision")],
            4,
        );
        let decision = digest.find("#12 T12").unwrap();
        let progress = digest.find("#9 T9").unwrap();
        assert!(decision < progress, "{digest}");
        assert!(digest.contains("4 ticket(s) ready"));
        assert!(!render(&[], 0).contains("Waiting for you"));
    }
}
