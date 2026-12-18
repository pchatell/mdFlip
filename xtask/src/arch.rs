//! Dependency rules of the clean architecture: dependencies only point inwards.

use anyhow::{Context, Result};
use std::path::Path;

/// Internal crates each layer may depend on. A layer not listed is free.
pub const RULES: &[(&str, &[&str])] = &[
    ("crates/domain", &[]),
    ("crates/application", &["mdflip-domain"]),
    ("crates/infrastructure", &["mdflip-domain", "mdflip-application"]),
    // The composition root wires every layer.
    (
        "app",
        &["mdflip-domain", "mdflip-application", "mdflip-infrastructure"],
    ),
];

/// Crates that `crates/domain` may use from crates.io (none: std only).
pub const DOMAIN_EXTERNAL_ALLOWED: &[&str] = &[];

/// Problems found in the layers' `Cargo.toml`. Empty when the rules hold.
///
/// # Errors
/// When a manifest cannot be read or parsed.
pub fn check(root: &Path) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for (dir, allowed) in RULES {
        let path = root.join(dir).join("Cargo.toml");
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
        let manifest: toml::Table =
            toml::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
        let Some(dependencies) = manifest.get("dependencies").and_then(toml::Value::as_table) else {
            continue;
        };
        for name in dependencies.keys() {
            let internal = name.starts_with("mdflip-") && name != "mdflip";
            let ok = if internal {
                allowed.contains(&name.as_str())
            } else {
                *dir != "crates/domain" || DOMAIN_EXTERNAL_ALLOWED.contains(&name.as_str())
            };
            if !ok {
                problems.push(format!("{dir} must not depend on {name}"));
            }
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_workspace_follows_the_rules() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        assert_eq!(super::check(&root).unwrap(), Vec::<String>::new());
    }
}
