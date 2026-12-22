//! Use cases around the theme the reader chose (#34): read it, and change
//! it.

use crate::{SettingsError, SettingsStore};
use mdflip_domain::ThemeChoice;

/// The theme the reader chose, System when they never chose one.
pub struct GetTheme<'a, T: ?Sized> {
    settings: &'a T,
}

impl<'a, T: SettingsStore + ?Sized> GetTheme<'a, T> {
    #[must_use]
    pub fn new(settings: &'a T) -> Self {
        Self { settings }
    }

    #[must_use]
    pub fn execute(&self) -> ThemeChoice {
        self.settings.load().theme
    }
}

/// Keeps the theme the reader just chose, with every other setting
/// unchanged.
pub struct ChooseTheme<'a, T: ?Sized> {
    settings: &'a T,
}

impl<'a, T: SettingsStore + ?Sized> ChooseTheme<'a, T> {
    #[must_use]
    pub fn new(settings: &'a T) -> Self {
        Self { settings }
    }

    /// # Errors
    ///
    /// [`SettingsError`] when the choice cannot be saved.
    pub fn execute(&self, choice: ThemeChoice) -> Result<(), SettingsError> {
        let mut settings = self.settings.load();
        settings.theme = choice;
        self.settings.save(&settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RecordRecentFile;
    use mdflip_domain::Settings;
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};

    #[derive(Default)]
    struct MemorySettings {
        saved: RefCell<Settings>,
        failing: bool,
    }

    impl SettingsStore for MemorySettings {
        fn load(&self) -> Settings {
            self.saved.borrow().clone()
        }

        fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
            if self.failing {
                return Err(SettingsError("read-only".into()));
            }
            *self.saved.borrow_mut() = settings.clone();
            Ok(())
        }
    }

    #[test]
    fn the_theme_follows_the_system_until_one_is_chosen() {
        assert_eq!(
            GetTheme::new(&MemorySettings::default()).execute(),
            ThemeChoice::System
        );
    }

    #[test]
    fn a_chosen_theme_is_kept() {
        let settings = MemorySettings::default();
        for choice in [ThemeChoice::Dark, ThemeChoice::Light, ThemeChoice::System] {
            ChooseTheme::new(&settings).execute(choice).unwrap();
            assert_eq!(GetTheme::new(&settings).execute(), choice);
        }
    }

    #[test]
    fn choosing_a_theme_keeps_the_recent_files() {
        let settings = MemorySettings::default();
        RecordRecentFile::new(&settings)
            .execute(Path::new("/docs/a.md"))
            .unwrap();
        ChooseTheme::new(&settings).execute(ThemeChoice::Dark).unwrap();
        let saved = settings.load();
        assert_eq!(saved.theme, ThemeChoice::Dark);
        assert_eq!(
            saved
                .recent_files
                .iter()
                .map(Path::to_path_buf)
                .collect::<Vec<_>>(),
            [PathBuf::from("/docs/a.md")]
        );
    }

    #[test]
    fn a_choice_that_cannot_be_saved_is_reported() {
        let settings = MemorySettings {
            failing: true,
            ..MemorySettings::default()
        };
        assert_eq!(
            ChooseTheme::new(&settings).execute(ThemeChoice::Dark),
            Err(SettingsError("read-only".into()))
        );
        assert_eq!(GetTheme::new(&settings).execute(), ThemeChoice::System);
    }
}
