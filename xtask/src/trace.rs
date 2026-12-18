//! Traceability: every branch, commit and pull request names its work item.
//!
//! - branch `feature/<n>-<slug>` (or a `claude/...` branch with `#<n>` in the PR title);
//! - commit title `type(scope): #<n> description` and a `Refs: #<n>` trailer;
//! - pull request title in the same format and `Closes #<n>` in its body.
//!
//! Release, hotfix and Dependabot branches carry no work item and are skipped.

use crate::next::issue_refs;

/// Branch prefixes that carry no work item.
pub const UNTRACKED_BRANCHES: &[&str] = &["dependabot/", "release/", "hotfix/"];

#[derive(Debug, Clone)]
pub struct Commit {
    pub sha: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct PullRequest {
    pub branch: String,
    pub title: String,
    pub body: String,
    pub commits: Vec<Commit>,
}

/// The work item named by a branch `feature/<n>-...` or `bugfix/<n>-...`.
#[must_use]
pub fn branch_issue(branch: &str) -> Option<u64> {
    let rest = branch
        .strip_prefix("feature/")
        .or_else(|| branch.strip_prefix("bugfix/"))?;
    rest.split('-').next()?.parse().ok()
}

/// The work item right after the Conventional Commits prefix: `feat(x): #9 ...`.
#[must_use]
pub fn title_issue(title: &str) -> Option<u64> {
    let (prefix, rest) = title.split_once(": ")?;
    if prefix.is_empty() || prefix.contains(' ') {
        return None;
    }
    let number = rest.strip_prefix('#')?;
    let digits: String = number.chars().take_while(char::is_ascii_digit).collect();
    let after = &number[digits.len()..];
    if !after.starts_with(' ') {
        return None;
    }
    digits.parse().ok()
}

fn has_line(text: &str, keywords: &[&str], issue: u64) -> bool {
    text.lines().any(|line| {
        let line = line.trim().to_ascii_lowercase();
        keywords.iter().any(|keyword| {
            line.strip_prefix(keyword)
                .is_some_and(|rest| issue_refs(rest).contains(&issue))
        })
    })
}

/// The work item of a pull request: from its branch, else from its title.
#[must_use]
pub fn work_item(pr: &PullRequest) -> Option<u64> {
    branch_issue(&pr.branch).or_else(|| title_issue(&pr.title))
}

/// Problems of a pull request. Empty when everything names its work item.
#[must_use]
pub fn check(pr: &PullRequest) -> Vec<String> {
    if UNTRACKED_BRANCHES
        .iter()
        .any(|prefix| pr.branch.starts_with(prefix))
    {
        return Vec::new();
    }
    let Some(issue) = work_item(pr) else {
        return vec![format!(
            "no work item: name the branch feature/<issue>-<slug> or start the title description with #<issue> (branch `{}`, title \"{}\")",
            pr.branch, pr.title
        )];
    };
    let mut problems = Vec::new();
    match title_issue(&pr.title) {
        Some(n) if n == issue => {}
        Some(n) => problems.push(format!(
            "the pull request title names #{n}, the branch names #{issue}"
        )),
        None => problems.push(format!(
            "the pull request title must read `type(scope): #{issue} description`, not \"{}\"",
            pr.title
        )),
    }
    if !has_line(&pr.body, &["closes", "fixes", "resolves"], issue) {
        problems.push(format!("the pull request body must contain `Closes #{issue}`"));
    }
    for commit in pr.commits.iter().filter(|c| !c.title.starts_with("Merge ")) {
        let short = &commit.sha[..commit.sha.len().min(7)];
        if title_issue(&commit.title) != Some(issue) {
            problems.push(format!(
                "commit {short} \"{}\" must be titled `type(scope): #{issue} description`",
                commit.title
            ));
        }
        if !has_line(&commit.body, &["refs:"], issue) {
            problems.push(format!(
                "commit {short} \"{}\" misses the trailer `Refs: #{issue}`",
                commit.title
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(title: &str, body: &str) -> Commit {
        Commit {
            sha: "0123456789abcdef".into(),
            title: title.into(),
            body: body.into(),
        }
    }

    fn pr(branch: &str, title: &str, commits: Vec<Commit>) -> PullRequest {
        PullRequest {
            branch: branch.into(),
            title: title.into(),
            body: "## What\n\nCloses #9\n".into(),
            commits,
        }
    }

    #[test]
    fn reads_work_items() {
        assert_eq!(branch_issue("feature/9-open-a-file"), Some(9));
        assert_eq!(branch_issue("claude/project-thread-x"), None);
        assert_eq!(title_issue("feat(files): #9 open a file"), Some(9));
        assert_eq!(title_issue("feat!: #12 drop x"), Some(12));
        assert_eq!(title_issue("feat(files): open a file (#9)"), None);
        assert_eq!(title_issue("feat(files): #9open"), None);
    }

    #[test]
    fn a_traced_pull_request_passes() {
        let pr = pr(
            "feature/9-open-a-file",
            "feat(files): #9 open a file",
            vec![
                commit("test(files): #9 add steps", "Cover @ac-9.1.\n\nRefs: #9\n"),
                commit("Merge branch 'develop' into feature/9-open-a-file", ""),
            ],
        );
        assert_eq!(check(&pr), Vec::<String>::new());
    }

    #[test]
    fn untraced_commits_and_titles_are_reported() {
        let mut pr = pr(
            "feature/9-open-a-file",
            "feat(files): #10 open a file",
            vec![commit("feat(files): open a file", "Refs: #9")],
        );
        pr.body = "Fixes nothing".into();
        let problems = check(&pr);
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems[0].contains("names #10, the branch names #9"));
        assert!(problems[1].contains("Closes #9"));
        assert!(problems[2].contains("commit 0123456 \"feat(files): open a file\""));
    }

    #[test]
    fn claude_branches_use_the_title_and_releases_are_skipped() {
        let pr = pr(
            "claude/project-thread-x",
            "chore(harness): #9 set up",
            vec![commit("chore(harness): #9 set up", "Refs: #9")],
        );
        assert!(check(&pr).is_empty());
        let release = pr_with_branch("release/0.1.0");
        assert!(check(&release).is_empty());
        let unnamed = pr_with_branch("claude/x");
        assert!(check(&unnamed)[0].starts_with("no work item"));
    }

    fn pr_with_branch(branch: &str) -> PullRequest {
        pr(branch, "chore: prepare", Vec::new())
    }
}
