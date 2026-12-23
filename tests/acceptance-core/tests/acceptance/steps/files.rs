//! Steps of the `files` epic, run on the application layer with the real
//! `StdFileStore` on a scratch folder and a scripted open dialog.
//!
//! - "Open a Markdown file from disk" (issue #9).
//! - "Reopen a recent file" (issue #16).
//! - "Open a Markdown file from the system" (issue #12): the launch
//!   arguments the system passes.

// cucumber hands captured parameters over by value.
#![allow(clippy::needless_pass_by_value)]

use crate::world::AcceptanceWorld;
use acceptance_core::ScriptedPicker;
use cucumber::{given, then, when};
use mdflip_application::{ListRecentFiles, OpenDocument, OpenFromLaunch, RecordRecentFile};
use mdflip_domain::file_name;
use mdflip_infrastructure::{JsonSettingsStore, StdFileStore};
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

// "Reopen a recent file" (issue #16), with the real `JsonSettingsStore` in
// the scratch folder.

/// The settings file of the scenario, in its scratch folder.
fn settings(world: &AcceptanceWorld) -> JsonSettingsStore {
    JsonSettingsStore::new(world.dir.path().join("config").join("settings.json"))
}

/// Opens `name` through the dialog as the app does: read, show, then record
/// it in the recent files.
fn open_and_record(world: &mut AcceptanceWorld, name: &str) {
    write_file(world, name);
    let path = world.dir.path().join(name);
    let picker = ScriptedPicker::choosing(&path);
    let chosen = OpenDocument::new(&picker, &StdFileStore)
        .choose_and_read()
        .expect("the file is readable")
        .expect("the dialog was not cancelled");
    let shown = chosen
        .show(&mut world.files.session)
        .document
        .path()
        .to_path_buf();
    RecordRecentFile::new(&settings(world))
        .execute(&shown)
        .expect("the recent files are saved");
    world.files.opened.push(name.to_owned());
}

#[given(expr = "I have opened {string} then {string}")]
fn opened_two(world: &mut AcceptanceWorld, first: String, second: String) {
    open_and_record(world, &first);
    open_and_record(world, &second);
}

#[given(expr = "I have opened {int} different files")]
fn opened_many(world: &mut AcceptanceWorld, count: usize) {
    for n in 1..=count {
        open_and_record(world, &format!("file-{n:02}.md"));
    }
}

#[when("I view the recent files")]
fn view_recent(world: &mut AcceptanceWorld) {
    let listed = ListRecentFiles::new(&settings(world)).execute();
    world.files.recent = Some(listed.iter().map(|path| file_name(path)).collect());
}

fn recent(world: &AcceptanceWorld) -> &[String] {
    world
        .files
        .recent
        .as_deref()
        .expect("the recent files were viewed")
}

#[then(expr = "{string} is listed before {string}")]
fn listed_before(world: &mut AcceptanceWorld, newer: String, older: String) {
    let recent = recent(world);
    let position = |name: &str| {
        recent
            .iter()
            .position(|listed| listed == name)
            .unwrap_or_else(|| panic!("{name} is not in the recent files {recent:?}"))
    };
    assert!(
        position(&newer) < position(&older),
        "{newer} is not listed before {older}: {recent:?}"
    );
}

#[then(expr = "I see the {int} most recent ones")]
fn most_recent(world: &mut AcceptanceWorld, count: usize) {
    let expected: Vec<String> = world.files.opened.iter().rev().take(count).cloned().collect();
    assert_eq!(expected.len(), count, "fewer files were opened");
    assert_eq!(recent(world), expected);
}

// "Open a Markdown file from the system" (issue #12). "Open with" and a
// double-click launch MdFlip with the absolute path of the file, from a
// working directory of the system's choosing.

#[when(expr = "I open {string} with MdFlip from my file explorer")]
fn open_with(world: &mut AcceptanceWorld, name: String) {
    write_file(world, &name);
    let path = world.dir.path().join(&name);
    let elsewhere = world.dir.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    let files = &mut world.files;
    files.outcome = Some(
        OpenFromLaunch::new(&StdFileStore)
            .execute([path.as_os_str()], &elsewhere)
            .expect("the launch names a Markdown file")
            .map(|chosen| chosen.show(&mut files.session).new_tab)
            .map_err(|failure| failure.to_string()),
    );
}

#[then(expr = "MdFlip opens {string} and displays its content")]
fn launch_displays(world: &mut AcceptanceWorld, name: String) {
    let files = &world.files;
    assert_eq!(files.outcome, Some(Ok(true)), "the file was not opened in a tab");
    let document = files.session.current().expect("a document is displayed");
    assert_eq!(document.file_name(), name);
    assert_eq!(document.content(), content_of(&name));
    assert_eq!(files.session.window_title(), format!("{name} - MdFlip"));
}
