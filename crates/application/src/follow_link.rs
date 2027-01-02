//! Use case: follow a link clicked in the preview (ADR 0010).

use crate::{ChosenDocument, ExternalOpener, FileStore, OpenFailure, OpenerError};
use mdflip_domain::{LinkTarget, resolve_link};
use std::path::Path;

/// What following a link did.
#[derive(Debug, PartialEq, Eq)]
pub enum FollowedLink {
    /// The URL was handed to the system. `error` is set when the system
    /// could not open it.
    External { error: Option<OpenerError> },
    /// A Markdown file was read, not yet displayed: the caller renders it,
    /// then calls [`ChosenDocument::show`], which opens it in a tab.
    Document(ChosenDocument),
    /// Nothing to do in the backend: an anchor (the view scrolls itself), a
    /// scheme that does not leave the app, a file that is not Markdown, or a
    /// relative link with no open document to start from.
    Ignored,
}

/// Follows a link of the open document: an `http(s)` or `mailto` URL goes to
/// the system, a relative Markdown file is read for display, anything else
/// is ignored.
///
/// The link comes from the webview, so it is classified here again
/// ([`LinkTarget::parse`]), never trusted.
pub struct FollowLink<'a, S: ?Sized, O: ?Sized> {
    store: &'a S,
    opener: &'a O,
}

impl<'a, S: FileStore + ?Sized, O: ExternalOpener + ?Sized> FollowLink<'a, S, O> {
    #[must_use]
    pub fn new(store: &'a S, opener: &'a O) -> Self {
        Self { store, opener }
    }

