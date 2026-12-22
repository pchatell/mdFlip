//! The reader's settings, kept across restarts (ADR 0008).

use crate::{RecentFiles, ThemeChoice};

/// Everything MdFlip remembers between two runs. Later settings become new
/// fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// The files opened lately, newest first.
    pub recent_files: RecentFiles,
    /// The theme the reader chose; System until they choose one.
    pub theme: ThemeChoice,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_have_no_recent_file() {
        assert!(Settings::default().recent_files.is_empty());
    }

    #[test]
    fn default_settings_follow_the_system_theme() {
        assert_eq!(Settings::default().theme, ThemeChoice::System);
    }
}
