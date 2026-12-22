# 10. Follow links from the preview through one backend command

- Status: accepted, amended by ADR 0013: a linked Markdown file opens in a new tab instead of replacing the document, and `follow_link` takes the `id` of the document the link was clicked in
- Date: 2026-12-19
- Decision: #78
- Story: #22

## Context

Story #22 makes preview links work: external URLs open in the system browser, anchors scroll to a heading, relative Markdown links open the target in MdFlip, and a missing target is reported. Nothing could open a URL, headings had no ids (the default `ammonia` allow-list strips `id`), and no command opened a document from a link. The owner chose option A in #78, over the `open` crate without the Tauri plugin (B), two commands with the classification in the UI (C), and an opener permission granted to the webview (D).

## Decision

- Runtime dependency of `mdflip` (app): `tauri-plugin-opener` 2.x, used from Rust only (`OpenerPlugin`, an adapter of the `ExternalOpener` port). Its script that opens links from the webview is turned off (`open_js_links_on_click(false)`). The webview gets no capability; `capabilities/default.json` stays empty.
- IPC: `follow_link(href)` returns `{ kind: "external" | "ignored" }` or `{ kind: "document", document: OpenedDocument }`; errors as `open_recent_file` (`NotFound`, `CannotRead`, `NotUtf8` with `fileName` and `path`). The backend classifies `href` itself.
- Only `http`, `https` and `mailto` leave the app. A relative `.md`/`.markdown` target resolves against the open document's directory and replaces it in the current window, like `open_document` (rendered, recorded in the recent files, window title). Anything else is ignored: other schemes, absolute paths, other files, anchors.
- Domain `LinkTarget` and `resolve_link`, use case `FollowLink`, port `ExternalOpener`, adapter in `app`.
- Rendering: each heading gets a GitHub-style `id` from its text, written by a `comrak` heading adapter (no empty anchor link inside the heading, unlike `header_id_prefix`). `ammonia` keeps `id` on `h1`–`h6` only, prefixed `user-content-` against DOM clobbering; the UI maps `#install` to `user-content-install`.
- The UI intercepts every click on a preview link (`preventDefault`, middle clicks too); anchors scroll in the UI without IPC. CSP unchanged.

## Consequences

- The webview never navigates and never holds an opener permission.
- Back navigation, multi-window and unsaved-edit prompts are left to later stories (editing epic, #12).
- A relative link may climb out of the document's folder (`../other.md`): it can only read a Markdown file, and only into the preview, like the open dialog.
- The external link scenario stays a fast `@core` test, with a recording `ExternalOpener`.
