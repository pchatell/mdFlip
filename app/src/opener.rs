//! [`ExternalOpener`] over `tauri-plugin-opener`, driven from Rust only: the
//! webview has no opener permission (ADR 0010).

use mdflip_application::{ExternalOpener, OpenerError};
use tauri::{AppHandle, Runtime};
use tauri_plugin_opener::OpenerExt as _;

/// The plugin, built without its script that opens links from the webview:
/// every link click goes through the `follow_link` command instead.
pub fn plugin<R: Runtime>() -> impl tauri::plugin::Plugin<R> {
    tauri_plugin_opener::Builder::new()
        .open_js_links_on_click(false)
        .build()
}

/// Opens URLs with the system's default program (browser, mail client).
pub struct OpenerPlugin<'a, R: Runtime> {
    app: &'a AppHandle<R>,
}

impl<'a, R: Runtime> OpenerPlugin<'a, R> {
    pub fn new(app: &'a AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> ExternalOpener for OpenerPlugin<'_, R> {
    fn open_url(&self, url: &str) -> Result<(), OpenerError> {
        self.app
            .opener()
            .open_url(url, None::<&str>)
            .map_err(|error| OpenerError(error.to_string()))
    }
}
