//! [`SettingsStore`] over one versioned JSON file (ADR 0008, ADR 0011):
//! `{ "version": 1, "recent_files": ["/abs/b.md", "/abs/a.md"], "theme": "dark" }`.

use mdflip_application::{SettingsError, SettingsStore};
use mdflip_domain::{RecentFiles, Settings, ThemeChoice};
use serde::{Deserialize, Deserializer, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Version written in the file. A breaking change of the format bumps it
/// and adds a migration.
const VERSION: u32 = 1;

/// The file layout. Every field has a default and unknown fields are
/// ignored, so older and newer files still load.
#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
struct SettingsFile {
    version: u32,
    recent_files: Vec<PathBuf>,
    /// `"light"`, `"dark"` or `"system"`. Added by #34 without a version
    /// bump: a missing field or any other value reads as `"system"`.
    #[serde(deserialize_with = "theme_or_default")]
    theme: String,
}

impl Default for SettingsFile {
    fn default() -> Self {
        Self {
            version: VERSION,
            recent_files: Vec::new(),
            theme: ThemeChoice::default().as_str().to_owned(),
        }
    }
}

/// Reads the theme field without ever failing the whole file: a value that
/// is not a string (a number, `null`) gives the default, so the recent
/// files are still loaded.
fn theme_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(value
        .as_str()
        .map_or(ThemeChoice::default(), ThemeChoice::from_name_or_default)
        .as_str()
        .to_owned())
}

/// Keeps the settings in one JSON file. The app uses `settings.json` in
/// its config folder.
#[derive(Debug, Clone)]
pub struct JsonSettingsStore {
    path: PathBuf,
}

impl JsonSettingsStore {
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn temp_path(&self) -> PathBuf {
        let mut name = self.path.file_name().unwrap_or_default().to_os_string();
        name.push(".tmp");
        self.path.with_file_name(name)
    }
}

