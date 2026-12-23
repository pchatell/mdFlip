# 15. Edit the source with CodeMirror 6, loaded on demand, under the existing CSP

- Status: accepted
- Date: 2026-12-23
- Decision: #80
- Story: #28

## Context

Story #28 delivers a source editor with Markdown highlighting, undo/redo, line numbers and a typing latency under 16 ms on 5,000 lines. The architecture lists CodeMirror 6 in its stack, but the UI had no runtime dependency except `@tauri-apps/api`, and the CSP forbids inline styles. The mode switch belongs to #27 (reading 1 on #28). The owner chose option A in #80. The draft ADR of #80 was numbered 11, which was already taken.

## Decision

- Runtime dependencies of `ui`: `@codemirror/state`, `@codemirror/view`, `@codemirror/commands`, `@codemirror/language` and `@codemirror/lang-markdown`, all 6.x. Not the `codemirror` meta-package. `@lezer/highlight` 1.x, which `@codemirror/language` and `@codemirror/lang-markdown` already pull in (#80 lists it), is also declared, because the highlight style imports its `tags` and pnpm only resolves declared packages.
- The editor uses `markdownLanguage` (CommonMark plus GFM, like the preview), not `markdown()`: that one also bundles the HTML, CSS and JavaScript languages to highlight raw HTML, which the preview drops, and nearly doubles the chunk.
- CodeMirror is loaded with a dynamic `import()` from `ui/src/views/Editor.svelte` into its own chunk, outside the 150 kB gzip startup budget (about 105 kB gzip, measured for #28).
- CSP unchanged: CodeMirror injects its base theme through constructable stylesheets; highlight colours are classes (`md-heading`, `md-strong`, `md-link`, `md-code`, ...) given by a `HighlightStyle` and coloured by the static stylesheet `ui/src/views/editor.css`.
- The editor is a view in `ui/src/views` over a plain buffer model in `ui/src/core` (`EditorBuffer`: text and line count); no IPC command, no Rust change.
- Typing latency is measured by a `@ui` test with the browser Performance API, against the existing 16 ms budget: from each keystroke's `keydown` to the change applied by the editor and laid out, the median of twelve keystrokes, in Chromium and WebKit.
- Until #27 makes edit mode reachable, the `@ui` steps mount the editor alone on `ui/editor-harness.html`, which the Vite dev server serves and the build ignores.

## Consequences

- Search and the Mermaid mode add their own CodeMirror packages through their stories.
- An engine without constructable stylesheets would show an unstyled editor; the targets (WebView2, WebKitGTK ≥ 2.40) have them.
- Raw HTML inside a document is not highlighted as HTML.
- A document with one paragraph of thousands of lines is slower to type into (about 20 ms a keystroke on 5,000 lines): the Markdown parser reparses the whole paragraph at each change. The budget is measured on a document of ordinary blocks.
- Saving and re-rendering after an edit stay with their own stories.
