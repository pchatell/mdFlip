//! The theme the reader chose (#34, ADR 0011).

use std::fmt;
use std::str::FromStr;

/// The theme MdFlip uses: a fixed one, or whatever the system appearance
/// is (#33). Following the system is the default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ThemeChoice {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemeChoice {
    /// Every choice, in the order the menu lists them.
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// The name kept in the settings and sent over IPC.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    /// The choice named `name`, or the default (System) for anything else,
    /// so that a damaged or newer setting never stops MdFlip.
    #[must_use]
    pub fn from_name_or_default(name: &str) -> Self {
        name.parse().unwrap_or_default()
    }
}

impl fmt::Display for ThemeChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A theme name that is not `light`, `dark` or `system`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownTheme(pub String);

impl fmt::Display for UnknownTheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown theme \"{}\"", self.0)
    }
}

impl std::error::Error for UnknownTheme {}

impl FromStr for ThemeChoice {
    type Err = UnknownTheme;

    /// Exact, lowercase names only: the contract of the settings file and
    /// of IPC.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|choice| choice.as_str() == name)
            .ok_or_else(|| UnknownTheme(name.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_follows_the_system() {
        assert_eq!(ThemeChoice::default(), ThemeChoice::System);
    }

    #[test]
    fn each_choice_reads_back_from_its_name() {
        for choice in ThemeChoice::ALL {
            assert_eq!(choice.as_str().parse(), Ok(choice));
            assert_eq!(choice.to_string(), choice.as_str());
        }
        assert_eq!(
            ThemeChoice::ALL.map(ThemeChoice::as_str),
            ["system", "light", "dark"]
        );
    }

    #[test]
    fn an_unknown_name_is_refused() {
        for name in ["", "Dark", "sepia", " light"] {
            assert_eq!(name.parse::<ThemeChoice>(), Err(UnknownTheme(name.to_owned())));
        }
        assert_eq!(
            UnknownTheme("sepia".into()).to_string(),
            "unknown theme \"sepia\""
        );
    }

    #[test]
    fn an_unknown_stored_name_falls_back_to_the_system() {
        assert_eq!(ThemeChoice::from_name_or_default("dark"), ThemeChoice::Dark);
        assert_eq!(ThemeChoice::from_name_or_default("sepia"), ThemeChoice::System);
    }
}
