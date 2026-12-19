//! Steps of the `files` epic, run on the application layer with the real
//! `StdFileStore` on a scratch folder and a scripted open dialog.
//!
//! - "Open a Markdown file from disk" (issue #9).

// cucumber hands captured parameters over by value.
#![allow(clippy::needless_pass_by_value)]

use crate::world::AcceptanceWorld;
use acceptance_core::ScriptedPicker;
use cucumber::{given, then, when};
use mdflip_application::OpenDocument;
use mdflip_infrastructure::StdFileStore;
use std::fs;

fn content_of(name: &str) -> String {
    format!("# {name}\n\nSome *Markdown* text.\n")
}

fn write_file(world: &AcceptanceWorld, name: &str) {
    fs::write(world.dir.path().join(name), content_of(name)).unwrap();
}

/// The user picks `name` in the open dialog.
fn open(world: &mut AcceptanceWorld, picker: ScriptedPicker) {
    let files = &mut world.files;
    files.outcome = Some(
        OpenDocument::new(&picker, &StdFileStore)
            .execute(&mut files.session)
            .map(|opened| opened.is_some())
            .map_err(|failure| failure.to_string()),
    );
    files.picker = Some(picker);
}

#[given(expr = "a file {string} exists on disk")]
fn file_exists(world: &mut AcceptanceWorld, name: String) {
    write_file(world, &name);
}

#[when(expr = "I open {string} through the open dialog")]
fn open_through_dialog(world: &mut AcceptanceWorld, name: String) {
    let picker = ScriptedPicker::choosing(world.dir.path().join(&name));
    open(world, picker);
}

#[when(expr = "I open {string}")]
fn open_file(world: &mut AcceptanceWorld, name: String) {
    let path = world.dir.path().join(&name);
    if !path.exists() {
        write_file(world, &name);
    }
    open(world, ScriptedPicker::choosing(path));
}

#[when("I start opening a file")]
fn start_opening(world: &mut AcceptanceWorld) {
    open(world, ScriptedPicker::cancelling());
}

#[then("its content is displayed")]
fn content_displayed(world: &mut AcceptanceWorld) {
    let files = &world.files;
    assert_eq!(files.outcome, Some(Ok(true)), "the file was not opened");
    let document = files.session.current().expect("a document is displayed");
    let name = document.file_name();
    assert_eq!(document.content(), content_of(&name));
}

#[then(expr = "the dialog lists files with the extensions {string} and {string}")]
fn dialog_lists(world: &mut AcceptanceWorld, first: String, second: String) {
    let picker = world.files.picker.as_ref().expect("the dialog was opened");
    let filters = picker.filters_shown();
    assert_eq!(filters.len(), 1, "the dialog was opened once");
    let extensions: Vec<String> = filters[0]
        .extensions
        .iter()
        .map(|ext| format!(".{ext}"))
        .collect();
    assert_eq!(extensions, [first, second]);
}

#[then(expr = "the window title contains {string}")]
fn window_title_contains(world: &mut AcceptanceWorld, text: String) {
    let title = world.files.session.window_title();
    assert!(
        title.contains(&text),
        "window title {title:?} does not contain {text:?}"
    );
}
