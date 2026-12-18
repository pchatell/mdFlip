//! Keeps the technical documentation in step with the code.
//!
//! - Generated blocks: the text between `<!-- generated:<name> -->` and
//!   `<!-- /generated:<name> -->` in `docs/*.md` is rebuilt from the code by
//!   `cargo xtask docs generate`, and `docs check` fails when it is stale.
//! - Documentation map (`docs/doc-map.toml`): a pull request that changes
//!   mapped code must change the mapped document too, or justify it with a
//!   `Docs: unchanged, <reason>` line in its body.

use crate::features::{self, Layer};
use anyhow::{Context, Result, bail};
use globset::{Glob, GlobSetBuilder};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

/// The line a pull request adds when mapped code changes without its document.
pub const UNCHANGED_PREFIX: &str = "Docs: unchanged,";

#[derive(Debug, Clone, Deserialize)]
pub struct Link {
    pub paths: Vec<String>,
    pub doc: String,
    #[serde(default)]
    pub section: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocMap {
    #[serde(rename = "link", default)]
    pub links: Vec<Link>,
}

impl DocMap {
    /// Reads the documentation map.
    ///
    /// # Errors
    /// When the file cannot be read or parsed.
    pub fn load(path: &Path) -> Result<DocMap> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))
    }
}

/// Does the pull request body justify unchanged documentation?
#[must_use]
pub fn justified(body: &str) -> bool {
    body.lines().any(|line| {
        line.trim()
            .strip_prefix(UNCHANGED_PREFIX)
            .is_some_and(|reason| !reason.trim().is_empty() && !reason.contains("<reason>"))
    })
}

/// Problems of a pull request against the documentation map.
///
/// # Errors
/// When a glob of the map is invalid.
pub fn check_map(map: &DocMap, changed: &[String], body: &str) -> Result<Vec<String>> {
    if justified(body) {
        return Ok(Vec::new());
    }
    let changed_set: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let mut problems = Vec::new();
    for link in &map.links {
        let mut builder = GlobSetBuilder::new();
        for pattern in &link.paths {
            builder.add(Glob::new(pattern).with_context(|| format!("invalid glob `{pattern}`"))?);
        }
        let set = builder.build()?;
        let hits: Vec<&str> = changed
            .iter()
            .map(String::as_str)
            .filter(|path| set.is_match(path) && *path != link.doc)
            .collect();
        if hits.is_empty() || changed_set.contains(link.doc.as_str()) {
            continue;
        }
        let section = link
            .section
            .as_deref()
            .map_or_else(String::new, |s| format!(", section \"{s}\""));
        problems.push(format!(
            "{} changed without {}{section}: update it, or add the line `{UNCHANGED_PREFIX} <reason>` to the pull request body",
            hits.join(", "),
            link.doc
        ));
    }
    Ok(problems)
}

