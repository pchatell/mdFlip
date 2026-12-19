//! IPC commands: the only entry points of the UI into the backend.
//!
//! Contract decided in #60 (ADR 0007). Payloads are camelCase JSON.

use crate::dialog::DialogPicker;
use mdflip_application::{OpenDocument, OpenFailure, Session};
use mdflip_domain::{Document, DocumentError};
use mdflip_infrastructure::StdFileStore;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{State, WebviewWindow};

/// A document the user opened.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenedDocument {
    pub path: String,
    pub file_name: String,
    pub content: String,
}

impl From<&Document> for OpenedDocument {
    fn from(document: &Document) -> Self {
        Self {
            path: document.path().display().to_string(),
            file_name: document.file_name(),
            content: document.content().to_owned(),
        }
    }
}

/// Why the chosen file could not be opened.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OpenError {
    pub kind: ErrorKind,
    pub file_name: String,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub enum ErrorKind {
    NotFound,
    CannotRead,
    NotUtf8,
}

impl From<OpenFailure> for OpenError {
    fn from(failure: OpenFailure) -> Self {
        let kind = match failure.error {
            DocumentError::NotFound => ErrorKind::NotFound,
            DocumentError::CannotRead => ErrorKind::CannotRead,
            DocumentError::NotUtf8 => ErrorKind::NotUtf8,
        };
        Self {
            kind,
            file_name: failure.file_name(),
        }
    }
}

/// `open_document()`: shows the native open dialog filtered on Markdown,
/// reads the chosen file and sets the window title. Resolves to `null` when
/// the dialog is cancelled. On failure the displayed document is unchanged.
///
/// Async so that it runs off the main thread, which the blocking dialog
/// needs. The session lock also keeps a second dialog from opening.
#[tauri::command]
pub async fn open_document(
    window: WebviewWindow,
    session: State<'_, Mutex<Session>>,
) -> Result<Option<OpenedDocument>, OpenError> {
    let mut session = session.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let picker = DialogPicker::new(&window);
    let opened = OpenDocument::new(&picker, &StdFileStore)
        .execute(&mut session)
        .map_err(|failure| {
            eprintln!("MdFlip: {failure}");
            OpenError::from(failure)
        })?
        .map(OpenedDocument::from);
    if opened.is_some()
        && let Err(error) = window.set_title(&session.window_title())
    {
        eprintln!("MdFlip: cannot set the window title: {error}");
    }
    Ok(opened)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    #[test]
    fn an_opened_document_is_sent_as_camel_case_json() {
        let document = Document::new("docs/notes.md", "# Notes");
        let value = serde_json::to_value(OpenedDocument::from(&document)).unwrap();
        let path = PathBuf::from("docs/notes.md").display().to_string();
        assert_eq!(
            value,
            json!({ "path": path, "fileName": "notes.md", "content": "# Notes" })
        );
    }

    #[test]
    fn a_failure_is_sent_with_its_kind_and_file_name() {
        for (error, kind) in [
            (DocumentError::NotFound, "NotFound"),
            (DocumentError::CannotRead, "CannotRead"),
            (DocumentError::NotUtf8, "NotUtf8"),
        ] {
            let failure = OpenFailure {
                path: PathBuf::from("docs/locked.md"),
                error,
            };
            let value = serde_json::to_value(OpenError::from(failure)).unwrap();
            assert_eq!(value, json!({ "kind": kind, "fileName": "locked.md" }));
        }
    }
}
