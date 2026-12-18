//! The dispatcher: which ticket the agents work on next.
//!
//! A ticket is eligible when it is open, labelled `status:ready`, typed
//! `type:story` or `type:tech`, not paused, and every issue it depends on
//! ("Depends on #8 and #9." in its body) is closed. The highest priority
//! wins (`priority:P0` first), then the oldest issue.

use crate::github::Issue;
use std::collections::BTreeSet;

/// Labels that keep a ticket out of the dispatcher's hands.
pub const HOLD_LABELS: &[&str] = &[
    "agent:paused",
    "status:in-progress",
    "status:needs-clarification",
    "status:needs-decision",
    "status:in-review",
    "status:needs-approval",
    "status:blocked",
];

/// Issue numbers listed on the "Depends on" lines of a body.
#[must_use]
pub fn dependencies(body: &str) -> BTreeSet<u64> {
    body.lines()
        .map(str::trim_start)
        .filter(|line| line.to_ascii_lowercase().starts_with("depends on"))
        .flat_map(issue_refs)
        .collect()
}

/// Every `#<number>` of a text.
#[must_use]
pub fn issue_refs(text: &str) -> Vec<u64> {
    text.split('#')
        .skip(1)
        .filter_map(|rest| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .collect()
}

fn has(issue: &Issue, label: &str) -> bool {
    issue.labels.iter().any(|l| l.name == label)
}

fn priority_rank(issue: &Issue) -> u8 {
    match issue.label_value("priority") {
        Some("P0") => 0,
        Some("P1") => 1,
        Some("P2") => 2,
        _ => 3,
    }
}

/// Is the ticket ready for an agent, dependencies aside?
#[must_use]
pub fn is_candidate(issue: &Issue) -> bool {
    has(issue, "status:ready")
        && (has(issue, "type:story") || has(issue, "type:tech"))
        && !HOLD_LABELS.iter().any(|label| has(issue, label))
}

/// The issues a ticket waits for: its dependencies that are not closed.
#[must_use]
pub fn open_dependencies(issue: &Issue, is_closed: &dyn Fn(u64) -> bool) -> Vec<u64> {
    dependencies(issue.body.as_deref().unwrap_or_default())
        .into_iter()
        .filter(|number| !is_closed(*number))
        .collect()
}

/// The next ticket, if any, among open issues.
#[must_use]
pub fn pick<'a>(issues: &'a [Issue], is_closed: &dyn Fn(u64) -> bool) -> Option<&'a Issue> {
    let mut candidates: Vec<&Issue> = issues
        .iter()
        .filter(|issue| is_candidate(issue))
        .filter(|issue| open_dependencies(issue, is_closed).is_empty())
        .collect();
    candidates.sort_by_key(|issue| (priority_rank(issue), issue.number));
    candidates.first().copied()
}

/// Number of tickets the agents are busy with (`status:in-progress` or `status:in-review`).
/// Tickets waiting for the owner do not count.
#[must_use]
pub fn in_progress(issues: &[Issue]) -> usize {
    issues
        .iter()
        .filter(|issue| has(issue, "status:in-progress") || has(issue, "status:in-review"))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::github::Label;

    fn ticket(number: u64, labels: &[&str], body: &str) -> Issue {
        Issue {
            number,
            title: format!("Ticket {number}"),
            body: Some(body.into()),
            labels: labels.iter().map(|name| Label { name: (*name).into() }).collect(),
        }
    }

    #[test]
    fn reads_dependencies() {
        assert_eq!(
            dependencies("## Notes\nDepends on #9 and #28.\nSee #4."),
            BTreeSet::from([9, 28])
        );
        assert!(dependencies("No dependency").is_empty());
    }

    #[test]
    fn picks_by_priority_then_age_and_skips_open_dependencies() {
        let ready = ["status:ready", "type:story"];
        let issues = vec![
            ticket(20, &[&ready[..], &["priority:P1"]].concat(), ""),
            ticket(22, &[&ready[..], &["priority:P0"]].concat(), ""),
            ticket(21, &[&ready[..], &["priority:P0"]].concat(), "Depends on #19."),
            ticket(23, &["type:story", "priority:P0"], ""),
        ];
        let closed = |n: u64| n == 19;
        assert_eq!(pick(&issues, &closed).map(|i| i.number), Some(21));
        let none_closed = |_: u64| false;
        assert_eq!(pick(&issues, &none_closed).map(|i| i.number), Some(22));
    }

    #[test]
    fn held_tickets_are_not_candidates() {
        let issue = ticket(5, &["status:ready", "type:tech", "agent:paused"], "");
        assert!(!is_candidate(&issue));
        let decision = ticket(6, &["status:ready", "type:decision"], "");
        assert!(!is_candidate(&decision));
        let busy = [
            ticket(7, &["status:in-progress"], ""),
            ticket(8, &["status:in-review"], ""),
            ticket(9, &["status:needs-approval"], ""),
        ];
        assert_eq!(in_progress(&busy), 2);
    }
}
