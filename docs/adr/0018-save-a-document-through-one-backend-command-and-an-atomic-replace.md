# 18. Save a document through one backend command, replacing the file atomically

- Status: accepted
- Date: 2027-01-02
- Decision: #117
- Story: #10

## Context

The writer saves the edited text of the displayed tab with Ctrl+S (#10), and sees an error when the file cannot be written. The text lives in the webview editor (ADR 0017); no IPC command wrote a file, and the `default` capability grants no file system permission. A new IPC command and file system write access are sizing (`CLAUDE.md`). The owner chose `1A+2B` in #117: the command of option 1A, and a temporary file renamed over the file (option 2B) instead of the recommended write in place (2A).

## Decision

- New IPC command `save_document(id, content) -> ()`, through the use case `SaveDocument` on the `Session` and a new port method `FileStore::write(path, text)`. Rust writes to the path it holds for the tab `id`; the webview never sends a path.
- Errors: `{ kind: "CannotWrite", fileName }` (new `DocumentError::CannotWrite`), and `{ kind: "NotFound", fileName: "" }` for an unknown `id`. A failed save leaves the session's text and the editor's text unchanged, and the tab dirty.
- `Document` knows its saved text (`has_changes`, `mark_saved`). The UI computes each tab's unsaved changes against the text last opened or saved (`Screen.edits`), and shows `•` after the file name of the view header or in place of the tab's close button, as in `docs/style-guide.md`. Ctrl+S saves the displayed tab when it has unsaved changes.
- `StdFileStore::write` writes a hidden temporary file next to the file (`.<name>.mdflip-save`, created new, flushed to disk, with the permissions of the old file), then renames it over the file: the file holds either its old text or the new one. A rename needs write access to the folder only, so the adapter first checks the file itself: it opens it for writing without truncating it (the system's answer for this user: mode bits on Linux, the read-only attribute on Windows) and refuses a file whose permissions are read-only (which root could otherwise replace). Either failure gives `CannotWrite` and leaves the file as it was. A symbolic link is resolved first, so its target is replaced and the link stays. A file deleted since it was opened is created again.

## Consequences

- No new dependency, plugin, capability, permission or CSP source.
- A crash or a full disk during a save leaves the file whole; at worst a `.<name>.mdflip-save` file stays next to it, removed by the next save.
- The new file gets the permissions of the old one, but the owner, ACLs and extended attributes a new file gets, and a hard link to the old file keeps the old text. A file the user may write in a folder they may not write cannot be saved (`CannotWrite`).
- On Windows a rename over a file another program holds open (antivirus, indexer) can fail; it is reported as `CannotWrite` and the next save retries.
- The preview is not refreshed by the save; the mode switch (#27) owns that, and feeds the editor's changes to the screen with `afterEdit`.
- The file watcher of #17 will see a rename over the file (a remove and a create), not a modification, and must tell MdFlip's own save from another program's.
