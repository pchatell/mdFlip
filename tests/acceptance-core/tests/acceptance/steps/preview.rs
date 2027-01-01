//! Steps of the `preview` epic, run on the application layer with the real
//! `StdFileStore` on a scratch folder and the real `ComrakRenderer`.
//!
//! - "Render a Markdown file on open" (issue #18).
//! - "Follow links in a document" (issue #22), and a link to another
//!   document opened in a new tab (issue #91).
//! - "Render GitHub Flavored Markdown extensions" (issue #19).
//! - "Display images with relative paths" (issue #21), with the real
//!   `StdImageStore`.
//! - "Highlight code blocks in preview" (issue #20).

// cucumber hands captured parameters over by value.
#![allow(clippy::needless_pass_by_value)]

use crate::world::AcceptanceWorld;
use acceptance_core::ScriptedPicker;
use cucumber::{given, then, when};
use mdflip_application::{FollowLink, FollowedLink, OpenDocument, RenderPreview};
use mdflip_domain::data_url;
use mdflip_infrastructure::{ComrakRenderer, StdFileStore, StdImageStore};
use std::fs;
use std::path::Path;

/// Opens `name` as the app does: read through the dialog, render, show.
fn open_and_render(world: &mut AcceptanceWorld, name: &str) {
    let picker = ScriptedPicker::choosing(world.dir.path().join(name));
    let opened = OpenDocument::new(&picker, &StdFileStore)
        .choose_and_read()
        .map(|chosen| {
            let chosen = chosen.expect("the dialog was not cancelled");
            let html = RenderPreview::new(&ComrakRenderer, &StdImageStore).execute(chosen.document());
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

/// `Given "notes.md" is open` (issue #91): the file, holding a link to
/// "other.md", opened through the dialog.
#[given(expr = "{string} is open")]
fn is_open(world: &mut AcceptanceWorld, name: String) {
    let title = name.trim_end_matches(".md");
    let markdown = format!("# {title}\n\nSee [the other document](other.md).\n");
    fs::write(world.dir.path().join(&name), markdown).unwrap();
    open_and_render(world, &name);
}

/// The link is clicked in the document displayed, as the app does it: the
/// backend follows it from the document's tab id. With no document open
/// yet, a document "links.md" holding the link is opened first. A Markdown
/// target whose name starts with "missing" is not on disk; any other one is.
#[when(expr = "I click a link to {string}")]
fn click_link(world: &mut AcceptanceWorld, href: String) {
    if world.files.session.current().is_none() {
        let markdown = format!("# Links\n\n[the link]({href})\n");
        fs::write(world.dir.path().join("links.md"), markdown).unwrap();
        open_and_render(world, "links.md");
    }
    let has_link = |html: &str| html.contains(&format!(r#"href="{href}""#));
    assert!(has_link(html(world)), "the document has no link to {href}");
    let target = world.dir.path().join(&href);
    let is_markdown = Path::new(&href)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
    if is_markdown && !href.starts_with("missing") && !target.exists() {
        fs::write(
            &target,
            format!("# {}\n\nThe linked document.\n", href.trim_end_matches(".md")),
        )
        .unwrap();
    }
    let session = &world.files.session;
    let source = session.current_id().expect("a document is displayed");
    world.preview.source = Some((source, session.documents().count()));
    let source_path = session
        .document(source)
        .map(|document| document.path().to_path_buf());
    let followed = FollowLink::new(&StdFileStore, &world.preview.browser)
        .execute(source_path.as_deref(), &href)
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

#[then(expr = "{string} opens in a new tab")]
fn opens_in_new_tab(world: &mut AcceptanceWorld, name: String) {
    assert_eq!(world.preview.followed, Some(Ok(())), "the link was not followed");
    let (source, tabs_before) = world.preview.source.expect("a link was clicked");
    let session = &world.files.session;
    let displayed = session.current_id().expect("a document is displayed");
    assert_ne!(displayed, source, "the link opened in the tab it was clicked in");
    let document = session.document(displayed).expect("the new tab holds a document");
    assert_eq!(document.file_name(), name);
    assert!(document.content().contains("The linked document."));
    assert!(session.document(source).is_some(), "the source tab was closed");
    assert_eq!(session.documents().count(), tabs_before + 1, "not one new tab");
    assert_eq!(session.window_title(), format!("{name} - MdFlip"));
}

// "Display images with relative paths" (issue #21). The document is opened
// by the shared step "I open {string}"; the steps below render what it shows.

/// A 1×1 PNG.
const LOGO_PNG: [u8; 67] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00,
    0x00, 0x00, 0x0a, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01,
    0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

const IMAGE_ALT: &str = "The logo";

/// Writes `name`, creating its folders.
fn write_in_dir(world: &AcceptanceWorld, name: &str, bytes: &[u8]) {
    let path = world.dir.path().join(name);
    fs::create_dir_all(path.parent().expect("a file in the scratch folder")).unwrap();
    fs::write(path, bytes).unwrap();
}

#[given(expr = "{string} references {string}")]
fn references(world: &mut AcceptanceWorld, document: String, src: String) {
    let markdown = format!("# Guide\n\nIntro text.\n\n![{IMAGE_ALT}]({src})\n\nOutro text.\n");
    write_in_dir(world, &document, markdown.as_bytes());
    world.preview.image_src = Some(src);
}

#[given(expr = "{string} references {string} which does not exist")]
fn references_missing(world: &mut AcceptanceWorld, document: String, src: String) {
    references(world, document, src);
    let missing = world
        .dir
        .path()
        .join(world.preview.image_src.as_deref().unwrap_or_default());
    assert!(!missing.exists(), "{} exists", missing.display());
}

#[given(expr = "{string} exists")]
fn image_exists(world: &mut AcceptanceWorld, name: String) {
    write_in_dir(world, &name, &LOGO_PNG);
    world.preview.image_bytes = Some(LOGO_PNG.to_vec());
}

/// The preview of the document displayed, as the app renders it on open.
fn displayed_preview(world: &AcceptanceWorld) -> String {
    let document = world.files.session.current().expect("a document is displayed");
    RenderPreview::new(&ComrakRenderer, &StdImageStore)
        .execute(document)
        .into_string()
}

#[then("the image is displayed")]
fn image_displayed(world: &mut AcceptanceWorld) {
    let html = displayed_preview(world);
    let src = world
        .preview
        .image_src
        .as_deref()
        .expect("an image is referenced");
    let expected = match &world.preview.image_bytes {
        // A local image reaches the webview inlined, as the file holds it.
        Some(bytes) => data_url("image/png", bytes),
        None => src.to_owned(),
    };
    let image = format!("<img src=\"{expected}\" alt=\"{IMAGE_ALT}\">");
    assert!(html.contains(&image), "{image:?} not found in {html:?}");
    assert!(!html.contains("image-placeholder"), "a placeholder in {html:?}");
}

#[then("a placeholder shows the alt text of the image")]
fn placeholder_shown(world: &mut AcceptanceWorld) {
    let html = displayed_preview(world);
    let placeholder = format!("<span class=\"image-placeholder\">{IMAGE_ALT}</span>");
    assert!(
        html.contains(&placeholder),
        "{placeholder:?} not found in {html:?}"
    );
    assert!(!html.contains("<img"), "an image is left in {html:?}");
}

#[then("the rest of the document is rendered")]
fn rest_rendered(world: &mut AcceptanceWorld) {
    let html = displayed_preview(world);
    for fragment in [
        "<h1 id=\"user-content-guide\">Guide</h1>",
        "<p>Intro text.</p>",
        "<p>Outro text.</p>",
    ] {
        assert!(html.contains(fragment), "{fragment:?} not found in {html:?}");
    }
}

// "Highlight code blocks in preview" (issue #20).

/// The code of the fenced block of the sample file.
const SAMPLE_CODE: &str = "fn main() {\n    let greeting = \"<hello>\";\n    println!(\"{greeting}\");\n}\n";

#[given(expr = "a file with a fenced code block tagged {string}")]
fn file_with_tagged_block(world: &mut AcceptanceWorld, lang: String) {
    let markdown = format!("# Code\n\n```{lang}\n{SAMPLE_CODE}```\n");
    fs::write(world.dir.path().join("document.md"), markdown).unwrap();
}

/// The block keeps its language class, its tokens are `hl-` spans (the
/// keyword `fn` and the string each in their own), the text is escaped,
/// and no inline style is written: the CSP would block it.
#[then("the code is syntax highlighted")]
fn syntax_highlighted(world: &mut AcceptanceWorld) {
    let html = html(world);
    let start = html
        .find("<pre><code class=\"language-rust\">")
        .unwrap_or_else(|| panic!("no rust code block in {html:?}"));
    let block = &html[start..];
    let block = &block[..block.find("</code></pre>").expect("the block is closed")];
    let keyword = token_span(block, "fn");
    assert!(
        keyword.contains("hl-storage"),
        "`fn` is not a keyword: {keyword:?}"
    );
    let string = token_span(block, "&lt;hello&gt;");
    assert!(
        string.contains("hl-string"),
        "the literal is not a string: {string:?}"
    );
    assert!(!html.contains("style="), "an inline style in {html:?}");
    let text: String = strip_tags(block);
    assert_eq!(text, SAMPLE_CODE.replace('<', "&lt;").replace('>', "&gt;"));
}

/// The opening tag of the innermost `hl-` span right before `token`.
fn token_span<'h>(block: &'h str, token: &str) -> &'h str {
    let at = block
        .find(token)
        .unwrap_or_else(|| panic!("{token:?} not found in {block:?}"));
    let open = block[..at]
        .rfind("<span class=\"hl-")
        .unwrap_or_else(|| panic!("{token:?} is in no highlighted span: {block:?}"));
    &block[open..at]
}

/// The text of an HTML fragment, its tags removed.
fn strip_tags(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => text.push(c),
            _ => {}
        }
    }
    text
}