impl SettingsStore for JsonSettingsStore {
    /// A missing, unreadable or corrupt file gives the defaults; the next
    /// save then overwrites it.
    fn load(&self) -> Settings {
        let file = fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<SettingsFile>(&bytes).ok())
            .unwrap_or_default();
        Settings {
            recent_files: RecentFiles::from_newest_first(file.recent_files),
            theme: ThemeChoice::from_name_or_default(&file.theme),
        }
    }

    /// Writes a temporary file next to the real one, then renames it over
    /// it, so that a crash never leaves a half-written file.
    fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
        let file = SettingsFile {
            version: VERSION,
            recent_files: settings.recent_files.iter().map(Path::to_path_buf).collect(),
            theme: settings.theme.as_str().to_owned(),
        };
        let fail = |error: &dyn std::fmt::Display| SettingsError(format!("{}: {error}", self.path.display()));
        let json = serde_json::to_vec_pretty(&file).map_err(|error| fail(&error))?;
        if let Some(folder) = self.path.parent().filter(|folder| !folder.as_os_str().is_empty()) {
            fs::create_dir_all(folder).map_err(|error| fail(&error))?;
        }
        let temp = self.temp_path();
        fs::write(&temp, json).map_err(|error| fail(&error))?;
        fs::rename(&temp, &self.path).map_err(|error| {
            let _ = fs::remove_file(&temp);
            fail(&error)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use tempfile::TempDir;

    fn recent(paths: &[&str]) -> Settings {
        Settings {
            recent_files: RecentFiles::from_newest_first(paths.iter().map(PathBuf::from)),
            ..Settings::default()
        }
    }

    fn write(store: &JsonSettingsStore, text: &str) {
        fs::create_dir_all(store.path().parent().unwrap()).unwrap();
        fs::write(store.path(), text).unwrap();
    }

    fn store(dir: &TempDir) -> JsonSettingsStore {
        JsonSettingsStore::new(dir.path().join("config").join("settings.json"))
    }

    #[test]
    fn no_file_gives_the_defaults() {
        let dir = TempDir::new().unwrap();
        assert_eq!(store(&dir).load(), Settings::default());
    }

    #[test]
    fn saved_settings_load_back() {
        let dir = TempDir::new().unwrap();
        let store = store(&dir);
        let settings = recent(&["/docs/b.md", "/docs/a.md"]);
        store.save(&settings).unwrap();
        assert_eq!(store.load(), settings);
        assert!(!store.temp_path().exists(), "no temporary file is left");
    }

    #[test]
    fn the_file_is_versioned_json_newest_first() {
        let dir = TempDir::new().unwrap();
        let store = store(&dir);
        store.save(&recent(&["/docs/b.md", "/docs/a.md"])).unwrap();
        let value: Value = serde_json::from_slice(&fs::read(store.path()).unwrap()).unwrap();
        assert_eq!(
            value,
            json!({ "version": 1, "recent_files": ["/docs/b.md", "/docs/a.md"], "theme": "system" })
        );
    }

    #[test]
    fn missing_fields_take_their_default_and_unknown_fields_are_ignored() {
        let dir = TempDir::new().unwrap();
        let store = store(&dir);
        fs::create_dir_all(store.path().parent().unwrap()).unwrap();
        fs::write(store.path(), r#"{ "version": 1 }"#).unwrap();
        assert_eq!(store.load(), Settings::default());

        fs::write(store.path(), r#"{ "colour": "red", "recent_files": ["/a.md"] }"#).unwrap();
        assert_eq!(store.load(), recent(&["/a.md"]));
    }

    #[test]
    fn a_chosen_theme_loads_back_with_the_recent_files() {
        let dir = TempDir::new().unwrap();
        let store = store(&dir);
        for theme in ThemeChoice::ALL {
            let settings = Settings {
                theme,
                ..recent(&["/docs/a.md"])
            };
            store.save(&settings).unwrap();
            assert_eq!(JsonSettingsStore::new(store.path()).load(), settings);
            let value: Value = serde_json::from_slice(&fs::read(store.path()).unwrap()).unwrap();
            assert_eq!(value["theme"], theme.as_str());
            assert_eq!(value["version"], 1);
        }
    }

    #[test]
    fn a_file_without_a_theme_follows_the_system() {
        let dir = TempDir::new().unwrap();
        let store = store(&dir);
        write(&store, r#"{ "version": 1, "recent_files": ["/a.md"] }"#);
        let settings = store.load();
        assert_eq!(settings.theme, ThemeChoice::System);
        assert_eq!(settings, recent(&["/a.md"]));
    }

    #[test]
    fn an_unknown_theme_follows_the_system_and_keeps_the_recent_files() {
        let dir = TempDir::new().unwrap();
        let store = store(&dir);
        for theme in [r#""sepia""#, r#""Dark""#, "3", "null", r#"["dark"]"#] {
            write(
                &store,
                &format!(r#"{{ "recent_files": ["/a.md"], "theme": {theme} }}"#),
            );
            assert_eq!(store.load(), recent(&["/a.md"]), "theme {theme}");
        }
        write(&store, r#"{ "theme": "light" }"#);
        assert_eq!(store.load().theme, ThemeChoice::Light);
    }

    #[test]
    fn a_corrupt_file_gives_the_defaults_and_is_overwritten() {
        let dir = TempDir::new().unwrap();
        let store = store(&dir);
        fs::create_dir_all(store.path().parent().unwrap()).unwrap();
        fs::write(store.path(), "{ not json").unwrap();
        assert_eq!(store.load(), Settings::default());

        store.save(&recent(&["/a.md"])).unwrap();
        assert_eq!(store.load(), recent(&["/a.md"]));
    }

    #[test]
    fn a_stored_list_is_cleaned_on_load() {
        let dir = TempDir::new().unwrap();
        let store = store(&dir);
        let many: Vec<String> = (1..=12).map(|n| format!("/{n}.md")).collect();
        fs::create_dir_all(store.path().parent().unwrap()).unwrap();
        fs::write(store.path(), json!({ "recent_files": many }).to_string()).unwrap();
        assert_eq!(store.load().recent_files.len(), RecentFiles::CAPACITY);
    }

    #[test]
    fn a_save_that_cannot_write_is_an_error() {
        let dir = TempDir::new().unwrap();
        let blocker = dir.path().join("file");
        fs::write(&blocker, "").unwrap();
        let store = JsonSettingsStore::new(blocker.join("settings.json"));
        let error = store.save(&Settings::default()).unwrap_err();
        assert!(error.0.contains("settings.json"), "{error}");
    }
}
