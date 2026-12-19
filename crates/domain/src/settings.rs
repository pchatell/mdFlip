//! The reader's settings, kept across restarts (ADR 0008).

use crate::RecentFiles;

/// Everything MdFlip remembers between two runs. Later settings (the theme)
/// become new fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// The files opened lately, newest first.
    pub recent_files: RecentFiles,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_have_no_recent_file() {
        assert!(Settings::default().recent_files.is_empty());
    }
}
