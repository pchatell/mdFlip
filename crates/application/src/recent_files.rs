//! Use cases around the recently opened files: list them, record an open,
//! and reopen one.

use crate::{ChosenDocument, FileStore, OpenFailure, SettingsError, SettingsStore};
use mdflip_domain::DocumentError;
use std::fmt;
use std::path::{Path, PathBuf};

/// Lists the recently opened files, newest first.
pub struct ListRecentFiles<'a, T: ?Sized> {
    settings: &'a T,
}

impl<'a, T: SettingsStore + ?Sized> ListRecentFiles<'a, T> {
    #[must_use]
    pub fn new(settings: &'a T) -> Self {
        Self { settings }
    }

    #[must_use]
    pub fn execute(&self) -> Vec<PathBuf> {
        self.settings
            .load()
            .recent_files
            .iter()
            .map(Path::to_path_buf)
            .collect()
    }
}

/// Notes that a file was just opened, whatever opened it (dialog, recent
/// files): it goes to the top of the recent files.
pub struct RecordRecentFile<'a, T: ?Sized> {
    settings: &'a T,
}

impl<'a, T: SettingsStore + ?Sized> RecordRecentFile<'a, T> {
    #[must_use]
    pub fn new(settings: &'a T) -> Self {
        Self { settings }
    }

    /// # Errors
    ///
    /// [`SettingsError`] when the list cannot be saved.
    pub fn execute(&self, path: &Path) -> Result<(), SettingsError> {
        let mut settings = self.settings.load();
        settings.recent_files.record(path);
        self.settings.save(&settings)
    }
}

/// A recent file that could not be reopened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentOpenFailure {
    /// Why the file could not be opened.
    pub failure: OpenFailure,
    /// Set when the file was missing but the list without it could not be
    /// saved: it then stays in the list.
    pub not_saved: Option<SettingsError>,
}

impl fmt::Display for RecentOpenFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.failure)?;
        if let Some(error) = &self.not_saved {
            write!(f, " ({error})")?;
        }
        Ok(())
    }
}

impl std::error::Error for RecentOpenFailure {}

/// Reads a file picked in the recent files. A file that no longer exists
/// is removed from the list.
///
/// Only a path of the list is read: the caller (the webview) cannot use it
/// to read any other file.
pub struct OpenRecentFile<'a, S: ?Sized, T: ?Sized> {
    store: &'a S,
    settings: &'a T,
}

impl<'a, S: FileStore + ?Sized, T: SettingsStore + ?Sized> OpenRecentFile<'a, S, T> {
    #[must_use]
    pub fn new(store: &'a S, settings: &'a T) -> Self {
        Self { store, settings }
    }

