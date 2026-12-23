//! Launches of MdFlip (#12, ADR 0014): the Markdown file named by the
//! command line, a double-click or "Open with" opens in a tab of the one
//! window.
//!
//! The first launch reads its own arguments. A later launch is handed over
//! by `tauri-plugin-single-instance` to the running process, which brings
//! its window to the front; the later process then exits. Each launch that
//! names a Markdown file gives a [`LaunchPayload`], sent to the UI through
//! `watch_launches`. A launch that happens before the UI subscribes, the
//! first one always, waits in [`Launches`] until it does.

use crate::commands::{OpenedDocument, PathOpenError, SettingsState, show};
use mdflip_application::{OpenFromLaunch, Session};
use mdflip_infrastructure::StdFileStore;
use serde::Serialize;
use std::ffi::OsString;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager as _, State};

/// What a launch did, sent as `{ status: "opened", document }` or
/// `{ status: "failed", error: { kind, fileName, path } }`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum LaunchPayload {
    Opened { document: OpenedDocument },
    Failed { error: PathOpenError },
}

/// Hands a launch to the UI; an error when it could not.
type Sink = Box<dyn Fn(&LaunchPayload) -> Result<(), String> + Send>;

/// The launches not yet seen by the UI, and where to send the next ones.
#[derive(Default)]
pub struct Launches(Mutex<Queue>);

#[derive(Default)]
struct Queue {
    sink: Option<Sink>,
    pending: Vec<LaunchPayload>,
}

impl Launches {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sends `payload` to the UI, or keeps it until the UI subscribes, or
    /// subscribes again when the send fails.
    fn deliver(&self, payload: LaunchPayload) {
        let mut queue = self.lock();
        let sent = queue.sink.as_ref().map(|sink| sink(&payload));
        match sent {
            Some(Ok(())) => {}
            Some(Err(error)) => {
                eprintln!("MdFlip: cannot send a launch to the window: {error}");
                queue.pending.push(payload);
            }
            None => queue.pending.push(payload),
        }
    }

    /// Sends the next launches to `sink`, and at once those that waited,
    /// in the order they happened. Replaces an earlier subscription.
    fn watch(&self, sink: Sink) {
        let mut queue = self.lock();
        let mut kept = Vec::new();
        for payload in std::mem::take(&mut queue.pending) {
            if let Err(error) = sink(&payload) {
                eprintln!("MdFlip: cannot send a launch to the window: {error}");
                kept.push(payload);
            }
        }
        queue.pending = kept;
        queue.sink = Some(sink);
    }
}

/// `watch_launches(onLaunch)`: sends each launch to `onLaunch`, those that
/// happened before this call first.
// Tauri hands `State` and the channel over by value.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn watch_launches(launches: State<'_, Launches>, on_launch: Channel<LaunchPayload>) {
    launches.watch(Box::new(move |payload| {
        on_launch.send(payload.clone()).map_err(|error| error.to_string())
    }));
}

/// The first launch: the arguments and working directory of this process.
pub fn first(app: &AppHandle) {
    let cwd = std::env::current_dir().unwrap_or_default();
    open(app, std::env::args_os().skip(1), &cwd);
}

/// A later launch, handed over by the single instance with its arguments,
/// the program name first, and its working directory: opens its file, then
/// brings the window to the front.
// The single-instance callback hands its arguments over by value.
#[allow(clippy::needless_pass_by_value)]
pub fn later(app: &AppHandle, argv: Vec<String>, cwd: String) {
    open(app, argv.into_iter().skip(1), Path::new(&cwd));
    if let Some(window) = app.get_webview_window("main") {
        for result in [window.unminimize(), window.show(), window.set_focus()] {
            if let Err(error) = result {
                eprintln!("MdFlip: cannot bring the window to the front: {error}");
            }
        }
    }
}

