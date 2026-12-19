# 8. Settings persisted as one versioned JSON file

- Status: accepted
- Date: 2026-12-19
- Decision: #56
- Story: #16

## Context

Recent files (#16), and later the theme preference, must survive restarts. The UI needs IPC commands to list and reopen recent files. The owner chose option A in #56, over one file per setting (B) and `tauri-plugin-store` (C, a new dependency and new capabilities that bypass the `SettingsStore` port).

## Decision

- `JsonSettingsStore` (infrastructure) implements the `SettingsStore` port (application) with one file, `settings.json`, in Tauri's `app_config_dir()`: `{ "version": 1, "recent_files": [<absolute path>, ...] }`, newest first, at most 10 entries. A missing file or field gives the default, unknown fields are ignored, and a corrupt file gives the defaults and is overwritten on the next save. Writes are atomic: a temporary file `settings.json.tmp`, then a rename. Only paths are stored, never content.
- The domain keeps the rules in `RecentFiles`: a reopened file moves to the top, never twice, 10 at most. A list read back from the file is cleaned the same way.
- New IPC commands:
  - `list_recent_files() -> string[]`, absolute paths, newest first.
  - `open_recent_file(path) -> { path, fileName, content }`, or the error `{ kind: "NotFound" | "CannotRead" | "NotUtf8", fileName, path }`. A `NotFound` file is removed from the list. Only a path of the list is read: any other path is answered `NotFound` without touching the disk, so the webview still cannot choose a file to read (ADR 0007).
- Every successful open (`open_document`, `open_recent_file`) records the path in the backend. A failed save is logged and does not fail the open.
- `serde` and `serde_json`, already in the dependency tree through Tauri, become direct dependencies of `mdflip-infrastructure`.

## Consequences

- No new dependency, Tauri capability, permission or CSP source.
- Future settings add optional fields to the same file. A breaking change bumps `version` and adds a migration.
- The error of `open_recent_file` adds `path` to the `open_document` error, so the UI handles both with the same reader.
- Without a config folder (no home directory), the app runs but remembers nothing.
