//! Use case: open the Markdown file a launch of MdFlip names, from the
//! command line, a double-click or "Open with" (ADR 0014).

use crate::{ChosenDocument, FileStore, OpenFailure};
use mdflip_domain::launch_file;
use std::ffi::OsString;
use std::path::Path;

/// Reads the file named by the arguments of a launch, the first one or a
/// later one handed over by the single instance.
pub struct OpenFromLaunch<'a, S: ?Sized> {
    store: &'a S,
}

impl<'a, S: FileStore + ?Sized> OpenFromLaunch<'a, S> {
    #[must_use]
    pub fn new(store: &'a S) -> Self {
        Self { store }
    }

    /// Reads the first Markdown file of `args` (the arguments after the
    /// program name), a relative path resolved against `cwd`, the working
    /// directory of the launch. Touches no session: the caller renders the
    /// document, then calls [`ChosenDocument::show`], which opens it in a
    /// new tab, or shows its tab when the file is already open.
    ///
    /// Returns `None` when no argument names a Markdown file.
    ///
    /// # Errors
    ///
    /// [`OpenFailure`] when the file cannot be read, with its resolved path.
    pub fn execute<I>(&self, args: I, cwd: &Path) -> Option<Result<ChosenDocument, OpenFailure>>
    where
        I: IntoIterator,
        I::Item: Into<OsString>,
    {
        let path = launch_file(args, cwd)?;
        Some(ChosenDocument::read(self.store, path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;
    use mdflip_domain::{Document, DocumentError};
    use std::collections::HashMap;
    use std::path::PathBuf;

    /// Files by path; `/docs/./notes.md` is another spelling of
    /// `/docs/notes.md`.
    #[derive(Default)]
    struct FakeStore(HashMap<PathBuf, String>);

    impl FakeStore {
        fn with(mut self, path: &str, content: &str) -> Self {
            self.0.insert(path.into(), content.into());
            self
        }
    }

    impl FileStore for FakeStore {
        fn read_to_string(&self, path: &Path) -> Result<String, DocumentError> {
            self.0.get(path).cloned().ok_or(DocumentError::NotFound)
        }

        fn canonical_path(&self, path: &Path) -> PathBuf {
            PathBuf::from(path.display().to_string().replace("/./", "/"))
        }

        fn write(&self, _path: &Path, _text: &str) -> Result<(), DocumentError> {
            Err(DocumentError::CannotWrite)
        }
    }

    fn store() -> FakeStore {
        FakeStore::default()
            .with("/docs/notes.md", "# Notes")
            .with("/docs/./notes.md", "# Notes")
            .with("/docs/todo.md", "# Todo")
    }

    fn launch(
        session: &mut Session,
        store: &FakeStore,
        args: &[&str],
        cwd: &str,
    ) -> Option<Result<bool, OpenFailure>> {
        OpenFromLaunch::new(store)
            .execute(args, Path::new(cwd))
            .map(|read| read.map(|chosen| chosen.show(session).new_tab))
    }

    #[test]
    fn a_relative_path_is_read_from_the_working_directory() {
        let mut session = Session::new();
        assert_eq!(
            launch(&mut session, &store(), &["notes.md"], "/docs"),
            Some(Ok(true))
        );
        assert_eq!(
            session.current(),
            Some(&Document::new("/docs/notes.md", "# Notes"))
        );
        assert_eq!(session.window_title(), "notes.md - MdFlip");
    }

    #[test]
    fn an_absolute_path_is_read_whatever_the_working_directory() {
        let mut session = Session::new();
        let absolute = if cfg!(windows) {
            r"C:\docs\notes.md"
        } else {
            "/docs/notes.md"
        };
        let store = store().with(absolute, "# Notes");
        assert_eq!(
            launch(&mut session, &store, &[absolute], "/elsewhere"),
            Some(Ok(true))
        );
        assert_eq!(session.current().unwrap().path(), Path::new(absolute));
    }

    #[test]
    fn only_the_first_markdown_argument_is_opened() {
        let mut session = Session::new();
        let args = ["--automation", "image.png", "todo.md", "notes.md"];
        assert_eq!(launch(&mut session, &store(), &args, "/docs"), Some(Ok(true)));
        let names: Vec<_> = session.documents().map(|(_, d)| d.file_name()).collect();
        assert_eq!(names, ["todo.md"]);
    }

    #[test]
    fn a_launch_without_a_markdown_file_opens_nothing() {
        let mut session = Session::new();
        assert_eq!(launch(&mut session, &store(), &[], "/docs"), None);
        assert_eq!(launch(&mut session, &store(), &["notes.txt"], "/docs"), None);
        assert!(session.current().is_none());
    }

    #[test]
    fn a_file_already_open_shows_its_tab() {
        let mut session = Session::new();
        let store = store();
        launch(&mut session, &store, &["notes.md"], "/docs");
        launch(&mut session, &store, &["todo.md"], "/docs");
        assert_eq!(
            launch(&mut session, &store, &["./notes.md"], "/docs"),
            Some(Ok(false))
        );
        assert_eq!(session.documents().count(), 2);
        assert_eq!(session.window_title(), "notes.md - MdFlip");
    }

    #[test]
    fn another_file_opens_in_a_new_tab() {
        let mut session = Session::new();
        let store = store();
        launch(&mut session, &store, &["todo.md"], "/docs");
        assert_eq!(
            launch(&mut session, &store, &["notes.md"], "/docs"),
            Some(Ok(true))
        );
        let names: Vec<_> = session.documents().map(|(_, d)| d.file_name()).collect();
        assert_eq!(names, ["todo.md", "notes.md"]);
        assert_eq!(session.current().unwrap().file_name(), "notes.md");
    }

    #[test]
    fn a_missing_file_is_not_found_and_keeps_the_session() {
        let mut session = Session::new();
        let store = store();
        launch(&mut session, &store, &["todo.md"], "/docs");
        let failure = launch(&mut session, &store, &["missing.md"], "/docs")
            .unwrap()
            .unwrap_err();
        assert_eq!(failure.error, DocumentError::NotFound);
        assert_eq!(failure.path, Path::new("/docs/missing.md"));
        assert_eq!(failure.file_name(), "missing.md");
        assert_eq!(session.documents().count(), 1);
        assert_eq!(session.window_title(), "todo.md - MdFlip");
    }
}