    /// Follows `href`, a link of the document at `source` (the one it was
    /// clicked in, if it is still open). Touches no session: a document read
    /// is only displayed when the caller shows it, in a new tab or the tab
    /// of its file when it is already open.
    ///
    /// # Errors
    ///
    /// [`OpenFailure`] when the linked Markdown file cannot be read, with
    /// the resolved path; the displayed document then stays.
    pub fn execute(&self, source: Option<&Path>, href: &str) -> Result<FollowedLink, OpenFailure> {
        match LinkTarget::parse(href) {
            LinkTarget::External(url) => Ok(FollowedLink::External {
                error: self.opener.open_url(&url).err(),
            }),
            LinkTarget::Document(target) => {
                let Some(source) = source else {
                    return Ok(FollowedLink::Ignored);
                };
                ChosenDocument::read(self.store, resolve_link(source, &target)).map(FollowedLink::Document)
            }
            LinkTarget::Anchor(_) | LinkTarget::Ignored => Ok(FollowedLink::Ignored),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;
    use mdflip_domain::{Document, DocumentError};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::PathBuf;

    #[derive(Default)]
    struct FakeOpener {
        opened: RefCell<Vec<String>>,
        failing: bool,
    }

    impl ExternalOpener for FakeOpener {
        fn open_url(&self, url: &str) -> Result<(), OpenerError> {
            self.opened.borrow_mut().push(url.to_owned());
            if self.failing {
                Err(OpenerError("no browser".into()))
            } else {
                Ok(())
            }
        }
    }

    #[derive(Default)]
    struct FakeStore(
        HashMap<PathBuf, Result<String, DocumentError>>,
        RefCell<Vec<PathBuf>>,
    );

    impl FakeStore {
        fn with(mut self, path: &str, result: Result<&str, DocumentError>) -> Self {
            self.0.insert(path.into(), result.map(str::to_owned));
            self
        }

        fn reads(&self) -> Vec<PathBuf> {
            self.1.borrow().clone()
        }
    }

    impl FileStore for FakeStore {
        fn read_to_string(&self, path: &Path) -> Result<String, DocumentError> {
            self.1.borrow_mut().push(path.to_path_buf());
            self.0.get(path).cloned().unwrap_or(Err(DocumentError::NotFound))
        }

        fn canonical_path(&self, path: &Path) -> PathBuf {
            path.to_path_buf()
        }

        fn write(&self, _path: &Path, _text: &str) -> Result<(), DocumentError> {
            Err(DocumentError::CannotWrite)
        }
    }

    const OPEN: &str = "/docs/index.md";

    fn follow(store: &FakeStore, opener: &FakeOpener, href: &str) -> Result<FollowedLink, OpenFailure> {
        FollowLink::new(store, opener).execute(Some(Path::new(OPEN)), href)
    }

    #[test]
    fn an_external_link_goes_to_the_system() {
        let opener = FakeOpener::default();
        let followed = follow(&FakeStore::default(), &opener, "https://example.com");
        assert_eq!(followed, Ok(FollowedLink::External { error: None }));
        assert_eq!(*opener.opened.borrow(), ["https://example.com"]);
    }

    #[test]
    fn a_system_that_cannot_open_the_url_is_reported() {
        let opener = FakeOpener {
            failing: true,
            ..FakeOpener::default()
        };
        let followed = follow(&FakeStore::default(), &opener, "mailto:a@b.c");
        assert_eq!(
            followed,
            Ok(FollowedLink::External {
                error: Some(OpenerError("no browser".into()))
            })
        );
    }

    #[test]
    fn a_markdown_link_is_read_from_the_folder_of_the_document() {
        let store = FakeStore::default().with("/docs/other.md", Ok("# Other"));
        let opener = FakeOpener::default();
        let Ok(FollowedLink::Document(chosen)) = follow(&store, &opener, "other.md") else {
            panic!("the linked document was not read");
        };
        let mut session = Session::new();
        assert_eq!(
            chosen.show(&mut session).document,
            &Document::new("/docs/other.md", "# Other")
        );
        assert_eq!(session.window_title(), "other.md - MdFlip");
        assert!(opener.opened.borrow().is_empty());
    }

    #[test]
    fn a_linked_document_opens_in_a_new_tab_and_the_source_stays() {
        let store = FakeStore::default()
            .with(OPEN, Ok("[other](other.md)"))
            .with("/docs/other.md", Ok("# Other"));
        let opener = FakeOpener::default();
        let mut session = Session::new();
        let source = ChosenDocument::read(&store, OPEN.into())
            .unwrap()
            .show(&mut session)
            .id;

        let Ok(FollowedLink::Document(chosen)) = follow(&store, &opener, "other.md") else {
            panic!("the linked document was not read");
        };
        let other = chosen.show(&mut session).id;

        assert_ne!(other, source);
        assert_eq!(session.current_id(), Some(other));
        assert_eq!(session.document(source).unwrap().path(), Path::new(OPEN));
        assert_eq!(session.documents().count(), 2);
    }

    #[test]
    fn a_missing_markdown_file_is_not_found_with_its_resolved_path() {
        let failure = follow(&FakeStore::default(), &FakeOpener::default(), "sub/missing.md").unwrap_err();
        assert_eq!(failure.error, DocumentError::NotFound);
        assert_eq!(failure.path, PathBuf::from("/docs/sub/missing.md"));
        assert_eq!(failure.file_name(), "missing.md");
    }

    #[test]
    fn an_unreadable_markdown_file_is_reported() {
        for error in [DocumentError::CannotRead, DocumentError::NotUtf8] {
            let store = FakeStore::default().with("/docs/a.md", Err(error));
            let failure = follow(&store, &FakeOpener::default(), "a.md").unwrap_err();
            assert_eq!(failure.error, error);
        }
    }

    #[test]
    fn anchors_and_other_links_do_nothing() {
        let store = FakeStore::default();
        let opener = FakeOpener::default();
        for href in [
            "#install",
            "javascript:alert(1)",
            "file:///etc/a.md",
            "image.png",
            "/etc/a.md",
            "",
        ] {
            assert_eq!(follow(&store, &opener, href), Ok(FollowedLink::Ignored), "{href}");
        }
        assert!(store.reads().is_empty(), "nothing is read");
        assert!(opener.opened.borrow().is_empty(), "nothing is opened");
    }

    #[test]
    fn a_relative_link_without_an_open_document_does_nothing() {
        let store = FakeStore::default().with("other.md", Ok("# Other"));
        let followed = FollowLink::new(&store, &FakeOpener::default()).execute(None, "other.md");
        assert_eq!(followed, Ok(FollowedLink::Ignored));
        assert!(store.reads().is_empty());
    }
}
