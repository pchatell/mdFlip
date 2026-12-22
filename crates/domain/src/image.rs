//! Images in a document: where the `src` of an image leads, which local
//! files may be shown, and how one is inlined in the preview (ADR 0012).

use crate::link::{percent_decode, scheme};
use std::path::{Component, Path, PathBuf};

/// The largest local image inlined in the preview: 10 MiB. A larger one is
/// shown as a placeholder.
pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;

/// Where the `src` of an image leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSource {
    /// An `http` or `https` URL, loaded by the webview (the CSP allows
    /// `https:` only).
    Remote(String),
    /// A file relative to the document, percent-decoded, its query and
    /// fragment dropped.
    Local(PathBuf),
    /// Anything else: another scheme (`file:`, `data:`, `javascript:`…), an
    /// absolute path, an empty or malformed source. Never read.
    Unsupported,
}

impl ImageSource {
    /// Classifies the `src` of an image. Never trusts it: only `http(s)`
    /// URLs and relative paths lead anywhere.
    #[must_use]
    pub fn parse(src: &str) -> Self {
        let src = src.trim();
        if src.is_empty() || src.starts_with(['#', '?']) || src.chars().any(char::is_control) {
            return Self::Unsupported;
        }
        if let Some(scheme) = scheme(src) {
            return remote(src, scheme);
        }
        local(src)
    }
}

/// An `http(s)` URL with a host, or [`ImageSource::Unsupported`].
fn remote(src: &str, scheme: &str) -> ImageSource {
    let usable = matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https")
        && src[scheme.len() + 1..].starts_with("//")
        && src.len() > scheme.len() + 3
        && !src.chars().any(char::is_whitespace);
    if usable {
        ImageSource::Remote(src.to_owned())
    } else {
        ImageSource::Unsupported
    }
}

/// A relative path, or [`ImageSource::Unsupported`].
fn local(src: &str) -> ImageSource {
    let raw = src.split(['?', '#']).next().unwrap_or_default();
    let Some(decoded) = percent_decode(raw) else {
        return ImageSource::Unsupported;
    };
    let path = PathBuf::from(&decoded);
    let absolute = decoded.starts_with(['/', '\\']) || path.has_root() || path.is_absolute();
    if decoded.is_empty() || decoded.contains('\0') || absolute {
        return ImageSource::Unsupported;
    }
    ImageSource::Local(path)
}

/// The file a local image of `document` is read from: `target` taken from
/// the folder of `document`, with `.` and `..` folded. `None` when `target`
/// leaves that folder (`../logo.png`, `img/../../logo.png`) or names no
/// file: the document's folder and its subfolders only are read.
#[must_use]
pub fn resolve_image(document: &Path, target: &Path) -> Option<PathBuf> {
    let mut inside = PathBuf::new();
    for component in target.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !inside.pop() {
                    return None;
                }
            }
            Component::Normal(part) => inside.push(part),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if inside.as_os_str().is_empty() {
        return None;
    }
    let folder = document.parent().unwrap_or_else(|| Path::new(""));
    Some(folder.join(inside))
}

/// The image formats the preview shows, by file extension (any case).
const IMAGE_TYPES: [(&str, &str); 7] = [
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("svg", "image/svg+xml"),
    ("bmp", "image/bmp"),
];

/// The MIME type of an image file from its extension, or `None` when the
/// preview does not show that format.
#[must_use]
pub fn image_mime(path: &Path) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?;
    IMAGE_TYPES
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(extension))
        .map(|(_, mime)| *mime)
}

/// A `data:` URL holding `bytes` as base64, for the `src` of an image.
#[must_use]
pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    const PREFIX: &str = "data:";
    const BASE64: &str = ";base64,";
    let mut url =
        String::with_capacity(PREFIX.len() + mime.len() + BASE64.len() + bytes.len().div_ceil(3) * 4);
    url.push_str(PREFIX);
    url.push_str(mime);
    url.push_str(BASE64);
    base64(bytes, &mut url);
    url
}

