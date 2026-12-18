//! Runs every `@core` scenario of `features/` against the application layer.
//!
//! Undefined or skipped steps fail the run. A Cucumber JSON report is written
//! to `target/acceptance/core.json` for the acceptance gate
//! (`cargo xtask acceptance report`).

mod steps;
mod world;

use cucumber::{World as _, WriterExt as _, writer};
use std::path::Path;
use world::AcceptanceWorld;
use xtask::features::{Layer, scenario_layer};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let reports = root.join("target/acceptance");
    std::fs::create_dir_all(&reports).expect("cannot create target/acceptance");
    let report = std::fs::File::create(reports.join("core.json")).expect("cannot create core.json");

    AcceptanceWorld::cucumber()
        .with_writer(
            writer::Basic::stdout()
                .summarized()
                .tee::<AcceptanceWorld, _>(writer::Json::for_tee(report))
                .normalized(),
        )
        .fail_on_skipped()
        .filter_run_and_exit(root.join("features"), |feature, rule, scenario| {
            let rule_tags = rule.map_or(&[][..], |rule| rule.tags.as_slice());
            scenario_layer(&feature.tags, rule_tags, scenario) == Some(Layer::Core)
        })
        .await;
}
