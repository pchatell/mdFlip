//! The Markdown renderer: `comrak` for standard Markdown, then `ammonia` to remove
//! anything that could run in the webview (ADR 0002, ADR 0009, ADR 0010).

use comrak::adapters::{HeadingAdapter, HeadingMeta};
use comrak::{Anchorizer, Options, options::Plugins};
use mdflip_application::{MarkdownRenderer, RenderedHtml};
use std::fmt;
use std::sync::{LazyLock, Mutex, PoisonError};

/// Prefix of every `id` in the preview, so that a heading named `location`
/// cannot shadow `window.location` (DOM clobbering). A link to `#install`
/// leads to the heading `id="user-content-install"`.
pub const HEADING_ID_PREFIX: &str = "user-content-";

/// The sanitizer: `ammonia`'s defaults, plus `id` on headings, always
/// prefixed with [`HEADING_ID_PREFIX`].
static SANITIZER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::default();
    for heading in ["h1", "h2", "h3", "h4", "h5", "h6"] {
        builder.add_tag_attributes(heading, ["id"]);
    }
    builder.id_prefix(Some(HEADING_ID_PREFIX));
    builder
});

/// Renders standard Markdown with `comrak` and sanitizes the result with `ammonia`.
///
/// GitHub extensions and code highlighting are off: their stories enable
/// them. Raw HTML in the Markdown is dropped by `comrak` already, and
/// `ammonia` removes scripts, event attributes and `javascript:` links
/// from whatever comes out, as a second barrier.
///
/// Each heading gets the GitHub-style `id` of its text (`Install` gives
/// `user-content-install`), so that anchor links have a target.
#[derive(Debug, Default, Clone, Copy)]
pub struct ComrakRenderer;

impl MarkdownRenderer for ComrakRenderer {
    fn render(&self, markdown: &str) -> RenderedHtml {
        let headings = HeadingIds::default();
        let mut plugins = Plugins::default();
        plugins.render.heading_adapter = Some(&headings);
        let html = comrak::markdown_to_html_with_plugins(markdown, &Options::default(), &plugins);
        RenderedHtml::new(SANITIZER.clean(&html).to_string())
    }
}

/// Writes `<hN id="user-content-<slug>">`, the slugs unique within one
/// document (`intro`, `intro-1`…). Unlike `comrak`'s `header_id_prefix`, it
/// adds no empty anchor link inside the heading.
#[derive(Default)]
struct HeadingIds(Mutex<Anchorizer>);

impl HeadingAdapter for HeadingIds {
    fn enter(&self, output: &mut dyn fmt::Write, heading: &HeadingMeta) -> fmt::Result {
        let slug = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .anchorize(&heading.content);
        write!(output, "<h{} id=\"{HEADING_ID_PREFIX}", heading.level)?;
        for c in slug.chars() {
            match c {
                '&' => output.write_str("&amp;")?,
                '"' => output.write_str("&quot;")?,
                '<' => output.write_str("&lt;")?,
                '>' => output.write_str("&gt;")?,
                c => output.write_char(c)?,
            }
        }
        output.write_str("\">")
    }

    fn exit(&self, output: &mut dyn fmt::Write, heading: &HeadingMeta) -> fmt::Result {
        writeln!(output, "</h{}>", heading.level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(markdown: &str) -> String {
        ComrakRenderer.render(markdown).into_string()
    }

    #[test]
    fn renders_the_commonmark_elements() {
        for (markdown, html) in [
            ("# Title", "<h1 id=\"user-content-title\">Title</h1>\n"),
            ("*word*", "<p><em>word</em></p>\n"),
            ("**word**", "<p><strong>word</strong></p>\n"),
            ("- item", "<ul>\n<li>item</li>\n</ul>\n"),
            ("> quote", "<blockquote>\n<p>quote</p>\n</blockquote>\n"),
            ("`code`", "<p><code>code</code></p>\n"),
        ] {
            assert_eq!(render(markdown), html, "rendering {markdown:?}");
        }
    }

    #[test]
    fn a_link_keeps_its_target_and_opens_nothing_else() {
        assert_eq!(
            render("[site](https://a.b)"),
            "<p><a href=\"https://a.b\" rel=\"noopener noreferrer\">site</a></p>\n"
        );
    }

    #[test]
    fn a_heading_gets_a_prefixed_id_from_its_text() {
        assert_eq!(
            render("# Install\n\n## Install\n\n### *Getting* started, now!\n"),
            concat!(
                "<h1 id=\"user-content-install\">Install</h1>\n",
                "<h2 id=\"user-content-install-1\">Install</h2>\n",
                "<h3 id=\"user-content-getting-started-now\"><em>Getting</em> started, now!</h3>\n",
            )
        );
        assert_eq!(
            render("Title\n=====\n\n#### Café\n"),
            "<h1 id=\"user-content-title\">Title</h1>\n<h4 id=\"user-content-café\">Café</h4>\n"
        );
    }

    #[test]
    fn a_heading_id_cannot_break_out_of_its_attribute() {
        let html = render("# a \"onclick=\"alert(1) <b>&amp;\n");
        let tag = &html[..=html.find('>').expect("an opening tag")];
        assert_eq!(tag, "<h1 id=\"user-content-a-onclickalert1-\">", "{html:?}");
    }

    #[test]
    fn ids_are_kept_on_headings_only_and_always_prefixed() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        assert_eq!(
            clean("<h2 id=\"location\">x</h2>"),
            "<h2 id=\"user-content-location\">x</h2>"
        );
        assert_eq!(clean("<p id=\"location\">x</p>"), "<p>x</p>");
        assert_eq!(
            clean("<a id=\"cookie\" href=\"#a\">x</a>"),
            "<a href=\"#a\" rel=\"noopener noreferrer\">x</a>"
        );
    }

    #[test]
    fn each_render_starts_its_ids_afresh() {
        assert_eq!(render("# A"), render("# A"));
    }

    #[test]
    fn an_empty_text_gives_empty_html() {
        assert_eq!(render(""), "");
        assert_eq!(render("\n\n"), "");
    }

    #[test]
    fn github_extensions_are_off() {
        assert_eq!(render("~~gone~~"), "<p>~~gone~~</p>\n");
    }

    #[test]
    fn no_script_survives() {
        for markdown in [
            "<script>alert(1)</script>",
            "text <script>alert(1)</script>",
            "<img src=x onerror=alert(1)>",
            "[click](javascript:alert(1))",
            "<a href=\"javascript:alert(1)\">click</a>",
        ] {
            let html = render(markdown).to_ascii_lowercase();
            assert!(!html.contains("<script"), "{markdown:?} gave {html:?}");
            assert!(!html.contains("onerror"), "{markdown:?} gave {html:?}");
            assert!(!html.contains("javascript:"), "{markdown:?} gave {html:?}");
        }
    }
}
