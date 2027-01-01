//! MdFlip desktop app: the composition root.
//!
//! It opens the main window declared in `tauri.conf.json`, registers the
//! single-instance, dialog and opener plugins (used from Rust only) and the
//! IPC commands of `commands` and `launch`, keeps the settings in
//! `settings.json` in the app config folder, and opens the Markdown file the
//! launch names (`launch`). It loads the code highlighting grammars on a
//! background thread at startup.
//! The window's capability grants the webview no plugin permission.

// No console window next to the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod dialog;
mod launch;
mod opener;

use commands::{NoSettingsFolder, SettingsState};
use mdflip_application::Session;
use mdflip_infrastructure::JsonSettingsStore;
use std::sync::Mutex;
use tauri::Manager as _;

fn main() {
    if let Err(error) = run() {
        eprintln!("MdFlip failed to start: {error}");
        std::process::exit(1);
    }
}

/// Builds the app and runs its event loop until the last window closes.
fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        // First, so that a later launch hands over to the running process
        // before anything else starts (ADR 0014).
        .plugin(tauri_plugin_single_instance::init(launch::later))
        .plugin(tauri_plugin_dialog::init())
        .plugin(opener::plugin())
        .manage(Mutex::new(Session::new()))
        .manage(commands::OpenDialogGuard::default())
        .manage(launch::Launches::default())
        .setup(|app| {
            // The code highlighting grammars load off the main thread, while
            // the window opens (ADR 0015).
            std::thread::spawn(mdflip_infrastructure::warm_up_highlighting);
            let settings = match app.path().app_config_dir() {
                Ok(folder) => SettingsState::new(JsonSettingsStore::new(folder.join("settings.json"))),
                Err(error) => {
                    eprintln!("MdFlip: no config folder, settings are not kept: {error}");
                    SettingsState::new(NoSettingsFolder(error.to_string()))
                }
            };
            app.manage(settings);
            launch::first(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_document,
            commands::list_recent_files,
            commands::open_recent_file,
            commands::follow_link,
            commands::show_document,
            commands::close_document,
            commands::get_theme,
            commands::set_theme,
            launch::watch_launches
        ])
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    fn read_json(file: &str) -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        let text = std::fs::read_to_string(&path).expect("config file readable");
        serde_json::from_str(&text).expect("config file is valid JSON")
    }

    #[test]
    fn the_only_window_is_titled_mdflip() {
        let config = read_json("tauri.conf.json");
        let windows = config["app"]["windows"].as_array().expect("windows list");
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0]["label"], "main");
        assert_eq!(windows[0]["title"], "MdFlip");
    }

    #[test]
    fn the_csp_allows_only_the_app_itself() {
        let config = read_json("tauri.conf.json");
        let csp = config["app"]["security"]["csp"].as_str().expect("a CSP is set");
        assert!(csp.contains("default-src 'self'"));
        assert!(!csp.contains("unsafe-inline"));
        assert!(!csp.contains("unsafe-eval"));
        assert_eq!(config["app"]["withGlobalTauri"], false);
    }

    #[test]
    fn images_come_from_the_app_inlined_data_or_https_only() {
        // Decision #77 (ADR 0012): local images are inlined as `data:` URLs
        // by the backend, remote ones load over HTTPS only.
        let config = read_json("tauri.conf.json");
        let csp = config["app"]["security"]["csp"].as_str().expect("a CSP is set");
        let img_src = csp
            .split(';')
            .map(str::trim)
            .find(|directive| directive.starts_with("img-src "))
            .expect("an img-src directive");
        assert_eq!(img_src, "img-src 'self' data: https:");
    }

    #[test]
    fn the_installers_are_a_deb_and_an_msi() {
        let config = read_json("tauri.conf.json");
        assert_eq!(config["bundle"]["active"], true);
        assert_eq!(config["bundle"]["targets"], serde_json::json!(["deb", "msi"]));
    }

    #[test]
    fn the_system_menu_entry_has_a_name_an_icon_and_a_category() {
        let config = read_json("tauri.conf.json");
        assert_eq!(config["productName"], "MdFlip");
        assert_eq!(config["mainBinaryName"], "mdflip");
        assert_eq!(config["bundle"]["category"], "Productivity");
        let icons = config["bundle"]["icon"].as_array().expect("icon list");
        for icon in icons {
            let path =
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(icon.as_str().expect("icon path"));
            assert!(path.is_file(), "missing icon {}", path.display());
        }
        assert!(icons.iter().any(|icon| icon == "icons/icon.ico"));
    }

    #[test]
    fn the_msi_upgrade_code_is_pinned() {
        // A new upgrade code would install a second MdFlip next to the first
        // instead of replacing it, and uninstall would leave the old entry.
        let config = read_json("tauri.conf.json");
        assert_eq!(
            config["bundle"]["windows"]["wix"]["upgradeCode"],
            "af71dbfe-82c5-57a6-911c-c690ff403a56"
        );
    }

    #[test]
    fn markdown_files_are_associated_with_mdflip_as_a_viewer() {
        // The installers register MdFlip as a handler of `.md` and `.markdown`
        // (#36): a ProgId per extension in the `.msi`, `MimeType=` in the
        // `.deb` menu entry. The launch path of #12 opens the file.
        let config = read_json("tauri.conf.json");
        let associations = config["bundle"]["fileAssociations"]
            .as_array()
            .expect("file associations");
        assert_eq!(
            associations.len(),
            1,
            "one entry, so `MimeType=` lists text/markdown once"
        );
        let markdown = &associations[0];
        assert_eq!(markdown["ext"], serde_json::json!(["md", "markdown"]));
        assert_eq!(markdown["mimeType"], "text/markdown");
        assert_eq!(markdown["role"], "Viewer");
        assert_eq!(markdown["description"], "Markdown document");
    }

    #[test]
    fn the_deb_gives_markdown_files_the_mdflip_document_icon() {
        // Linux file managers take a file's icon from the MIME database, so
        // the `.deb` names an icon for text/markdown and installs it (#36).
        let config = read_json("tauri.conf.json");
        let files = config["bundle"]["linux"]["deb"]["files"]
            .as_object()
            .expect("deb files");
        let icon = "/usr/share/icons/hicolor/scalable/mimetypes/mdflip-markdown.svg";
        let mime = "/usr/share/mime/packages/mdflip.xml";
        assert_eq!(files.len(), 2);
        assert_eq!(files[icon], "icons/markdown-document.svg");
        assert_eq!(files[mime], "packaging/linux/mdflip-mime.xml");

        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let svg = std::fs::read_to_string(manifest.join("icons/markdown-document.svg"))
            .expect("document icon readable");
        assert!(svg.starts_with("<svg "), "the document icon is an SVG");
        let xml = std::fs::read_to_string(manifest.join("packaging/linux/mdflip-mime.xml"))
            .expect("MIME package readable");
        assert!(xml.contains(r#"<mime-type type="text/markdown">"#));
        assert!(
            xml.contains(r#"<icon name="mdflip-markdown"/>"#),
            "icon name matches the installed file"
        );
    }

    #[test]
    fn the_default_capability_grants_nothing() {
        let capability = read_json("capabilities/default.json");
        assert_eq!(capability["windows"], serde_json::json!(["main"]));
        assert_eq!(capability["permissions"], serde_json::json!([]));
    }
}
