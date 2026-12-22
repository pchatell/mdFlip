# 12. One window with tabs, single instance

- Status: accepted
- Date: 2026-12-22
- Decision: #73
- Story: #91, #92, #12

## Context

MdFlip showed one document in one window (ADR 0006, ADR 0007). Readers keep several documents open, and the system can ask MdFlip to open a file while it runs. The owner chose tabs in a single window over one window per document, and option D in #73: one window with tabs, commands that name a document, and a launch channel.

## Decision

- One window, `main`. The session holds an ordered list of open documents, each with an `id`, and the displayed one. A canonical path is open at most once: opening it again shows its tab.
- Every open (dialog, recent files, link, drop, system) adds a tab. This replaces the in-place opening of links of ADR 0010.
- IPC: the open payload carries `id`; `follow_link(id, href)`, `show_document(id)` and `close_document(id)` name a document. An unknown `id` is ignored.
- Runtime dependency `tauri-plugin-single-instance` 2.x, registered first, used from Rust only. A second launch hands its arguments and working directory to the running process, then exits.
- The first Markdown path (`md`, `markdown`) of the arguments is opened, the others are ignored. A relative path is resolved against the launch's working directory.
- `watch_launches(onLaunch)` sends the document or the error of each launch to the UI through a Tauri channel.
- Capability `default` still covers `main` only and grants no permission. CSP unchanged.

## Delivery

- #91 delivers the session, the `id` of the open payload, `follow_link(id, href)` and `show_document(id)`. Ids are numbers given by the backend, from 1, never reused while the app runs. Files are compared by the canonical path the `FileStore` port gives (`std::fs::canonicalize` in `StdFileStore`: `.`, `..` and symbolic links resolved). Opening a file already open shows its tab, with the document that tab holds. `show_document(id)` returns nothing and sets the window title.
- #92 delivers `close_document(id)`; #12 delivers the single-instance plugin and `watch_launches`.

## Consequences

- One webview whatever the number of documents.
- Mode, reading position and unsaved changes are kept per document.
- The webview never chooses which file is opened at launch.
- Two documents side by side would need a new decision.
