//! Steps of the `preview` epic, run on the application layer with the real
//! `StdFileStore` on a scratch folder and the real `ComrakRenderer`.
//!
//! - "Render a Markdown file on open" (issue #18).

// cucumber hands captured parameters over by value.
#![allow(clippy::needless_pass_by_value)]

use crate::world::AcceptanceWorld;
use acceptance_core::ScriptedPicker;
use cucumber::{given, then, when};
use mdflip_application::{OpenDocument, RenderPreview};
use mdflip_infrastructure::{ComrakRenderer, StdFileStore};
use std::fs;

/// Opens `name` as the app does: read through the dialog, render, show.
fn open_and_render(world: &mut AcceptanceWorld, name: &str) {
    let picker = ScriptedPicker::choosing(world.dir.path().join(name));
    let opened = OpenDocument::new(&picker, &StdFileStore)
        .choose_and_read()
        .map(|chosen| {
            let chosen = chosen.expect("the dialog was not cancelled");
            let html = RenderPreview::new(&ComrakRenderer).execute(chosen.document());
            chosen.show(&mut world.files.session);
            html.into_string()
        })
        .map_err(|failure| failure.to_string());
    world.preview.html = Some(opened);
}

/// The HTML shown after the last open.
fn html(world: &AcceptanceWorld) -> &str {
    match world.preview.html.as_ref().expect("a file was opened") {
        Ok(html) => html,
        Err(failure) => panic!("the file was not opened: {failure}"),
    }
}

#[given(expr = "a file containing {string}")]
fn file_containing(world: &mut AcceptanceWorld, markdown: String) {
    fs::write(world.dir.path().join("document.md"), markdown).unwrap();
}

#[when("I open it")]
fn open_it(world: &mut AcceptanceWorld) {
    open_and_render(world, "document.md");
}

#[when("I open an empty file")]
fn open_empty(world: &mut AcceptanceWorld) {
    fs::write(world.dir.path().join("empty.md"), "").unwrap();
    open_and_render(world, "empty.md");
}

#[then("I see an empty page without an error")]
fn empty_page(world: &mut AcceptanceWorld) {
    assert_eq!(html(world), "", "the page is not empty");
    let document = world.files.session.current().expect("the file is displayed");
    assert_eq!(document.file_name(), "empty.md");
}

/// Asserts the HTML holds `fragment`.
fn shows(world: &AcceptanceWorld, fragment: &str) {
    let html = html(world);
    assert!(html.contains(fragment), "{fragment:?} not found in {html:?}");
}

#[then(expr = "I see a level 1 heading {string}")]
fn heading(world: &mut AcceptanceWorld, text: String) {
    shows(world, &format!("<h1>{text}</h1>"));
}

#[then(expr = "I see {string} in italics")]
fn italics(world: &mut AcceptanceWorld, text: String) {
    shows(world, &format!("<em>{text}</em>"));
}

#[then(expr = "I see {string} in bold")]
fn bold(world: &mut AcceptanceWorld, text: String) {
    shows(world, &format!("<strong>{text}</strong>"));
}

#[then(expr = "I see a bulleted list with {string}")]
fn bulleted_list(world: &mut AcceptanceWorld, text: String) {
    shows(world, &format!("<ul>\n<li>{text}</li>\n</ul>"));
}

#[then(expr = "I see a block quote {string}")]
fn block_quote(world: &mut AcceptanceWorld, text: String) {
    shows(world, &format!("<blockquote>\n<p>{text}</p>\n</blockquote>"));
}

#[then(expr = "I see a link {string}")]
fn link(world: &mut AcceptanceWorld, text: String) {
    let html = html(world);
    let start = html.find("<a ").unwrap_or_else(|| panic!("no link in {html:?}"));
    let anchor = &html[start..];
    let anchor = &anchor[..anchor.find("</a>").expect("the link is closed") + "</a>".len()];
    assert!(
        anchor.contains(r#"href="https://a.b""#),
        "unexpected link {anchor:?}"
    );
    assert!(
        anchor.ends_with(&format!(">{text}</a>")),
        "unexpected link {anchor:?}"
    );
}

#[then("no script runs")]
fn no_script(world: &mut AcceptanceWorld) {
    let html = html(world).to_ascii_lowercase();
    assert!(!html.contains("<script"), "a script element is left in {html:?}");
    assert!(!html.contains("alert(1)"), "the script text is left in {html:?}");
}
