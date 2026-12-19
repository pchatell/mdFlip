# 9. Render the opened document in Rust and return it with the content

- Status: accepted
- Date: 2026-12-19
- Decision: #68
- Story: #18

## Context

Story #18 shows an opened file as a rendered document. ADR 0002 chose `comrak` and `ammonia` behind a `MarkdownRenderer` port; ADR 0007 fixed the `open_document` contract without HTML. The owner chose option A in #68, over a separate `render_preview(content)` command (B, two round trips per open) and rendering in the webview with JS libraries (C, against ADR 0002).

## Decision

- Runtime dependencies of `mdflip-infrastructure`: `comrak` 1.x (`default-features = false`, CommonMark only for now) and `ammonia` 4.x (default allow-list). Dev dependency: `criterion` 0.8 for the `ComrakRenderer` 5,000-line benchmark (`crates/infrastructure/benches/render.rs`).
- Port `MarkdownRenderer` and value `RenderedHtml` in `application`, use case `RenderPreview`, adapter `ComrakRenderer` in `infrastructure`; every rendering goes through `ammonia`. An empty document renders to empty HTML, not an error.
- IPC: `open_document()` returns `{ path, fileName, content, html }`, where `html` is the sanitized rendering; the rest of ADR 0007 is unchanged. `open_recent_file(path)` (ADR 0008), which reopens a file "like `open_document`", returns the same payload. No new command, capabilities and CSP unchanged. The document is rendered before the session lock is taken.
- The UI injects only `html` with `{@html}`, and a document opens in preview mode.

## Consequences

- Rendering scenarios are fast `@core` tests against the real adapter.
- GFM extensions and `syntect` highlighting are enabled by their own stories, through comrak options and features.
- Re-rendering after an edit will need its own command, decided with the editing epic.
- Two barriers against scripts: `ammonia` and the `script-src 'self'` CSP.