/// Appends `bytes` to `out` in standard base64, padded with `=`.
fn base64(bytes: &[u8], out: &mut String) {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> shift & 0x3f) as usize]));
            } else {
                out.push('=');
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(path: &str) -> ImageSource {
        ImageSource::Local(PathBuf::from(path))
    }

    #[test]
    fn web_urls_are_remote() {
        for src in [
            "https://example.com/logo.png",
            "http://example.com/a.png?b=c#d",
            "HTTPS://Example.com/x",
        ] {
            assert_eq!(ImageSource::parse(src), ImageSource::Remote(src.to_owned()));
        }
        assert_eq!(
            ImageSource::parse(" https://example.com/a.png "),
            ImageSource::Remote("https://example.com/a.png".to_owned())
        );
    }

    #[test]
    fn other_sources_are_unsupported() {
        for src in [
            "",
            "  ",
            "#top",
            "?a.png",
            "https:",
            "https://",
            "https:logo.png",
            "https://a b/c.png",
            "file:///etc/logo.png",
            "data:image/png;base64,AAAA",
            "javascript:alert(1)",
            "ftp://example.com/a.png",
            "C:/img/a.png",
            "C:\\img\\a.png",
            "/etc/logo.png",
            "\\\\server\\share\\a.png",
            "//example.com/a.png",
            "a%00.png",
            "%FF.png",
            "a\n.png",
        ] {
            assert_eq!(ImageSource::parse(src), ImageSource::Unsupported, "{src:?}");
        }
    }

    #[test]
    fn a_relative_path_is_local() {
        assert_eq!(ImageSource::parse("img/logo.png"), local("img/logo.png"));
        assert_eq!(ImageSource::parse("./logo.png"), local("./logo.png"));
        assert_eq!(ImageSource::parse("../logo.png"), local("../logo.png"));
        assert_eq!(ImageSource::parse("my%20logo.png"), local("my logo.png"));
        assert_eq!(ImageSource::parse("logo.png?v=2#x"), local("logo.png"));
        assert_eq!(ImageSource::parse("caf%C3%A9.png"), local("café.png"));
        assert_eq!(ImageSource::parse("100%.png"), local("100%.png"));
    }

    #[test]
    fn an_image_resolves_inside_the_folder_of_the_document() {
        let open = Path::new("/notes/docs/guide.md");
        for (target, expected) in [
            ("img/logo.png", "/notes/docs/img/logo.png"),
            ("./logo.png", "/notes/docs/logo.png"),
            ("a/b/c.png", "/notes/docs/a/b/c.png"),
            ("img/../logo.png", "/notes/docs/logo.png"),
        ] {
            assert_eq!(
                resolve_image(open, Path::new(target)),
                Some(PathBuf::from(expected)),
                "{target}"
            );
        }
        assert_eq!(
            resolve_image(Path::new("guide.md"), Path::new("logo.png")),
            Some(PathBuf::from("logo.png"))
        );
    }

    #[test]
    fn an_image_outside_the_folder_of_the_document_is_not_read() {
        let open = Path::new("/notes/docs/guide.md");
        for target in [
            "../logo.png",
            "img/../../logo.png",
            ".",
            "img/..",
            "/etc/logo.png",
        ] {
            assert_eq!(resolve_image(open, Path::new(target)), None, "{target}");
        }
    }

    #[test]
    fn the_mime_type_comes_from_the_extension() {
        for (file, mime) in [
            ("a.png", "image/png"),
            ("a.JPG", "image/jpeg"),
            ("a.jpeg", "image/jpeg"),
            ("a.gif", "image/gif"),
            ("a.webp", "image/webp"),
            ("a.svg", "image/svg+xml"),
            ("a.Bmp", "image/bmp"),
        ] {
            assert_eq!(image_mime(Path::new(file)), Some(mime), "{file}");
        }
        for file in ["a.html", "a.md", "logo", "a.png.exe", ".png"] {
            assert_eq!(image_mime(Path::new(file)), None, "{file}");
        }
    }

    #[test]
    fn a_data_url_holds_the_bytes_in_base64() {
        assert_eq!(data_url("image/png", b""), "data:image/png;base64,");
        assert_eq!(data_url("image/gif", b"f"), "data:image/gif;base64,Zg==");
        assert_eq!(data_url("image/gif", b"fo"), "data:image/gif;base64,Zm8=");
        assert_eq!(data_url("image/gif", b"foo"), "data:image/gif;base64,Zm9v");
        assert_eq!(data_url("image/png", b"foobar"), "data:image/png;base64,Zm9vYmFy");
        assert_eq!(
            data_url("image/png", &[0xff, 0xfe, 0x00, 0x3e, 0x3f]),
            "data:image/png;base64,//4APj8="
        );
    }
}
