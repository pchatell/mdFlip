# 13. Render GFM extensions with an inert task checkbox in the sanitizer

- Status: accepted
- Date: 2026-12-22
- Decision: #75
- Story: #19
- Amends: ADR 0009

## Context

Story #19 renders GitHub Flavored Markdown tables, task lists, strikethrough and autolinks. comrak renders a task item as `<input type="checkbox" disabled>`, which ammonia's default allow-list, fixed by ADR 0009, removes. Tables (with `align`), `del` and autolinks already pass the default list. The owner chose option A in #75, over replacing the task markers with text glyphs (B).

## Decision

- `ComrakRenderer` enables the comrak extensions `table`, `tasklist`, `strikethrough` and `autolink`. Footnotes, shortcodes and the other extensions stay off. Raw HTML stays dropped (`unsafe` off).
- `ammonia` uses a `Builder` built once: the default allow-list, `id` on headings (ADR 0010), plus the tag `input` keeping only `checked`, with `type="checkbox"` and `disabled` always set by the sanitizer, whatever the input came with. Nothing else is added.
- No IPC, capability or CSP change.

## Consequences

- Task lists show as standard read-only checkboxes. Clicking one changes neither the screen nor the file.
- Any later widening of the allow-list is still a sizing decision.
- Three barriers against scripts remain: comrak drops raw HTML, ammonia sanitizes, and the CSP forbids inline scripts.
