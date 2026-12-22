//! Steps of the `preview` epic, run on the application layer with the real
//! `StdFileStore` on a scratch folder and the real `ComrakRenderer`.
//!
//! - "Render a Markdown file on open" (issue #18).
//! - "Follow links in a document" (issue #22).
//! - "Render GitHub Flavored Markdown extensions" (issue #19).

// cucumber hands captured parameters over by value.
#![allow(clippy::needless_pass_by_value)]

use crate::world::AcceptanceWorld;
use acceptance_core::ScriptedPicker;
use cucumber::{given, then, when};
use mdflip_application::{FollowLink, FollowedLink, OpenDocument, RenderPreview};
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

/// Headings carry an `id` since #22, so only the tag name and the text are
/// checked.
#[then(expr = "I see a level 1 heading {string}")]
fn heading(world: &mut AcceptanceWorld, text: String) {
    let html = html(world);
    let start = html
        .find("<h1")
        .unwrap_or_else(|| panic!("no level 1 heading in {html:?}"));
    let heading = &html[start..];
    let body = &heading[heading.find('>').expect("the heading tag is closed") + 1..];
    assert!(
        body.starts_with(&format!("{text}</h1>")),
        "unexpected heading {heading:?}"
    );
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

// "Render GitHub Flavored Markdown extensions" (issue #19).

#[given(expr = "a file containing a pipe table with the columns {string} and {string}")]
fn file_with_table(world: &mut AcceptanceWorld, first: String, second: String) {
    let markdown = format!("| {first} | {second} |\n| --- | --- |\n| Ann | 7 |\n");
    fs::write(world.dir.path().join("document.md"), markdown).unwrap();
}

/// A task item is a list item that starts with a disabled checkbox.
#[then(expr = "I see a checked task {string}")]
fn checked_task(world: &mut AcceptanceWorld, text: String) {
    shows(
        world,
        &format!(r#"<li><input type="checkbox" checked="" disabled=""> {text}</li>"#),
    );
}

#[then(expr = "I see {string} struck through")]
fn struck_through(world: &mut AcceptanceWorld, text: String) {
    shows(world, &format!("<del>{text}</del>"));
}

#[then(expr = "I see a link to {string}")]
fn link_to(world: &mut AcceptanceWorld, url: String) {
    shows(
        world,
        &format!(r#"<a href="{url}" rel="noopener noreferrer">{url}</a>"#),
    );
}

#[then(expr = "I see a table with the headers {string} and {string}")]
fn table_headers(world: &mut AcceptanceWorld, first: String, second: String) {
    shows(
        world,
        &format!("<table>\n<thead>\n<tr>\n<th>{first}</th>\n<th>{second}</th>\n</tr>\n</thead>"),
    );
}

// "Follow links in a document" (issue #22), with a recording browser.

#[when(expr = "I click a link to {string}")]
fn click_link(world: &mut AcceptanceWorld, href: String) {
    let markdown = format!("# Links\n\n[the link]({href})\n");
    fs::write(world.dir.path().join("links.md"), markdown).unwrap();
    open_and_render(world, "links.md");
    assert!(
        html(world).contains(&format!(r#"href="{href}""#)),
        "the document has no link to {href}"
    );
    let current = world
        .files
        .session
        .current()
        .map(|document| document.path().to_path_buf());
    let followed = FollowLink::new(&StdFileStore, &world.preview.browser)
        .execute(current.as_deref(), &href)
        .map_err(|failure| failure.to_string())
        .map(|followed| match followed {
            FollowedLink::External { error: None } | FollowedLink::Ignored => {}
            FollowedLink::External { error: Some(error) } => panic!("{error}"),
            FollowedLink::Document(chosen) => {
                chosen.show(&mut world.files.session);
            }
        });
    world.preview.followed = Some(followed);
    world.preview.clicked = Some(href);
}

#[then("it opens in my default browser")]
fn opens_in_browser(world: &mut AcceptanceWorld) {
    assert_eq!(world.preview.followed, Some(Ok(())), "the link was not followed");
    let clicked = world.preview.clicked.clone().expect("a link was clicked");
    assert_eq!(world.preview.browser.opened(), [clicked]);
    let document = world.files.session.current().expect("a document is displayed");
    assert_eq!(document.file_name(), "links.md", "the displayed document stays");
}
