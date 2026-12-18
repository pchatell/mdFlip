//! `cargo xtask <command>`: see `cargo xtask help`.

use anyhow::{Context, Result, bail};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use xtask::{acceptance, arch, features, github};

const HELP: &str = "\
Usage: cargo xtask <command>

Commands:
  features sync <issue>... [--force]   Copy the Gherkin of story issues to features/<epic>/<issue>-<slug>.feature
  features check [--offline]           Check every feature file against its issue and its layer tags
                                       (--offline: layer tags only, no GitHub access)
  acceptance report [--reports <dir>]  Acceptance gate: every scenario must have passed in its runner
                                       (reports default to target/acceptance)
  arch                                 Check the dependency rules between architecture layers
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
