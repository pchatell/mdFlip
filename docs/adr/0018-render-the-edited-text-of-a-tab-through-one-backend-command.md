# 18. Render the edited text of a tab through one backend command

- Status: accepted
- Date: 2027-01-02
- Decision: #118
- Story: #27

## Context

The writer switches between preview and edit modes in one click or with Ctrl+E (#27). Back in preview, the view must show the text just edited, which is not saved. The preview HTML is only produced in Rust (ADR 0009, ADR 0012), in the open payloads, and the UI has no Markdown renderer. The owner chose option A in #118, over a command without the tab (relative images would become placeholders after an edit) and a renderer in the webview (two runtime dependencies, a second sanitizer, a different output).

## Decision

- New IPC command `render_document(id, content) -> string`: Rust renders `content` with `RenderPreview` (`ComrakRenderer`, `StdImageStore`) against the path the session holds for the tab `id`, and returns the sanitized HTML. Relative images resolve from the document's folder as on open.
- The command does not change the session: the text on disk and in the session stay as they were; saving belongs to #10.
- An unknown `id` gives an empty string.
- The UI keeps the mode (`preview` by default) and the edited text per tab, and calls the command when it returns to preview.

## Consequences

- No new dependency, plugin, capability, permission or CSP source.
- The preview of an edited text is the same as the preview of that text opened from disk.
- Each return to preview crosses IPC with the whole text and renders it; the "Preview ⇄ edit toggle < 100 ms" budget covers it. The UI skips the call when the text was not changed.
- The UI holds the edited text of each tab until it is saved (#10) or the tab is closed; closing a tab drops it, with no warning until the save story asks for one.