/// Replaces the generated blocks of a document. Unknown block names are an error.
///
/// # Errors
/// When a block is not closed or has no generator.
pub fn apply(text: &str, blocks: &BTreeMap<String, String>) -> Result<String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!-- generated:") {
        let open_end = start + rest[start..].find("-->").context("unclosed generated marker")? + 3;
        let name = rest[start + "<!-- generated:".len()..open_end - 3].trim();
        let close = format!("<!-- /generated:{name} -->");
        let Some(close_at) = rest[open_end..].find(&close) else {
            bail!("generated block `{name}` has no `{close}`");
        };
        let Some(content) = blocks.get(name) else {
            bail!("no generator for the block `{name}`");
        };
        out.push_str(&rest[..open_end]);
        out.push('\n');
        out.push_str(content);
        out.push_str(&close);
        rest = &rest[open_end + close_at + close.len()..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Table of the feature files: one row per work item.
///
/// # Errors
/// When a feature file cannot be read.
pub fn features_block(features_dir: &Path) -> Result<String> {
    let mut out = String::from("| Issue | Feature | Scenarios | Layers |\n| --- | --- | --- | --- |\n");
    for file in features::find_feature_files(features_dir)? {
        let text = std::fs::read_to_string(&file)?;
        let Ok(feature) = features::parse(&text, &file) else {
            continue;
        };
        let (scenarios, _) = features::expected_scenarios(&feature);
        let layers: BTreeSet<Layer> = scenarios.iter().filter_map(|s| s.layer).collect();
        let layers: Vec<String> = layers.iter().map(ToString::to_string).collect();
        let issue = features::issue_number(&file).map_or_else(|| "?".into(), |n| format!("#{n}"));
        let _ = writeln!(
            out,
            "| {issue} | {} | {} | {} |",
            feature.name,
            scenarios.len(),
            layers.join(" ")
        );
    }
    Ok(out)
}

/// Table of the workspace crates and their internal dependencies.
///
/// # Errors
/// When a manifest cannot be read or parsed.
pub fn crates_block(root: &Path) -> Result<String> {
    let workspace: toml::Table = toml::from_str(&std::fs::read_to_string(root.join("Cargo.toml"))?)?;
    let members: Vec<String> = workspace
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|m| m.as_str().map(str::to_owned))
        .collect();
    let mut rows = Vec::new();
    let mut names = BTreeSet::new();
    for member in &members {
        let manifest: toml::Table = toml::from_str(
            &std::fs::read_to_string(root.join(member).join("Cargo.toml"))
                .with_context(|| format!("cannot read {member}/Cargo.toml"))?,
        )?;
        let package = manifest.get("package").context("no [package]")?;
        let name = package
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or(member)
            .to_owned();
        let description = package
            .get("description")
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let deps: Vec<String> = manifest
            .get("dependencies")
            .and_then(toml::Value::as_table)
            .map(|t| t.keys().cloned().collect())
            .unwrap_or_default();
        names.insert(name.clone());
        rows.push((member.clone(), name, description, deps));
    }
    let mut out =
        String::from("| Path | Crate | Internal dependencies | Description |\n| --- | --- | --- | --- |\n");
    for (member, name, description, deps) in rows {
        let internal: Vec<String> = deps
            .iter()
            .filter(|d| names.contains(*d))
            .map(|d| format!("`{d}`"))
            .collect();
        let internal = if internal.is_empty() {
            "none".into()
        } else {
            internal.join(", ")
        };
        let _ = writeln!(out, "| `{member}` | `{name}` | {internal} | {description} |");
    }
    Ok(out)
}

/// Every generated block, by name.
///
/// # Errors
/// When a generator fails.
pub fn blocks(root: &Path) -> Result<BTreeMap<String, String>> {
    Ok(BTreeMap::from([
        ("crates".to_owned(), crates_block(root)?),
        ("features".to_owned(), features_block(&root.join("features"))?),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> DocMap {
        toml::from_str(
            "[[link]]\npaths = [\"crates/infrastructure/**\"]\ndoc = \"docs/architecture.md\"\nsection = \"Layers\"\n",
        )
        .unwrap()
    }

    #[test]
    fn mapped_code_needs_its_document_or_a_reason() {
        let changed = vec!["crates/infrastructure/src/fs.rs".to_owned()];
        let problems = check_map(&map(), &changed, "Closes #9").unwrap();
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("Docs: unchanged, <reason>"), "{problems:?}");
        assert!(
            check_map(&map(), &changed, "Docs: unchanged, renames a private function")
                .unwrap()
                .is_empty()
        );
        assert!(
            !check_map(&map(), &changed, "Docs: unchanged, <reason>")
                .unwrap()
                .is_empty()
        );
        let with_doc = vec![changed[0].clone(), "docs/architecture.md".to_owned()];
        assert!(check_map(&map(), &with_doc, "").unwrap().is_empty());
        assert!(
            check_map(&map(), &["ui/src/core/x.ts".to_owned()], "")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn replaces_generated_blocks() {
        let blocks = BTreeMap::from([("crates".to_owned(), "| new |\n".to_owned())]);
        let text = "# Doc\n<!-- generated:crates -->\n| old |\n<!-- /generated:crates -->\nEnd\n";
        assert_eq!(
            apply(text, &blocks).unwrap(),
            "# Doc\n<!-- generated:crates -->\n| new |\n<!-- /generated:crates -->\nEnd\n"
        );
        assert!(apply("<!-- generated:x -->\n<!-- /generated:x -->", &blocks).is_err());
    }

    #[test]
    fn the_documentation_is_up_to_date() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let blocks = blocks(&root).unwrap();
        let text = std::fs::read_to_string(root.join("docs/architecture.md")).unwrap();
        assert_eq!(
            apply(&text, &blocks).unwrap(),
            text,
            "run `cargo xtask docs generate`"
        );
    }
}
