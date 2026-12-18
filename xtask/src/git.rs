//! Reads a pull request's changes from the local git repository.

use crate::risk::{FileChange, FileStatus};
use crate::trace::Commit;
use anyhow::{Context, Result, bail};
use std::process::Command;

fn git(args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .context("failed to run `git`")?;
    if !output.status.success() {
        bail!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The text of a file at a revision, `None` when it does not exist there.
#[must_use]
pub fn show(revision: &str, path: &str) -> Option<String> {
    git(&["show", &format!("{revision}:{path}")]).ok()
}

/// The current branch name.
///
/// # Errors
/// When git fails.
pub fn current_branch() -> Result<String> {
    Ok(git(&["rev-parse", "--abbrev-ref", "HEAD"])?.trim().to_owned())
}

fn needs_text(path: &str) -> bool {
    path.ends_with(".feature") || path == "Cargo.lock" || path == "pnpm-lock.yaml"
}

/// The files changed between the merge base with `base` and the working tree's `HEAD`.
///
/// # Errors
/// When git fails.
pub fn changes(base: &str) -> Result<Vec<FileChange>> {
    let range = format!("{base}...HEAD");
    let mut lines = std::collections::BTreeMap::new();
    for line in git(&["diff", "--numstat", "--no-renames", &range])?.lines() {
        let mut parts = line.split('\t');
        let (Some(added), Some(removed), Some(path)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let count = added.parse::<usize>().unwrap_or(0) + removed.parse::<usize>().unwrap_or(0);
        lines.insert(path.to_owned(), count);
    }
    let merge_base = git(&["merge-base", base, "HEAD"])?.trim().to_owned();
    let mut files = Vec::new();
    for line in git(&["diff", "--name-status", "--no-renames", &range])?.lines() {
        let Some((status, path)) = line.split_once('\t') else {
            continue;
        };
        let status = match status.chars().next() {
            Some('A') => FileStatus::Added,
            Some('D') => FileStatus::Deleted,
            _ => FileStatus::Modified,
        };
        let mut change = FileChange::new(path, status, lines.get(path).copied().unwrap_or(0));
        if needs_text(path) {
            change.before = show(&merge_base, path);
            change.after = show("HEAD", path);
        }
        files.push(change);
    }
    Ok(files)
}

/// The commits of `base..HEAD`, oldest first.
///
/// # Errors
/// When git fails.
pub fn commits(base: &str) -> Result<Vec<Commit>> {
    let log = git(&[
        "log",
        "--reverse",
        "--format=%H%x1f%s%x1f%b%x1e",
        &format!("{base}..HEAD"),
    ])?;
    Ok(log
        .split('\u{1e}')
        .filter_map(|entry| {
            let mut fields = entry.trim_start_matches('\n').split('\u{1f}');
            Some(Commit {
                sha: fields.next().filter(|s| !s.is_empty())?.to_owned(),
                title: fields.next()?.to_owned(),
                body: fields.next().unwrap_or_default().to_owned(),
            })
        })
        .collect())
}

/// Titles of the commits on `HEAD` that name a work item, newest first.
///
/// # Errors
/// When git fails.
pub fn log_titles() -> Result<Vec<(String, String)>> {
    Ok(git(&["log", "--format=%h%x1f%s", "-n", "2000"])?
        .lines()
        .filter_map(|line| line.split_once('\u{1f}'))
        .map(|(sha, title)| (sha.to_owned(), title.to_owned()))
        .collect())
}
