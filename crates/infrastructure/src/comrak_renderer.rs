//! The Markdown renderer: `comrak` for standard Markdown, then `ammonia` to remove
//! anything that could run in the webview (ADR 0002, ADR 0009, ADR 0010,
//! ADR 0012, ADR 0013), with fenced code highlighted by `syntect` (ADR 0015)
//! and `mermaid` fences kept as source for the view to draw (ADR 0016).

use comrak::adapters::{
    CodefenceMeta, CodefenceRendererAdapter, HeadingAdapter, HeadingMeta, SyntaxHighlightMeta,
    SyntaxHighlighterAdapter,
};
use comrak::html::{ChildRendering, escape, format_node_default, write_opening_tag};
use comrak::nodes::{AstNode, NodeValue};
use comrak::{Anchorizer, Arena, Options, create_formatter, options::Plugins};
use mdflip_application::{MarkdownRenderer, PreviewImage, RenderedHtml};
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Write as _};
use std::sync::{LazyLock, Mutex, PoisonError};
use syntect::html::{ClassStyle, ClassedHTMLGenerator};
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

/// Prefix of every `id` in the preview, so that a heading named `location`
/// cannot shadow `window.location` (DOM clobbering). A link to `#install`
/// leads to the heading `id="user-content-install"`.
pub const HEADING_ID_PREFIX: &str = "user-content-";

/// Class of the element that stands for an image the preview cannot show.
pub const IMAGE_PLACEHOLDER_CLASS: &str = "image-placeholder";

/// Prefix of the classes of the highlighted code tokens (`hl-keyword`…),
/// coloured by `ui/src/views/preview.css` (ADR 0015).
pub const HIGHLIGHT_CLASS_PREFIX: &str = "hl-";

/// Language of a fenced block drawn as a diagram, and class of the `pre`
/// that holds its source for the view to draw with Mermaid (ADR 0016).
pub const MERMAID_CLASS: &str = "mermaid";

/// Prefix of the class `comrak` gives the `code` of a fenced block with a
/// language (`language-rust`).
const LANGUAGE_CLASS_PREFIX: &str = "language-";

/// The sanitizer: `ammonia`'s defaults, plus `id` on headings, always
/// prefixed with [`HEADING_ID_PREFIX`], `class` on `span` (the image
/// placeholder and the highlighted tokens), on `code` (its language) and on
/// `pre` (a Mermaid block),
/// `data:image/...` URLs on `img src` only (ADR 0012), and the inert task
/// checkbox: an `<input>` that keeps only `checked`, and is always
/// `type="checkbox"` and `disabled` whatever it came with (ADR 0013).
/// [`filter_attribute`] keeps only the classes MdFlip writes itself.
static SANITIZER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::default();
    for heading in ["h1", "h2", "h3", "h4", "h5", "h6"] {
        builder.add_tag_attributes(heading, ["id"]);
    }
    builder.id_prefix(Some(HEADING_ID_PREFIX));
    builder.add_tag_attributes("span", ["class"]);
    builder.add_tag_attributes("code", ["class"]);
    builder.add_tag_attributes("pre", ["class"]);
    builder.add_url_schemes(["data"]);
    builder.attribute_filter(filter_attribute);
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

/// The `ammonia` attribute filter: the classes MdFlip writes, and `data:`
/// URLs on images only.
fn filter_attribute<'u>(element: &str, attribute: &str, value: &'u str) -> Option<Cow<'u, str>> {
    if attribute == "class" {
        return only_own_classes(element, value);
    }
    only_images_hold_data(element, attribute, value)
}

/// Keeps, of a `class` attribute, the image placeholder and the
/// [`HIGHLIGHT_CLASS_PREFIX`] classes on a `span`, and one
/// [`LANGUAGE_CLASS_PREFIX`] class on a `code`, and [`MERMAID_CLASS`] on a
/// `pre`. Drops the attribute when
/// none is left.
fn only_own_classes<'u>(element: &str, value: &'u str) -> Option<Cow<'u, str>> {
    let own = |class: &&str| match element {
        "span" => class == &IMAGE_PLACEHOLDER_CLASS || is_highlight_class(class),
        "code" => class.len() > LANGUAGE_CLASS_PREFIX.len() && class.starts_with(LANGUAGE_CLASS_PREFIX),
        "pre" => class == &MERMAID_CLASS,
        _ => false,
    };
    let kept: Vec<&str> = value.split_ascii_whitespace().filter(own).collect();
    if kept.is_empty() {
        return None;
    }
    let kept = kept.join(" ");
    Some(if kept == value {
        Cow::Borrowed(value)
    } else {
        Cow::Owned(kept)
    })
}

