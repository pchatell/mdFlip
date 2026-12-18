//! MdFlip project tooling, run with `cargo xtask <command>`.
//!
//! - `features`: keeps `features/*.feature` in step with the Gherkin of the GitHub issues.
//! - `acceptance`: the 100 % acceptance gate over the test runners' Cucumber JSON reports.
//! - `arch`: dependency rules between the clean architecture crates.

pub mod acceptance;
pub mod arch;
pub mod features;
pub mod github;
