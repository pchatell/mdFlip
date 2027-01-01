# 16. Draw Mermaid diagrams with mermaid 12 in the view, inline styles allowed

- Status: accepted
- Date: 2027-01-01
- Decision: #102, #105
- Story: #24
- Amends: ADR 0006 (CSP), ADR 0009 and ADR 0015 (sanitizer allow-list)

## Context

Story #24 draws Mermaid code blocks as diagrams, offline. ADR 0002 has the backend emit `<pre class="mermaid">` blocks for the view to render with `mermaid` (JS), loaded only when needed. Mermaid lays a diagram out in the page, setting `style` attributes and a `<style>` element, which the CSP `style-src 'self'` blocked: diagrams came out with wrong sizes (measured in #105). The startup budget summed every JS file of the build, lazy chunks included. The owner chose option A in #102 (mermaid 12, the `mermaid` class in ammonia) and options A and D in #105 (inline styles allowed, the budget measures the entry chunk). The draft of #102 was numbered 15, which ADR 0015 took meanwhile.

## Decision

- Runtime dependency of `ui`: `mermaid` 12.x, imported with a dynamic `import()` only when the preview contains `pre.mermaid`. Vite puts it in its own chunks, bundled in the app, so it works offline.
- The renderer turns a `mermaid` fence into `<pre class="mermaid">` with the source escaped, through a comrak `codefence_renderers` adapter (`MermaidBlock`); ammonia keeps the `mermaid` class on `pre` only.
- Mermaid runs with `startOnLoad: false`, `securityLevel: 'strict'` and its default theme; each block is rendered in document order with a unique id (`mermaid-diagram-<n>`), one render at a time, and its SVG is put into the block as Mermaid returns it. A diagram Mermaid cannot draw keeps its source (reporting the error is story #25).
- The CSP allows inline styles (`style-src 'self' 'unsafe-inline'`); scripts stay `'self'` only, with no `unsafe-eval`, and the preview HTML still carries no style (ammonia).
- The startup budget measures the entry chunk that `index.html` loads (`ui/dist/assets/index-*.js`, still 150 kB gzip); the lazy Mermaid size is reported, not budgeted.

## Consequences

- Diagrams are laid out exactly as Mermaid draws them, in Chromium (WebView2) and WebKit: on the production build under this CSP, the same `viewBox` as without a CSP, and no CSP violation.
- The view inserts Mermaid's SVG with `innerHTML` and no sanitizer of its own: the only safety is `securityLevel: 'strict'`, under which Mermaid sanitizes labels with DOMPurify. Any later change to `MERMAID_CONFIG` must keep `strict`; its unit test pins it.
- A rejected render can leave Mermaid's temporary `#d<id>` element in `document.body` for the session; it is not visible to the reader, and story #25, which reports render errors, removes it.
- A crafted Mermaid label can inject CSS, not script, in the window: attribute-selector probing and `url()` beacons, which `img-src https:` already allows for plain Markdown images (ADR 0012).
- The first diagram of a session loads about 650 kB gzip of JS on demand (Mermaid's core, the ELK layout and the diagram type's chunk); the entry chunk grows by about 1 kB.
- A static chunk split off the entry would not be counted by the budget; Vite's build output shows one.
- Theme adaptation and syntax error reporting (#25) build on the same drawer.
