# 2. Render Markdown in Rust, diagrams in the webview

- Status: accepted
- Date: 2026-12-18

## Context

Most acceptance criteria are about what a document renders to. Rendering in the webview would make each of them a browser test.

## Decision

Render Markdown to sanitized HTML in Rust (`comrak` with GFM, `ammonia`, `syntect` for code blocks) behind the `MarkdownRenderer` port. Mermaid has no reliable Rust implementation, so the backend emits `<pre class="mermaid">` blocks and the view renders them with `mermaid` (JS), loaded only when needed.

## Consequences

- Rendering scenarios run as fast `@core` tests, without a browser.
- Mermaid scenarios (rendering, syntax errors, themes) are `@ui` tests.