    /// Reads the file without touching the session: the caller then calls
    /// [`ChosenDocument::show`] and [`RecordRecentFile`].
    ///
    /// # Errors
    ///
    /// [`RecentOpenFailure`] when the file is not in the list (reported as
    /// not found) or cannot be read. A missing file is then removed from
    /// the list.
    pub fn execute(&self, path: &Path) -> Result<ChosenDocument, RecentOpenFailure> {
        let fail = |error, not_saved| RecentOpenFailure {
            failure: OpenFailure {
                path: path.to_path_buf(),
                error,
            },
            not_saved,
        };
        let mut settings = self.settings.load();
        if !settings.recent_files.contains(path) {
            return Err(fail(DocumentError::NotFound, None));
        }
        match ChosenDocument::read(self.store, path.to_path_buf()) {
            Ok(chosen) => Ok(chosen),
            Err(OpenFailure {
                error: DocumentError::NotFound,
                ..
            }) => {
                settings.recent_files.remove(path);
                Err(fail(DocumentError::NotFound, self.settings.save(&settings).err()))
            }
            Err(failure) => Err(fail(failure.error, None)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;
    use mdflip_domain::{RecentFiles, Settings};
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemorySettings {
        saved: RefCell<Settings>,
        saves: Cell<usize>,
        failing: bool,
    }

    impl MemorySettings {
        fn with_recent(paths: &[&str]) -> Self {
            let settings = Settings {
                recent_files: RecentFiles::from_newest_first(paths.iter().map(PathBuf::from)),
                ..Settings::default()
            };
            Self {
                saved: RefCell::new(settings),
                ..Self::default()
            }
        }

        fn failing(mut self) -> Self {
            self.failing = true;
            self
        }

        fn recent(&self) -> Vec<String> {
            self.saved
                .borrow()
                .recent_files
                .iter()
                .map(|path| path.display().to_string())
                .collect()
        }
    }

    impl SettingsStore for MemorySettings {
        fn load(&self) -> Settings {
            self.saved.borrow().clone()
        }

        fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
            if self.failing {
                return Err(SettingsError("read-only".into()));
            }
            self.saves.set(self.saves.get() + 1);
            *self.saved.borrow_mut() = settings.clone();
            Ok(())
        }
    }

    #[derive(Default)]
    struct FakeStore(HashMap<PathBuf, Result<String, DocumentError>>);

    impl FakeStore {
        fn with(mut self, path: &str, result: Result<&str, DocumentError>) -> Self {
            self.0.insert(path.into(), result.map(str::to_owned));
            self
        }
    }

    impl FileStore for FakeStore {
        fn read_to_string(&self, path: &Path) -> Result<String, DocumentError> {
            self.0.get(path).cloned().unwrap_or(Err(DocumentError::NotFound))
        }

        fn canonical_path(&self, path: &Path) -> PathBuf {
            path.to_path_buf()
        }

        fn write(&self, _path: &Path, _text: &str) -> Result<(), DocumentError> {
            Err(DocumentError::CannotWrite)
        }
    }

    #[test]
    fn lists_the_recent_files_newest_first() {
        let settings = MemorySettings::default();
        let record = RecordRecentFile::new(&settings);
        record.execute(Path::new("/docs/a.md")).unwrap();
        record.execute(Path::new("/docs/b.md")).unwrap();
        assert_eq!(
            ListRecentFiles::new(&settings).execute(),
            [PathBuf::from("/docs/b.md"), PathBuf::from("/docs/a.md")]
        );
    }

    #[test]
    fn recording_twelve_files_keeps_the_ten_newest() {
        let settings = MemorySettings::default();
        for n in 1..=12 {
            RecordRecentFile::new(&settings)
                .execute(Path::new(&format!("{n}.md")))
                .unwrap();
        }
        let listed = ListRecentFiles::new(&settings).execute();
        assert_eq!(listed.len(), 10);
        assert_eq!(listed[0], PathBuf::from("12.md"));
        assert_eq!(listed[9], PathBuf::from("3.md"));
    }

    #[test]
    fn a_failed_save_is_reported() {
        let settings = MemorySettings::default().failing();
        let error = RecordRecentFile::new(&settings)
            .execute(Path::new("a.md"))
            .unwrap_err();
        assert_eq!(error, SettingsError("read-only".into()));
    }

    #[test]
    fn reopens_a_recent_file() {
        let settings = MemorySettings::with_recent(&["/docs/b.md", "/docs/a.md"]);
        let store = FakeStore::default().with("/docs/a.md", Ok("# A"));
        let mut session = Session::new();

        let chosen = OpenRecentFile::new(&store, &settings)
            .execute(Path::new("/docs/a.md"))
            .unwrap();

        assert_eq!(chosen.show(&mut session).document.content(), "# A");
        assert_eq!(session.window_title(), "a.md - MdFlip");
        assert_eq!(settings.saves.get(), 0, "reading alone saves nothing");
    }

    #[test]
    fn a_missing_recent_file_is_reported_and_removed() {
        let settings = MemorySettings::with_recent(&["/docs/b.md", "/docs/a.md"]);

        let failure = OpenRecentFile::new(&FakeStore::default(), &settings)
            .execute(Path::new("/docs/a.md"))
            .unwrap_err();

        assert_eq!(failure.failure.error, DocumentError::NotFound);
        assert_eq!(failure.failure.file_name(), "a.md");
        assert_eq!(failure.not_saved, None);
        assert_eq!(settings.recent(), ["/docs/b.md"]);
        assert_eq!(settings.saves.get(), 1);
    }

    #[test]
    fn a_missing_file_stays_listed_when_the_list_cannot_be_saved() {
        let settings = MemorySettings::with_recent(&["/docs/a.md"]).failing();

        let failure = OpenRecentFile::new(&FakeStore::default(), &settings)
            .execute(Path::new("/docs/a.md"))
            .unwrap_err();

        assert_eq!(failure.failure.error, DocumentError::NotFound);
        assert_eq!(failure.not_saved, Some(SettingsError("read-only".into())));
        assert_eq!(settings.recent(), ["/docs/a.md"]);
        assert!(
            failure
                .to_string()
                .ends_with("(cannot save the settings: read-only)")
        );
    }

    #[test]
    fn an_unreadable_recent_file_stays_listed() {
        for error in [DocumentError::CannotRead, DocumentError::NotUtf8] {
            let settings = MemorySettings::with_recent(&["/docs/a.md"]);
            let store = FakeStore::default().with("/docs/a.md", Err(error));

            let failure = OpenRecentFile::new(&store, &settings)
                .execute(Path::new("/docs/a.md"))
                .unwrap_err();

            assert_eq!(failure.failure.error, error);
            assert_eq!(settings.recent(), ["/docs/a.md"]);
            assert_eq!(settings.saves.get(), 0);
        }
    }

    #[test]
    fn a_path_outside_the_list_is_not_read() {
        let settings = MemorySettings::with_recent(&["/docs/a.md"]);
        let store = FakeStore::default().with("/etc/secret.md", Ok("secret"));

        let failure = OpenRecentFile::new(&store, &settings)
            .execute(Path::new("/etc/secret.md"))
            .unwrap_err();

        assert_eq!(failure.failure.error, DocumentError::NotFound);
        assert_eq!(
            failure.to_string(),
            "cannot open /etc/secret.md: the file does not exist"
        );
        assert_eq!(settings.recent(), ["/docs/a.md"]);
        assert_eq!(settings.saves.get(), 0);
    }
}
