# 15. Highlight code blocks with syntect classes

- Status: accepted
- Date: 2026-12-23
- Decision: #76, #100
- Story: #20
- Amends: ADR 0009, ADR 0013

## Context

Story #20 highlights fenced code blocks in the preview. ADR 0002 chose `syntect`; ADR 0009 kept comrak without it and fixed ammonia's default allow-list. The CSP forbids inline styles. With highlighting, rendering 5,000 lines no longer fits in 20 ms once the document holds code: about 0.08 to 0.1 ms per code line with `fancy-regex` (211 ms measured for 2,000 lines of Rust in #100, 159 ms for the benchmark of this story). The owner chose option A in #76 (comrak `syntect-fancy`, `hl-` classes, a class filter in ammonia) and option A in #100 (keep `fancy-regex`, a separate budget for highlighted code). The draft ADR of those issues was numbered 11, then 12; both numbers were taken by then.

## Decision

- `mdflip-infrastructure` enables the comrak feature `syntect-fancy` (syntect 5, default syntaxes, pure-Rust `fancy-regex`, no C toolchain). It also names `syntect` 5 itself, with no default features (`default-syntaxes`, `html`, `regex-fancy`): comrak does not re-export it, and the adapter needs its syntax set. The `syntect-fancy` feature adds `bincode`, `fancy-regex`, `syntect` and `yaml-rust` to `Cargo.lock`; Cargo unifies the direct `syntect` line with comrak's, so that line adds nothing more.
- A comrak syntax highlighter adapter, `CodeHighlighter`, writes `syntect` classes prefixed `hl-` (`ClassedHTMLGenerator`, `ClassStyle::SpacedPrefixed`), never inline styles. It is MdFlip's own adapter rather than comrak's `SyntectAdapter`, which highlights an unknown language as `Plain Text` spans, guesses a language from the first line of a block without one, and adds a `syntax-highlighting` class to `pre`.
- Unknown languages, plain text (`text`, `txt`) and blocks without a language render as plain escaped monospace code, `<pre><code class="language-…">` or `<pre><code>`, with no `hl-` token and no error.
- The syntax set loads once from syntect's precompiled dump (a `LazyLock`), forced on a background thread started with the app (`warm_up_highlighting`). Rendering does not need the warm-up; it only touches the syntax set for a block with a language.
- ammonia uses a `Builder` built once: the lists of ADR 0009, ADR 0010, ADR 0012 and ADR 0013, plus `class` on `span` and `code`, kept only for the classes MdFlip writes: on `span`, `image-placeholder` and `hl-` followed by letters, digits, `-` or `_`; on `code`, `language-…`. Other classes are removed, and the attribute with them when none is left. The image placeholder class is checked by the same filter, since ammonia cannot combine `allowed_classes` with `class` in the tag attributes.
- Colours come from `ui/src/views/preview.css`, through the code tokens of `docs/style-guide.md` (`--code-keyword`, `--code-string`, `--code-function`, `--code-constant`, `--code-comment`, `--code-tag`). No IPC, capability or CSP change.
- Performance: the 20 ms budget measures the 5,000-line prose document; a second criterion benchmark, 5,000 lines of which 2,000 are highlighted Rust code, has a budget of 300 ms.

## Consequences

- Highlighting is a `@core` scenario on the rendered HTML; the monospace font and the plain blocks are `@ui` checks, with the renderer's plain output pinned by unit tests.
- The theme epic swaps colours in CSS without a new render.
- A document heavy in code opens up to a few hundred milliseconds later than prose; rendering runs on a worker thread, so the window stays responsive.
- Moving to Oniguruma (`syntect-onig`) is a feature switch if that delay becomes a problem.
- Any later widening of the allow-list is still a sizing decision.
