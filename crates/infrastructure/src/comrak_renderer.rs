//! The Markdown renderer: `comrak` for standard Markdown, then `ammonia` to remove
//! anything that could run in the webview (ADR 0002, ADR 0009, ADR 0010,
//! ADR 0012, ADR 0013).

use comrak::adapters::{HeadingAdapter, HeadingMeta};
use comrak::html::{ChildRendering, format_node_default};
use comrak::nodes::{AstNode, NodeValue};
use comrak::{Anchorizer, Arena, Options, create_formatter, options::Plugins};
use mdflip_application::{MarkdownRenderer, PreviewImage, RenderedHtml};
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::{self, Write as _};
use std::sync::{LazyLock, Mutex, PoisonError};

/// Prefix of every `id` in the preview, so that a heading named `location`
/// cannot shadow `window.location` (DOM clobbering). A link to `#install`
/// leads to the heading `id="user-content-install"`.
pub const HEADING_ID_PREFIX: &str = "user-content-";

/// Class of the element that stands for an image the preview cannot show.
pub const IMAGE_PLACEHOLDER_CLASS: &str = "image-placeholder";

/// The sanitizer: `ammonia`'s defaults, plus `id` on headings, always
/// prefixed with [`HEADING_ID_PREFIX`], the image placeholder class on
/// `span`, `data:image/...` URLs on `img src` only (ADR 0012), and the inert
/// task checkbox: an `<input>` that keeps only `checked`, and is always
/// `type="checkbox"` and `disabled` whatever it came with (ADR 0013).
static SANITIZER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::default();
    for heading in ["h1", "h2", "h3", "h4", "h5", "h6"] {
        builder.add_tag_attributes(heading, ["id"]);
    }
    builder.id_prefix(Some(HEADING_ID_PREFIX));
    builder.add_allowed_classes("span", [IMAGE_PLACEHOLDER_CLASS]);
    builder.add_url_schemes(["data"]);
    builder.attribute_filter(only_images_hold_data);
    builder
        .add_tags(["input"])
        .add_tag_attributes("input", ["checked"])
        .add_tag_attribute_values("input", "type", ["checkbox"])
        .set_tag_attribute_value("input", "type", "checkbox")
        .set_tag_attribute_value("input", "disabled", "");
    builder
});

/// The `comrak` options: `CommonMark` plus the GitHub extensions of #19
/// (tables, task lists, strikethrough, autolinks). Footnotes, shortcodes and
/// the other extensions stay off; raw HTML stays dropped (`unsafe` off).
static OPTIONS: LazyLock<Options<'static>> = LazyLock::new(|| {
    let mut options = Options::default();
    options.extension.table = true;
    options.extension.tasklist = true;
    options.extension.strikethrough = true;
    options.extension.autolink = true;
    options
});

/// Keeps a `data:` URL only as the `src` of an `img`, and only for an
/// image type. `ammonia` has already checked the scheme of every URL
/// attribute when it calls this.
fn only_images_hold_data<'u>(element: &str, attribute: &str, value: &'u str) -> Option<Cow<'u, str>> {
    let lowered = value.trim_start().get(..11).unwrap_or(value).to_ascii_lowercase();
    if !lowered.starts_with("data:") {
        return Some(Cow::Borrowed(value));
    }
    let image = element == "img" && attribute == "src" && lowered.starts_with("data:image/");
    image.then_some(Cow::Borrowed(value))
}

/// Renders standard Markdown with `comrak` and sanitizes the result with `ammonia`.
///
/// Tables, task lists, strikethrough and autolinks are on; footnotes,
/// shortcodes and code highlighting are off. Raw HTML in the Markdown is dropped by `comrak` already, and
/// `ammonia` removes scripts, event attributes and `javascript:` links
/// from whatever comes out, as a second barrier.
///
/// Each heading gets the GitHub-style `id` of its text (`Install` gives
/// `user-content-install`), so that anchor links have a target.
///
/// Each image is written as the caller says: kept, with its `src` replaced
/// by a `data:` URL, or replaced by `<span class="image-placeholder">`
/// holding its alt text.
#[derive(Debug, Default, Clone, Copy)]
pub struct ComrakRenderer;

impl MarkdownRenderer for ComrakRenderer {
    fn render(&self, markdown: &str, images: &dyn Fn(&str) -> PreviewImage) -> RenderedHtml {
        let arena = Arena::new();
        let root = comrak::parse_document(&arena, markdown, &OPTIONS);
        let mut shown = HashMap::new();
        for node in root.descendants() {
            if let NodeValue::Image(ref link) = node.data().value {
                shown.insert(node_key(node), images(&link.url));
            }
        }
        let headings = HeadingIds::default();
        let mut plugins = Plugins::default();
        plugins.render.heading_adapter = Some(&headings);
        let mut html = String::new();
        // Writing to a `String` cannot fail.
        let _ = ImageFormatter::format_document_with_plugins(root, &OPTIONS, &mut html, &plugins, shown);
        RenderedHtml::new(SANITIZER.clean(&html).to_string())
    }
}