/// A token class of the highlighter: the prefix, then letters, digits,
/// `-` or `_` (`syntect` scope atoms such as `hl-keyword`, `hl-rust`).
fn is_highlight_class(class: &str) -> bool {
    class.strip_prefix(HIGHLIGHT_CLASS_PREFIX).is_some_and(|name| {
        !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}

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

/// `syntect`'s default syntaxes, loaded once from their precompiled dump.
/// [`warm_up_highlighting`] loads them on a background thread when the app
/// starts, so that the first document with code seldom waits for them.
static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);

/// Loads the code highlighting grammars now, on the calling thread. The app
/// calls it from a background thread at startup; rendering works without it.
pub fn warm_up_highlighting() {
    LazyLock::force(&SYNTAXES);
}

/// Highlights fenced code blocks whose language `syntect` knows, with
/// `<span class="hl-…">` tokens and never an inline style (the CSP forbids
/// them). A block without a language, or with one `syntect` does not know
/// or reads as plain text, is written as plain escaped code. The `pre` and
/// `code` tags keep the attributes `comrak` gives them (`language-…`).
struct CodeHighlighter;

impl CodeHighlighter {
    /// The grammar of `lang`, or `None` for plain code.
    fn syntax(lang: &str) -> Option<&'static SyntaxReference> {
        if lang.is_empty() {
            return None;
        }
        let syntaxes = &*SYNTAXES;
        syntaxes
            .find_syntax_by_token(lang)
            .filter(|syntax| syntax.name != syntaxes.find_syntax_plain_text().name)
    }

    /// The highlighted HTML of `code`, or `None` if the grammar fails on it.
    fn highlight(code: &str, syntax: &SyntaxReference) -> Option<String> {
        let mut html = ClassedHTMLGenerator::new_with_class_style(
            syntax,
            &SYNTAXES,
            ClassStyle::SpacedPrefixed {
                prefix: HIGHLIGHT_CLASS_PREFIX,
            },
        );
        for line in LinesWithEndings::from(code) {
            html.parse_html_for_line_which_includes_newline(line).ok()?;
        }
        Some(html.finalize())
    }
}

impl SyntaxHighlighterAdapter for CodeHighlighter {
    fn write_highlighted(
        &self,
        output: &mut dyn fmt::Write,
        highlight: &SyntaxHighlightMeta<'_>,
    ) -> fmt::Result {
        match Self::syntax(highlight.lang).and_then(|syntax| Self::highlight(highlight.code, syntax)) {
            Some(html) => output.write_str(&html),
            None => escape(output, highlight.code),
        }
    }

    fn write_pre_tag(
        &self,
        output: &mut dyn fmt::Write,
        _highlight: &SyntaxHighlightMeta<'_>,
        attributes: BTreeMap<&str, Cow<'_, str>>,
    ) -> fmt::Result {
        write_opening_tag(output, "pre", attributes)
    }

    fn write_code_tag(
        &self,
        output: &mut dyn fmt::Write,
        _highlight: &SyntaxHighlightMeta<'_>,
        attributes: BTreeMap<&str, Cow<'_, str>>,
    ) -> fmt::Result {
        write_opening_tag(output, "code", attributes)
    }
}

/// Writes a `mermaid` fence as `<pre class="mermaid">` holding its source,
/// escaped, with no `code` and no highlighting: the view draws it (ADR 0016).
struct MermaidBlock;

impl CodefenceRendererAdapter for MermaidBlock {
    fn write(&self, output: &mut dyn fmt::Write, codefence: &CodefenceMeta<'_>) -> fmt::Result {
        write!(output, "<pre class=\"{MERMAID_CLASS}\">")?;
        escape(output, codefence.code)?;
        output.write_str("</pre>\n")
    }
}

