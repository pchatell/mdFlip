//! MdFlip project tooling, run with `cargo xtask <command>`.
//!
//! - `features`: keeps `features/*.feature` in step with the Gherkin of the GitHub issues.
//! - `acceptance`: the 100 % acceptance gate over the test runners' Cucumber JSON reports.
//! - `arch`: dependency rules between the clean architecture crates.
//! - `next`, `risk`, `trace`, `docs`, `digest`: the automated development harness (`docs/harness.md`).

pub mod acceptance;
pub mod arch;
pub mod digest;
pub mod docs;
pub mod features;
pub mod git;
pub mod github;
pub mod next;
pub mod risk;
pub mod trace;