/// Identifies an image node of the document being rendered.
fn node_key(node: &AstNode<'_>) -> usize {
    std::ptr::from_ref(node).addr()
}

create_formatter!(ImageFormatter<HashMap<usize, PreviewImage>>, {
    NodeValue::Image(..) => |context, node, entering| {
        let key = node_key(node);
        if entering {
            // Take the data URL out, so that it is not copied; the exit only
            // needs to know how the image was shown.
            let shown = context.user.remove(&key).unwrap_or(PreviewImage::Placeholder);
            let rendering = match &shown {
                PreviewImage::Remote => format_node_default(context, node, entering)?,
                PreviewImage::Inline(url) => {
                    context.write_str("<img src=\"")?;
                    context.escape_href(url)?;
                    context.write_str("\" alt=\"")?;
                    ChildRendering::Plain
                }
                PreviewImage::Placeholder => {
                    write!(context, "<span class=\"{IMAGE_PLACEHOLDER_CLASS}\">")?;
                    ChildRendering::Plain
                }
            };
            let exit = match shown {
                PreviewImage::Inline(_) => PreviewImage::Inline(String::new()),
                other => other,
            };
            context.user.insert(key, exit);
            return Ok(rendering);
        }
        match context.user.get(&key) {
            Some(PreviewImage::Remote | PreviewImage::Inline(_)) => {
                return format_node_default(context, node, entering);
            }
            _ => context.write_str("</span>")?,
        }
    },
});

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
        render_with(markdown, |_| PreviewImage::Remote)
    }

    fn render_with(markdown: &str, images: impl Fn(&str) -> PreviewImage) -> String {
        ComrakRenderer.render(markdown, &images).into_string()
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
    fn renders_the_github_extensions() {
        for (markdown, html) in [
            (
                "- [x] done",
                "<ul>\n<li><input type=\"checkbox\" checked=\"\" disabled=\"\"> done</li>\n</ul>\n",
            ),
            (
                "- [ ] todo",
                "<ul>\n<li><input type=\"checkbox\" disabled=\"\"> todo</li>\n</ul>\n",
            ),
            ("~~old~~", "<p><del>old</del></p>\n"),
            (
                "https://example.com",
                "<p><a href=\"https://example.com\" rel=\"noopener noreferrer\">https://example.com</a></p>\n",
            ),
        ] {
            assert_eq!(render(markdown), html, "rendering {markdown:?}");
        }
    }

    #[test]
    fn renders_a_pipe_table_with_its_alignment() {
        assert_eq!(
            render("| Name | Age |\n| :--- | ---: |\n| Ann | 7 |\n"),
            concat!(
                "<table>\n<thead>\n<tr>\n",
                "<th align=\"left\">Name</th>\n<th align=\"right\">Age</th>\n",
                "</tr>\n</thead>\n<tbody>\n<tr>\n",
                "<td align=\"left\">Ann</td>\n<td align=\"right\">7</td>\n",
                "</tr>\n</tbody>\n</table>\n",
            )
        );
    }

    #[test]
    fn footnotes_and_shortcodes_stay_off() {
        let footnote = render("Text[^1]\n\n[^1]: Note.\n");
        assert!(!footnote.contains("<sup"), "{footnote:?}");
        assert!(!footnote.contains("footnote"), "{footnote:?}");
        assert_eq!(render(":smile:"), "<p>:smile:</p>\n");
    }

    /// The attributes of the single tag `html`, sorted: `ammonia` adds the
    /// ones it sets in no fixed order.
    fn attributes(html: &str) -> Vec<&str> {
        let inner = html
            .strip_prefix("<input")
            .and_then(|rest| rest.strip_suffix('>'))
            .unwrap_or_else(|| panic!("not a single input: {html:?}"));
        let mut attributes: Vec<&str> = inner.split_whitespace().collect();
        attributes.sort_unstable();
        attributes
    }

    #[test]
    fn an_input_is_always_an_inert_checkbox() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        for html in [
            "<input type=\"text\" value=\"x\" name=\"n\">",
            "<input>",
            "<input type=\"checkbox\" onclick=\"alert(1)\" style=\"x\" class=\"c\">",
            "<input type=\"image\" src=\"javascript:alert(1)\" formaction=\"x\">",
        ] {
            assert_eq!(
                attributes(&clean(html)),
                ["disabled=\"\"", "type=\"checkbox\""],
                "cleaning {html:?}"
            );
        }
        assert_eq!(
            attributes(&clean("<input type=\"checkbox\" checked>")),
            ["checked=\"\"", "disabled=\"\"", "type=\"checkbox\""]
        );
    }

    #[test]
    fn no_script_survives() {
        for markdown in [
            "<script>alert(1)</script>",
            "text <script>alert(1)</script>",
            "<img src=x onerror=alert(1)>",
            "[click](javascript:alert(1))",
            "<a href=\"javascript:alert(1)\">click</a>",
            "javascript:alert(1)",
            "www.example.com/\"onclick=\"alert(1)",
            "- [x] <input onclick=alert(1)>",
            "| a |\n| - |\n| <img src=x onerror=alert(1)> |",
        ] {
            let html = render(markdown).to_ascii_lowercase();
            assert!(!html.contains("<script"), "{markdown:?} gave {html:?}");
            assert!(!html.contains("onerror"), "{markdown:?} gave {html:?}");
            // An event attribute follows a space inside a tag; the same
            // characters escaped in a URL or a text are harmless.
            assert!(!html.contains(" onclick"), "{markdown:?} gave {html:?}");
            assert!(!html.contains("href=\"javascript:"), "{markdown:?} gave {html:?}");
        }
    }

    #[test]
    fn a_kept_image_keeps_its_source_and_alt_text() {
        assert_eq!(
            render("![The logo](https://example.com/logo.png \"Logo\")"),
            "<p><img src=\"https://example.com/logo.png\" alt=\"The logo\" title=\"Logo\"></p>\n"
        );
    }

    #[test]
    fn each_image_is_shown_as_the_caller_says() {
        let html = render_with("![a](one.png) ![b](two.png) ![*c*](three.png)", |src| match src {
            "one.png" => PreviewImage::Inline("data:image/png;base64,Zm9v".into()),
            "two.png" => PreviewImage::Placeholder,
            _ => PreviewImage::Remote,
        });
        assert_eq!(
            html,
            concat!(
                "<p><img src=\"data:image/png;base64,Zm9v\" alt=\"a\"> ",
                "<span class=\"image-placeholder\">b</span> ",
                "<img src=\"three.png\" alt=\"c\"></p>\n"
            )
        );
    }

    #[test]
    fn a_placeholder_shows_the_alt_text_as_text_only() {
        assert_eq!(
            render_with("before ![a <b> & *c*](x.png \"t\") after", |_| {
                PreviewImage::Placeholder
            }),
            "<p>before <span class=\"image-placeholder\">a &lt;b&gt; &amp; c</span> after</p>\n"
        );
    }

    #[test]
    fn an_image_in_a_link_or_an_alt_text_is_shown_too() {
        let html = render_with(
            "[![x](a.png)](https://a.b) ![out ![in](b.png)](c.png)",
            |src| match src {
                "a.png" => PreviewImage::Inline("data:image/gif;base64,R0lG".into()),
                _ => PreviewImage::Placeholder,
            },
        );
        assert_eq!(
            html,
            concat!(
                "<p><a href=\"https://a.b\" rel=\"noopener noreferrer\">",
                "<img src=\"data:image/gif;base64,R0lG\" alt=\"x\"></a> ",
                "<span class=\"image-placeholder\">out in</span></p>\n"
            )
        );
    }

    #[test]
    fn data_urls_are_kept_on_image_sources_only() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        assert_eq!(
            clean("<img src=\"data:image/svg+xml;base64,PHN2Zy8+\">"),
            "<img src=\"data:image/svg+xml;base64,PHN2Zy8+\">"
        );
        assert_eq!(clean("<img src=\"data:text/html,hi\">"), "<img>");
        assert_eq!(
            clean("<a href=\"data:image/png;base64,AAAA\">x</a>"),
            "<a rel=\"noopener noreferrer\">x</a>"
        );
        assert_eq!(
            clean("<a href=\" DATA:text/html,hi\">x</a>"),
            "<a rel=\"noopener noreferrer\">x</a>"
        );
    }

    #[test]
    fn an_svg_data_url_is_removed_outside_an_image_source() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        let svg = "data:image/svg+xml;base64,PHN2Zy8+";
        assert_eq!(
            clean(&format!("<a href=\"{svg}\">x</a>")),
            "<a rel=\"noopener noreferrer\">x</a>"
        );
        assert_eq!(
            clean(&format!("<img src=\"a.png\" alt=\"{svg}\" title=\"{svg}\">")),
            "<img src=\"a.png\">"
        );
    }

    #[test]
    fn a_data_scheme_is_matched_whatever_its_case_and_leading_spaces() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        for scheme in ["DATA:", "DaTa:", " \t\nData:"] {
            let url = format!("{scheme}image/svg+xml;base64,PHN2Zy8+");
            assert_eq!(
                clean(&format!("<a href=\"{url}\">x</a>")),
                "<a rel=\"noopener noreferrer\">x</a>",
                "{url:?}"
            );
            assert_eq!(
                clean(&format!("<img src=\"a.png\" alt=\"{url}\" title=\"{url}\">")),
                "<img src=\"a.png\">",
                "{url:?}"
            );
            assert_eq!(
                clean(&format!("<img src=\"{scheme}text/html,hi\">")),
                "<img>",
                "{scheme:?}"
            );
        }
    }

    #[test]
    fn only_the_placeholder_class_is_kept() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        assert_eq!(
            clean("<span class=\"image-placeholder evil\">a</span>"),
            "<span class=\"image-placeholder\">a</span>"
        );
        assert_eq!(clean("<p class=\"image-placeholder\">a</p>"), "<p>a</p>");
    }
}
