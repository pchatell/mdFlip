//! The Markdown renderer: `comrak` for standard Markdown, then `ammonia` to remove
//! anything that could run in the webview (ADR 0002, ADR 0009).

use mdflip_application::{MarkdownRenderer, RenderedHtml};

/// Renders standard Markdown with `comrak` and sanitizes the result with `ammonia`.
///
/// GitHub extensions and code highlighting are off: their stories enable
/// them. Raw HTML in the Markdown is dropped by `comrak` already, and
/// `ammonia` removes scripts, event attributes and `javascript:` links
/// from whatever comes out, as a second barrier.
#[derive(Debug, Default, Clone, Copy)]
pub struct ComrakRenderer;

impl MarkdownRenderer for ComrakRenderer {
    fn render(&self, markdown: &str) -> RenderedHtml {
        let html = comrak::markdown_to_html(markdown, &comrak::Options::default());
        RenderedHtml::new(ammonia::clean(&html))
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
            ("# Title", "<h1>Title</h1>\n"),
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