/// Opens the file a launch names, if any, in a tab, like `open_document`:
/// rendered, recorded in the recent files, window title. Then sends it, or
/// its error, to the UI.
fn open<I>(app: &AppHandle, args: I, cwd: &Path)
where
    I: IntoIterator,
    I::Item: Into<OsString>,
{
    let Some(read) = OpenFromLaunch::new(&StdFileStore).execute(args, cwd) else {
        return;
    };
    let payload = match read {
        Ok(chosen) => {
            // A launch handed over while the app is still starting, before
            // its settings and window exist, cannot be shown.
            let (Some(window), Some(session), Some(settings)) = (
                app.get_webview_window("main"),
                app.try_state::<Mutex<Session>>(),
                app.try_state::<SettingsState>(),
            ) else {
                eprintln!("MdFlip: the window is not ready, launch ignored");
                return;
            };
            LaunchPayload::Opened {
                document: show(&window, &session, &settings, chosen),
            }
        }
        Err(failure) => {
            eprintln!("MdFlip: {failure}");
            LaunchPayload::Failed {
                error: failure.into(),
            }
        }
    };
    if let Some(launches) = app.try_state::<Launches>() {
        launches.deliver(payload);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdflip_application::OpenFailure;
    use mdflip_domain::DocumentError;
    use serde_json::json;
    use std::path::PathBuf;
    use std::sync::Arc;

    fn failed(name: &str) -> LaunchPayload {
        LaunchPayload::Failed {
            error: OpenFailure {
                path: PathBuf::from(name),
                error: DocumentError::NotFound,
            }
            .into(),
        }
    }

    /// A sink that records the file names it was sent, or refuses them.
    fn recorder(refuse: bool) -> (Sink, Arc<Mutex<Vec<String>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink_seen = Arc::clone(&seen);
        let sink: Sink = Box::new(move |payload| {
            if refuse {
                return Err("closed".into());
            }
            let LaunchPayload::Failed { error } = payload else {
                panic!("unexpected payload");
            };
            sink_seen.lock().unwrap().push(error.file_name.clone());
            Ok(())
        });
        (sink, seen)
    }

    #[test]
    fn a_launch_waits_until_the_ui_subscribes() {
        let launches = Launches::default();
        launches.deliver(failed("a.md"));
        launches.deliver(failed("b.md"));
        let (sink, seen) = recorder(false);
        launches.watch(sink);
        assert_eq!(*seen.lock().unwrap(), ["a.md", "b.md"]);
        launches.deliver(failed("c.md"));
        assert_eq!(*seen.lock().unwrap(), ["a.md", "b.md", "c.md"]);
        assert!(launches.lock().pending.is_empty());
    }

    #[test]
    fn a_launch_the_ui_cannot_take_waits_for_the_next_subscription() {
        let launches = Launches::default();
        let (closed, _) = recorder(true);
        launches.watch(closed);
        launches.deliver(failed("a.md"));
        let (sink, seen) = recorder(false);
        launches.watch(sink);
        assert_eq!(*seen.lock().unwrap(), ["a.md"]);
    }

    #[test]
    fn a_launch_is_sent_with_its_status() {
        assert_eq!(
            serde_json::to_value(failed("docs/missing.md")).unwrap(),
            json!({
                "status": "failed",
                "error": {
                    "kind": "NotFound",
                    "fileName": "missing.md",
                    "path": PathBuf::from("docs/missing.md").display().to_string()
                }
            })
        );
        let document = OpenedDocument {
            id: 2,
            path: "a.md".into(),
            file_name: "a.md".into(),
            content: "# A".into(),
            html: "<h1>A</h1>".into(),
        };
        assert_eq!(
            serde_json::to_value(LaunchPayload::Opened { document }).unwrap(),
            json!({
                "status": "opened",
                "document": { "id": 2, "path": "a.md", "fileName": "a.md", "content": "# A", "html": "<h1>A</h1>" }
            })
        );
    }
}
