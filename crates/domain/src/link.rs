//! Links in a document: where a link of the preview leads, and how a
//! relative target is found on disk (ADR 0010).

use crate::MARKDOWN_FILTER;
use std::path::{Component, Path, PathBuf};

/// The URL schemes that leave the app for the system browser or mail client.
pub const EXTERNAL_SCHEMES: [&str; 3] = ["http", "https", "mailto"];

/// Where a link of the preview leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    /// An `http`, `https` or `mailto` URL, opened outside the app.
    External(String),
    /// A heading of the document itself: the fragment after `#`, decoded.
    Anchor(String),
    /// Another Markdown file, relative to the open document. Its query and
    /// fragment are dropped.
    Document(PathBuf),
    /// Anything else: another scheme (`file:`, `javascript:`…), an absolute
    /// path, a file that is not Markdown, an empty or malformed link.
    Ignored,
}

impl LinkTarget {
    /// Classifies the `href` of a link. Never trusts it: only the schemes of
    /// [`EXTERNAL_SCHEMES`] and relative Markdown paths lead anywhere.
    #[must_use]
    pub fn parse(href: &str) -> Self {
        let href = href.trim();
        if href.is_empty() || href.chars().any(char::is_control) {
            return Self::Ignored;
        }
        if let Some(fragment) = href.strip_prefix('#') {
            return percent_decode(fragment).map_or(Self::Ignored, Self::Anchor);
        }
        if let Some(scheme) = scheme(href) {
            return external(href, scheme);
        }
        relative_document(href)
    }
}

/// The scheme of `href`, if it starts with one (`scheme:` before any `/`,
/// `?` or `#`).
pub(crate) fn scheme(href: &str) -> Option<&str> {
    let end = href.find([':', '/', '?', '#'])?;
    let scheme = &href[..end];
    let valid = href[end..].starts_with(':')
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    valid.then_some(scheme)
}

/// An allowed URL with something after its scheme, or [`LinkTarget::Ignored`].
fn external(href: &str, scheme: &str) -> LinkTarget {
    let scheme = scheme.to_ascii_lowercase();
    let rest = &href[scheme.len() + 1..];
    let usable = match scheme.as_str() {
        "http" | "https" => rest.len() > 2 && rest.starts_with("//"),
        "mailto" => !rest.is_empty(),
        _ => false,
    };
    if usable && !href.chars().any(char::is_whitespace) {
        LinkTarget::External(href.to_owned())
    } else {
        LinkTarget::Ignored
    }
}

/// A relative path to a Markdown file, or [`LinkTarget::Ignored`].
fn relative_document(href: &str) -> LinkTarget {
    let raw = href.split(['?', '#']).next().unwrap_or_default();
    let Some(decoded) = percent_decode(raw) else {
        return LinkTarget::Ignored;
    };
    let path = PathBuf::from(&decoded);
    let absolute = decoded.starts_with(['/', '\\']) || path.has_root() || path.is_absolute();
    if decoded.is_empty() || decoded.contains('\0') || absolute || !is_markdown(&path) {
        return LinkTarget::Ignored;
    }
    LinkTarget::Document(path)
}

/// Whether the file has a Markdown extension (`.md`, `.markdown`, any case).
fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            MARKDOWN_FILTER
                .extensions
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
}