/// Renders standard Markdown with `comrak` and sanitizes the result with `ammonia`.
///
/// Tables, task lists, strikethrough and autolinks are on; footnotes and
/// shortcodes are off. Fenced code blocks are highlighted as
/// [`CodeHighlighter`] says, except `mermaid` ones, kept as source by
/// [`MermaidBlock`]. Raw HTML in the Markdown is dropped by `comrak` already, and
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
        plugins.render.codefence_syntax_highlighter = Some(&CodeHighlighter);
        plugins
            .render
            .codefence_renderers
            .insert(MERMAID_CLASS.to_owned(), &MermaidBlock);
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

    #[test]
    fn a_known_language_is_highlighted_with_classes_only() {
        let html = render("```rust\nfn main() { let s = \"<b>\"; }\n```\n");
        assert!(
            html.starts_with("<pre><code class=\"language-rust\"><span class=\"hl-source hl-rust\">"),
            "{html:?}"
        );
        assert!(
            html.contains("<span class=\"hl-storage hl-type hl-function hl-rust\">fn</span>"),
            "{html:?}"
        );
        assert!(html.contains("&lt;b&gt;"), "the code is not escaped: {html:?}");
        assert!(!html.contains("style="), "an inline style in {html:?}");
        assert!(html.ends_with("</code></pre>\n"), "{html:?}");
    }

    #[test]
    fn a_language_is_found_by_its_name_or_its_extension() {
        for lang in ["python", "py", "Rust", "js"] {
            let html = render(&format!("```{lang}\nx = 1\n```\n"));
            assert!(html.contains("<span class=\"hl-"), "{lang:?} gave {html:?}");
        }
    }

    #[test]
    fn an_unknown_language_is_plain_code_without_error() {
        assert_eq!(
            render("```foobar\nlet <x> = 1;\n```\n"),
            "<pre><code class=\"language-foobar\">let &lt;x&gt; = 1;\n</code></pre>\n"
        );
    }

    #[test]
    fn plain_text_is_not_highlighted() {
        assert_eq!(
            render("```text\nsome words\n```\n"),
            "<pre><code class=\"language-text\">some words\n</code></pre>\n"
        );
    }

    #[test]
    fn a_block_without_a_language_is_plain_code() {
        assert_eq!(
            render("```\n#!/bin/sh\necho <x>\n```\n"),
            "<pre><code>#!/bin/sh\necho &lt;x&gt;\n</code></pre>\n"
        );
        assert_eq!(
            render("    indented <x>\n"),
            "<pre><code>indented &lt;x&gt;\n</code></pre>\n"
        );
    }

    #[test]
    fn inline_code_is_not_highlighted() {
        assert_eq!(render("`fn main()`"), "<p><code>fn main()</code></p>\n");
    }

    #[test]
    fn the_highlighter_writes_no_markup_from_the_language_name() {
        let html = render("```rust\"onclick=alert(1)\nx\n```\n");
        assert!(!html.contains(" onclick"), "{html:?}");
        assert!(!html.contains("hl-"), "{html:?}");
    }

    #[test]
    fn only_highlight_and_placeholder_classes_are_kept_on_a_span() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        assert_eq!(
            clean("<span class=\"hl-keyword evil hl-rust\">a</span>"),
            "<span class=\"hl-keyword hl-rust\">a</span>"
        );
        assert_eq!(clean("<span class=\"foo\">a</span>"), "<span>a</span>");
        assert_eq!(clean("<span class=\"hl- hl-a\\b\">a</span>"), "<span>a</span>");
        assert_eq!(
            clean("<span class=\"hl-keyword\" style=\"color:red\" onclick=\"x()\">a</span>"),
            "<span class=\"hl-keyword\">a</span>"
        );
    }

    #[test]
    fn only_a_language_class_is_kept_on_code() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        assert_eq!(
            clean("<code class=\"language-rust\">x</code>"),
            "<code class=\"language-rust\">x</code>"
        );
        assert_eq!(
            clean("<code class=\"hl-keyword language-\">x</code>"),
            "<code>x</code>"
        );
        for tag in ["pre", "p", "a", "div", "td"] {
            assert_eq!(
                clean(&format!("<{tag} class=\"hl-keyword language-rust\">x</{tag}>")),
                SANITIZER.clean(&format!("<{tag}>x</{tag}>")).to_string(),
                "{tag}"
            );
        }
    }

    #[test]
    fn raw_html_in_the_markdown_gets_no_class() {
        let html = render("<span class=\"hl-keyword\">x</span> and <code class=\"language-rust\">y</code>\n");
        assert!(!html.contains("class="), "{html:?}");
    }

    /// A small diagram of each type the story names, as a reader writes it.
    const DIAGRAMS: [(&str, &str); 5] = [
        ("flowchart", "flowchart TD\n    A[Start] --> B{Ok?}\n"),
        ("sequence", "sequenceDiagram\n    Alice->>Bob: Hi <Bob> & co\n"),
        ("class", "classDiagram\n    Animal <|-- Duck\n"),
        (
            "gantt",
            "gantt\n    title Plan\n    section A\n    Task :a1, 2026-01-01, 3d\n",
        ),
        ("state", "stateDiagram-v2\n    [*] --> Still\n"),
    ];

    /// The HTML expected for a Mermaid block of `source`: its escaped text
    /// in a `pre` with the `mermaid` class, no `code`, no highlighting.
    fn mermaid_block(source: &str) -> String {
        let escaped = source
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        format!("<pre class=\"{MERMAID_CLASS}\">{escaped}</pre>\n")
    }

    #[test]
    fn a_mermaid_block_is_kept_as_escaped_source_for_the_view() {
        for (kind, source) in DIAGRAMS {
            assert_eq!(
                render(&format!("```mermaid\n{source}```\n")),
                mermaid_block(source),
                "{kind} diagram"
            );
        }
    }

    #[test]
    fn several_mermaid_blocks_stay_in_document_order() {
        let [(_, first), (_, second), (_, third), ..] = DIAGRAMS;
        let html = render(&format!(
            "# Diagrams\n\n```mermaid\n{first}```\n\ntext\n\n```mermaid\n{second}```\n\n```mermaid\n{third}```\n"
        ));
        assert_eq!(
            html,
            format!(
                "<h1 id=\"user-content-diagrams\">Diagrams</h1>\n{}<p>text</p>\n{}{}",
                mermaid_block(first),
                mermaid_block(second),
                mermaid_block(third)
            )
        );
    }

    #[test]
    fn a_mermaid_block_cannot_break_out_of_its_pre() {
        let html = render("```mermaid\n</pre><script>alert(1)</script><img src=x onerror=alert(1)>\n```\n");
        assert_eq!(
            html,
            "<pre class=\"mermaid\">&lt;/pre&gt;&lt;script&gt;alert(1)&lt;/script&gt;&lt;img src=x onerror=alert(1)&gt;\n</pre>\n"
        );
    }

    #[test]
    fn only_a_mermaid_fence_becomes_a_diagram() {
        for info in ["Mermaid", "mermaidjs", "text"] {
            let html = render(&format!("```{info}\ngraph TD\n```\n"));
            assert!(html.starts_with("<pre><code"), "{info:?} gave {html:?}");
            assert!(!html.contains("class=\"mermaid\""), "{info:?} gave {html:?}");
        }
        assert_eq!(
            render("```mermaid title\ngraph TD\n```\n"),
            mermaid_block("graph TD\n")
        );
    }

    #[test]
    fn the_mermaid_class_is_kept_on_pre_only() {
        let clean = |html: &str| SANITIZER.clean(html).to_string();
        assert_eq!(
            clean("<pre class=\"mermaid evil\" style=\"x\">a</pre>"),
            "<pre class=\"mermaid\">a</pre>"
        );
        assert_eq!(clean("<pre class=\"evil\">a</pre>"), "<pre>a</pre>");
        for tag in ["span", "code", "p", "div"] {
            assert_eq!(
                clean(&format!("<{tag} class=\"mermaid\">a</{tag}>")),
                SANITIZER.clean(&format!("<{tag}>a</{tag}>")).to_string(),
                "{tag}"
            );
        }
    }
}
