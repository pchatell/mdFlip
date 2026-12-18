//! `cargo xtask <command>`: see `cargo xtask help`.

use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use xtask::{acceptance, arch, digest, docs, features, git, github, next, risk, trace};

const HELP: &str = "\
Usage: cargo xtask <command>

Commands:
  features sync <issue>... [--force]   Copy the Gherkin of story issues to features/<epic>/<issue>-<slug>.feature
  features check [--offline]           Check every feature file against its issue and its layer tags
                                       (--offline: layer tags only, no GitHub access)
  acceptance report [--reports <dir>]  Acceptance gate: every scenario must have passed in its runner
                                       (reports default to target/acceptance)
  arch                                 Check the dependency rules between architecture layers

Automated development harness (docs/harness.md):
  next [--wip <n>]                     Print the next ticket for the agents, or nothing
                                       (nothing while <n> tickets are in progress, default 1)
  risk [--base <rev>] [--issue <n>] [--perf <head.json> <base.json>] [--json]
                                       Deterministic risk of the current branch against <rev>
                                       (default origin/develop), rules in .github/risk-rules.toml
  trace check [--base <rev>]           Check that the branch, PR title and body (PR_BRANCH,
                                       PR_TITLE, PR_BODY) and every commit name the work item
  trace report <issue> [--reports <dir>]
                                       Traceability matrix of a work item: criteria, results, commits
  docs generate                        Rebuild the generated blocks of docs/*.md
  docs check [--base <rev>]            Generated blocks up to date and, with --base, mapped code
                                       changed with its document (docs/doc-map.toml, PR_BODY)
  digest                               Markdown digest of the open tickets
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let root = root.canonicalize().unwrap_or(root);
    std::env::current_dir()
        .ok()
        .and_then(|cwd| root.strip_prefix(&cwd).ok().map(Path::to_path_buf))
        .map_or(root.clone(), |rel| {
            if rel.as_os_str().is_empty() {
                PathBuf::from(".")
            } else {
                rel
            }
        })
}

fn run(args: &[&str]) -> Result<bool> {
    match args {
        ["features", "sync", rest @ ..] => sync(rest),
        ["features", "check", rest @ ..] => check(rest.contains(&"--offline")),
        ["acceptance", "report", rest @ ..] => report(rest),
        ["arch"] => Ok(report_problems("architecture rules", &arch::check(&root())?)),
        ["next", rest @ ..] => next_ticket(rest),
        ["risk", rest @ ..] => risk_check(rest),
        ["trace", "check", rest @ ..] => trace_check(rest),
        ["trace", "report", issue, rest @ ..] => trace_report(issue, rest),
        ["docs", "generate"] => docs_generate(),
        ["docs", "check", rest @ ..] => docs_check(rest),
        ["digest"] => {
            let issues = github::fetch_open_issues()?;
            let ready = issues.iter().filter(|i| next::is_candidate(i)).count();
            print!("{}", digest::render(&issues, ready));
            Ok(true)
        }
        ["help" | "--help" | "-h"] | [] => {
            print!("{HELP}");
            Ok(true)
        }
        _ => bail!("unknown command `{}`\n\n{HELP}", args.join(" ")),
    }
}

fn report_problems(what: &str, problems: &[String]) -> bool {
    if problems.is_empty() {
        println!("{what}: ok");
        return true;
    }
    eprintln!("{what}: {} problem(s)", problems.len());
    for problem in problems {
        eprintln!("  - {problem}");
    }
    false
}

fn sync(args: &[&str]) -> Result<bool> {
    let force = args.contains(&"--force");
    let numbers: Vec<u64> = args
        .iter()
        .filter(|arg| !arg.starts_with("--"))
        .map(|arg| {
            arg.trim_start_matches('#')
                .parse()
                .with_context(|| format!("`{arg}` is not an issue number"))
        })
        .collect::<Result<_>>()?;
    if numbers.is_empty() {
        bail!("give at least one issue number, e.g. `cargo xtask features sync 9`");
    }
    for number in numbers {
        let issue = github::fetch_issue(number)?;
        let path = features::feature_path(&root().join("features"), &issue)?;
        if path.exists() && !force {
            bail!(
                "{} already exists: edit it, or pass --force to overwrite it and its layer tags",
                path.display()
            );
        }
        std::fs::create_dir_all(path.parent().context("feature path has no parent")?)?;
        std::fs::write(&path, features::render_feature(&issue)?)?;
        println!(
            "wrote {} (add a layer tag: @core, @ui, @e2e or @manual)",
            path.display()
        );
    }
    Ok(true)
}

fn check(offline: bool) -> Result<bool> {
    let mut problems = Vec::new();
    let files = features::find_feature_files(&root().join("features"))?;
    for file in &files {
        let text = std::fs::read_to_string(file)?;
        let Some(number) = features::issue_number(file) else {
            problems.push(format!(
                "{}: name must start with the issue number",
                file.display()
            ));
            continue;
        };
        if offline {
            match features::parse(&text, file) {
                Ok(feature) => problems.extend(
                    features::expected_scenarios(&feature)
                        .1
                        .into_iter()
                        .map(|p| format!("{}: {p}", file.display())),
                ),
                Err(error) => problems.push(error.to_string()),
            }
        } else {
            problems.extend(features::check_feature(
                file,
                &text,
                &github::fetch_issue(number)?,
            ));
        }
    }
    Ok(report_problems(
        &format!("{} feature file(s)", files.len()),
        &problems,
    ))
}

fn report(args: &[&str]) -> Result<bool> {
    let reports_dir = match args {
        ["--reports", dir] => PathBuf::from(dir),
        [] => root().join("target/acceptance"),
        _ => bail!("usage: cargo xtask acceptance report [--reports <dir>]"),
    };
    let reports = acceptance::read_reports(&reports_dir)?;
    let gate = acceptance::evaluate(&root().join("features"), &reports)?;
    let summary = gate.to_markdown();
    println!("{summary}");
    if let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY") {
        let mut file = std::fs::OpenOptions::new().append(true).create(true).open(path)?;
        file.write_all(summary.as_bytes())?;
    }
    Ok(gate.passes())
}

/// The value after `--<name>`, if given.
fn option<'a>(args: &[&'a str], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|arg| *arg == name)
        .and_then(|i| args.get(i + 1).copied())
}

fn base(args: &[&str]) -> String {
    option(args, "--base").unwrap_or("origin/develop").to_owned()
}

fn parse_issue(text: &str) -> Result<u64> {
    text.trim_start_matches('#')
        .parse()
        .with_context(|| format!("`{text}` is not an issue number"))
}

fn next_ticket(args: &[&str]) -> Result<bool> {
    let wip: usize = option(args, "--wip")
        .map_or(Ok(1), str::parse)
        .context("--wip takes a number")?;
    let issues = github::fetch_open_issues()?;
    let busy = next::in_progress(&issues);
    if busy >= wip {
        eprintln!("{busy} ticket(s) in progress, limit {wip}: nothing to start");
        return Ok(true);
    }
    let mut states = BTreeMap::new();
    for issue in issues.iter().filter(|i| next::is_candidate(i)) {
        for dep in next::dependencies(issue.body.as_deref().unwrap_or_default()) {
            if let std::collections::btree_map::Entry::Vacant(entry) = states.entry(dep) {
                entry.insert(github::is_closed(dep)?);
            }
        }
    }
    let is_closed = |n: u64| states.get(&n).copied().unwrap_or(false);
    match next::pick(&issues, &is_closed) {
        Some(issue) => println!("{}", issue.number),
        None => eprintln!("no ready ticket with all its dependencies closed"),
    }
    Ok(true)
}

fn read_perf(path: &str) -> Result<BTreeMap<String, f64>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
    serde_json::from_str(&text).with_context(|| format!("{path} must map measure names to numbers"))
}

fn env_or_empty(name: &str) -> String {
    std::env::var(name).unwrap_or_default()
}

fn pull_request_issue() -> Result<Option<u64>> {
    let branch = match std::env::var("PR_BRANCH") {
        Ok(branch) if !branch.is_empty() => branch,
        _ => git::current_branch()?,
    };
    Ok(trace::branch_issue(&branch).or_else(|| trace::title_issue(&env_or_empty("PR_TITLE"))))
}

fn risk_check(args: &[&str]) -> Result<bool> {
    let rules = risk::Rules::load(&root().join(".github/risk-rules.toml"))?;
    let issue = match option(args, "--issue") {
        Some(text) => Some(parse_issue(text)?),
        None => pull_request_issue()?,
    };
    let perf = match args.iter().position(|a| *a == "--perf") {
        Some(i) => match (args.get(i + 1), args.get(i + 2)) {
            (Some(head), Some(base)) => Some((read_perf(head)?, read_perf(base)?)),
            _ => bail!("usage: --perf <head.json> <base.json>"),
        },
        None => None,
    };
    let changes = risk::ChangeSet {
        issue,
        files: git::changes(&base(args))?,
        perf,
    };
    let assessment = risk::assess(&changes, &rules)?;
    if args.contains(&"--json") {
        println!("{}", serde_json::to_string_pretty(&assessment)?);
    } else {
        print!("{}", assessment.to_markdown());
    }
    Ok(true)
}

fn trace_check(args: &[&str]) -> Result<bool> {
    let branch = match std::env::var("PR_BRANCH") {
        Ok(branch) if !branch.is_empty() => branch,
        _ => git::current_branch()?,
    };
    let pr = trace::PullRequest {
        branch,
        title: env_or_empty("PR_TITLE"),
        body: env_or_empty("PR_BODY"),
        commits: git::commits(&base(args))?,
    };
    Ok(report_problems("traceability", &trace::check(&pr)))
}

fn trace_report(issue: &str, args: &[&str]) -> Result<bool> {
    let issue = parse_issue(issue)?;
    let reports_dir =
        option(args, "--reports").map_or_else(|| root().join("target/acceptance"), PathBuf::from);
    let reports = acceptance::read_reports(&reports_dir)?;
    let gate = acceptance::evaluate(&root().join("features"), &reports)?;
    let mut out = format!(
        "## Traceability of #{issue}\n\n| Criterion | Scenario | Layer | Result |\n| --- | --- | --- | --- |\n"
    );
    for row in gate.rows.iter().filter(|row| row.issue == Some(issue)) {
        let result = match row.status {
            acceptance::Status::Covered => "passed",
            acceptance::Status::Manual => "manual, checked at release",
            acceptance::Status::Uncovered => "not passed",
        };
        let layer = row
            .scenario
            .layer
            .map_or_else(|| "none".to_owned(), |l| l.to_string());
        let _ = writeln!(
            out,
            "| {} | {} | {layer} | {result} |",
            row.scenario
                .ac
                .as_deref()
                .map_or_else(|| "?".to_owned(), |ac| format!("@{ac}")),
            row.scenario.name
        );
    }
    out.push_str("\n### Commits\n\n");
    for (sha, title) in git::log_titles()?
        .into_iter()
        .filter(|(_, title)| trace::title_issue(title) == Some(issue))
    {
        let _ = writeln!(out, "- {sha} {title}");
    }
    print!("{out}");
    Ok(true)
}

fn markdown_docs() -> Result<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(root().join("docs"))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    paths.sort();
    Ok(paths)
}

fn docs_generate() -> Result<bool> {
    let blocks = docs::blocks(&root())?;
    for path in markdown_docs()? {
        let text = std::fs::read_to_string(&path)?;
        let updated = docs::apply(&text, &blocks)?;
        if updated != text {
            std::fs::write(&path, updated)?;
            println!("updated {}", path.display());
        }
    }
    Ok(true)
}

fn docs_check(args: &[&str]) -> Result<bool> {
    let blocks = docs::blocks(&root())?;
    let mut problems = Vec::new();
    for path in markdown_docs()? {
        let text = std::fs::read_to_string(&path)?;
        if docs::apply(&text, &blocks)? != text {
            problems.push(format!(
                "{}: generated blocks are stale, run `cargo xtask docs generate`",
                path.display()
            ));
        }
    }
    if option(args, "--base").is_some() {
        let map = docs::DocMap::load(&root().join("docs/doc-map.toml"))?;
        let changed: Vec<String> = git::changes(&base(args))?.into_iter().map(|c| c.path).collect();
        problems.extend(docs::check_map(&map, &changed, &env_or_empty("PR_BODY"))?);
    }
    Ok(report_problems("documentation", &problems))
}