/// Decodes `%XX` escapes. A `%` not followed by two hex digits stays as it
/// is. `None` when the result is not UTF-8.
pub(crate) fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = (bytes[i] == b'%')
            .then(|| bytes.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        if let Some(byte) = escaped {
            decoded.push(byte);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

/// The file a relative link of `document` leads to: `target` taken from the
/// folder of `document`, with `.` and `..` folded.
#[must_use]
pub fn resolve_link(document: &Path, target: &Path) -> PathBuf {
    let folder = document.parent().unwrap_or_else(|| Path::new(""));
    let mut resolved = PathBuf::new();
    for component in folder.join(target).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(resolved.components().next_back(), Some(Component::Normal(_))) {
                    resolved.pop();
                } else if !resolved.has_root() {
                    resolved.push("..");
                }
            }
            other => resolved.push(other),
        }
    }
    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(path: &str) -> LinkTarget {
        LinkTarget::Document(PathBuf::from(path))
    }

    #[test]
    fn web_and_mail_links_are_external() {
        for href in [
            "https://example.com",
            "http://example.com/a?b=c#d",
            "HTTPS://Example.com",
            "mailto:reader@example.com",
        ] {
            assert_eq!(LinkTarget::parse(href), LinkTarget::External(href.to_owned()));
        }
        assert_eq!(
            LinkTarget::parse("  https://example.com "),
            LinkTarget::External("https://example.com".to_owned())
        );
    }

    #[test]
    fn other_schemes_are_ignored() {
        for href in [
            "javascript:alert(1)",
            "file:///etc/passwd.md",
            "ftp://example.com/a.md",
            "data:text/html,hi",
            "vscode://open",
            "C:/docs/a.md",
            "C:\\docs\\a.md",
        ] {
            assert_eq!(LinkTarget::parse(href), LinkTarget::Ignored, "{href}");
        }
    }

    #[test]
    fn an_allowed_scheme_needs_a_target() {
        for href in ["https:", "https://", "http:example.com", "mailto:", "https://a b"] {
            assert_eq!(LinkTarget::parse(href), LinkTarget::Ignored, "{href}");
        }
    }

    #[test]
    fn a_fragment_is_an_anchor() {
        assert_eq!(
            LinkTarget::parse("#install"),
            LinkTarget::Anchor("install".into())
        );
        assert_eq!(LinkTarget::parse("#caf%C3%A9"), LinkTarget::Anchor("café".into()));
        assert_eq!(LinkTarget::parse("#"), LinkTarget::Anchor(String::new()));
        assert_eq!(LinkTarget::parse("#%FF"), LinkTarget::Ignored);
    }

    #[test]
    fn a_relative_markdown_path_is_a_document() {
        assert_eq!(LinkTarget::parse("other.md"), document("other.md"));
        assert_eq!(
            LinkTarget::parse("./docs/a.markdown"),
            document("./docs/a.markdown")
        );
        assert_eq!(LinkTarget::parse("../up.MD"), document("../up.MD"));
        assert_eq!(LinkTarget::parse("other.md#usage"), document("other.md"));
        assert_eq!(LinkTarget::parse("other.md?raw=1"), document("other.md"));
        assert_eq!(LinkTarget::parse("my%20notes.md"), document("my notes.md"));
        assert_eq!(LinkTarget::parse("a/b:c.md"), document("a/b:c.md"));
    }

    #[test]
    fn other_paths_are_ignored() {
        for href in [
            "",
            "   ",
            "image.png",
            "notes",
            "/etc/notes.md",
            "\\\\server\\share\\a.md",
            "//example.com/a.md",
            "?a.md",
            "a%00.md",
            "%FF.md",
            "a\n.md",
        ] {
            assert_eq!(LinkTarget::parse(href), LinkTarget::Ignored, "{href:?}");
        }
    }

    #[test]
    fn a_lone_percent_sign_stays() {
        assert_eq!(LinkTarget::parse("100%.md"), document("100%.md"));
        assert_eq!(LinkTarget::parse("a%2.md"), document("a%2.md"));
    }

    #[test]
    fn a_target_resolves_from_the_folder_of_the_document() {
        let open = Path::new("/docs/guide/index.md");
        for (target, expected) in [
            ("other.md", "/docs/guide/other.md"),
            ("./other.md", "/docs/guide/other.md"),
            ("sub/a.md", "/docs/guide/sub/a.md"),
            ("../readme.md", "/docs/readme.md"),
            ("../../../../top.md", "/top.md"),
        ] {
            assert_eq!(
                resolve_link(open, Path::new(target)),
                PathBuf::from(expected),
                "{target}"
            );
        }
    }

    #[test]
    fn a_relative_document_keeps_its_leading_parents() {
        assert_eq!(
            resolve_link(Path::new("index.md"), Path::new("../a.md")),
            PathBuf::from("../a.md")
        );
        assert_eq!(
            resolve_link(Path::new("docs/index.md"), Path::new("other.md")),
            PathBuf::from("docs/other.md")
        );
    }
}
