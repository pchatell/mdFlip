# 7. Opening a file: native dialog and read in Rust

- Status: accepted
- Date: 2026-12-19
- Decision: #60
- Story: #9

## Context

Story #9 opens a Markdown file through a native dialog. It is the first IPC command and the first plugin of the app, whose only capability grants nothing (ADR 0006). The owner chose option A in #60, over a dialog driven from JavaScript (B, which needs `dialog:allow-open` and a command taking any path) and a read through `tauri-plugin-fs` (C, which bypasses the Rust use cases).

## Decision

- Runtime dependencies: `tauri-plugin-dialog` 2.x (Rust, used from Rust only) and `@tauri-apps/api` 2.x (UI, `invoke` only).
- IPC command `open_document()`, no argument. It opens the native dialog with the filter "Markdown" = `md`, `markdown`, reads the chosen file through the `OpenDocument` use case (ports `FilePicker`, `FileStore`), sets the window title to `<file name> - MdFlip`, and returns `{ path, fileName, content }`, or `null` when the dialog is cancelled. Errors are `{ kind: "NotFound" | "CannotRead" | "NotUtf8", fileName }`.
- Capabilities: unchanged, `default` grants no permission. The dialog and the window title are driven from Rust. CSP unchanged.

## Consequences

- The webview cannot choose a path to read: only files picked by the user in the native dialog are read.
- Opening a file from another source (CLI argument, recent files) reuses `OpenDocument` with a path supplied by the backend, through a new command decided then.
- A JS-side dialog would need `dialog:allow-open` and a new decision.
- `tauri-plugin-dialog` pulls `tauri-plugin-fs` as a Rust library (for its `FilePath` type) and `rfd`. The fs plugin is not registered, so it exposes nothing to the webview.
- `@ui` scenarios mock the backend by installing `window.__TAURI_INTERNALS__`, the object `@tauri-apps/api` calls, so the real gateway runs against a fake `open_document`.
