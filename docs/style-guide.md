# MdFlip style guide

The visual reference for MdFlip: reading column, typography, colours, spacing and the few controls on screen. Story #32 ("Read in a clean, elegant layout") asserts against it, and every story that draws something on screen follows it.

The spirit is Typora's default look: the document is the interface. One calm column of text, generous white space, quiet colours, no visible chrome beyond what is needed right now.

All sizes are in `rem` against a root of 16 px, so the guide also gives pixel values for tests. Every colour and font value below becomes a CSS custom property in `ui/src/views/theme.css` when story #32 is developed (section [Tokens](#tokens)).

## Principles

1. **Content first.** Nothing on screen competes with the text. Controls are small, muted and few.
2. **One reading column.** Text never spans the whole window, and never forces horizontal scrolling of the page.
3. **Hierarchy through size and weight, not colour.** One accent colour, used only for links, focus, the caret and checkboxes.
4. **System fonts only.** No font file is shipped and none is fetched: the CSP allows only `'self'`, and bundling a font is a size and licensing choice that needs its own decision.
5. **Readable for everyone.** Every text colour meets WCAG AA (4.5:1) on its background, checked in [Colours](#colours).

## Layout

| Property | Value | Pixels |
| --- | --- | --- |
| Reading column max width (content box) | `46rem` | 736 px, about 75 characters per line |
| Column position | centred: `margin-inline: auto` | left and right margins equal, ±1 px |
| Column padding, window ≥ 640 px wide | `3rem 2.5rem 6rem` (top, sides, bottom) | 48 / 40 / 96 px |
| Column padding, window < 640 px wide | `2rem 1.25rem 4rem` | 32 / 20 / 64 px |
| Toolbar height | `2.5rem` | 40 px |
| Minimum window width supported | 400 px | |

Rules:

- The page never scrolls horizontally, from 400 px wide upwards. Long words and URLs wrap (`overflow-wrap: anywhere` on paragraphs and list items).
- Wide content scrolls **inside its own box**: code blocks, tables and Mermaid diagrams get `overflow-x: auto`. Images shrink (`max-width: 100%`).
- The document scrolls under a fixed toolbar; the scrollbar belongs to the document area, not the window.

## Typography

### Font stacks

| Token | Stack | Use |
| --- | --- | --- |
| `--font-text` | `"Segoe UI Variable Text", "Segoe UI", "Noto Sans", Ubuntu, Cantarell, "DejaVu Sans", system-ui, sans-serif` | Body text, headings, interface |
| `--font-code` | `"Cascadia Mono", "Cascadia Code", "JetBrains Mono", "Fira Code", "DejaVu Sans Mono", ui-monospace, Consolas, monospace` | Inline code, code blocks, the editor |

Windows renders Segoe UI; Linux renders Noto Sans, Ubuntu or Cantarell depending on the desktop. Font ligatures are off in code (`font-variant-ligatures: none`) so the source reads exactly as typed.

### Body text

| Property | Value |
| --- | --- |
| Size | `1rem` (16 px) |
| Line height | `1.7` (27.2 px) |
| Weight | 400 |
| Colour | `--color-text` |
| Paragraph spacing | `margin: 0 0 1.1em` |
| Font smoothing | browser default (no `-webkit-font-smoothing` override) |

### Headings

All headings: weight 600, line height `1.3`, colour `--color-text`, `margin: 1.8em 0 0.6em`. The first element of the document has `margin-top: 0`.

| Level | Size | Pixels | Extra |
| --- | --- | --- | --- |
| `h1` | `2rem` | 32 px | weight 700, `padding-bottom: 0.3em`, bottom border 1 px `--color-border` |
| `h2` | `1.5rem` | 24 px | `padding-bottom: 0.3em`, bottom border 1 px `--color-border` |
| `h3` | `1.25rem` | 20 px | |
| `h4` | `1.0625rem` | 17 px | |
| `h5` | `1rem` | 16 px | |
| `h6` | `0.9375rem` | 15 px | colour `--color-muted` |

Letter spacing: `-0.01em` on `h1` and `h2`, normal elsewhere.

### Links

Colour `--color-accent`, no underline. On hover and keyboard focus: underline, `text-underline-offset: 0.2em`. Visited links keep the same colour.

### Emphasis

`strong` is weight 600. `em` is italic. `del` (GFM strikethrough) uses `--color-muted`. `mark` uses `--color-highlight` as background.

### Lists

| Property | Value |
| --- | --- |
| Indent | `padding-left: 1.6em` |
| Item spacing | `margin: 0.3em 0` |
| Nested list spacing | `margin: 0.3em 0 0` |
| Markers | `disc`, then `circle`, then `square`; numbers for ordered lists; marker colour `--color-muted` |
| Task lists (GFM) | no marker; native checkbox, `margin-right: 0.5em`, `accent-color: var(--color-accent)`; read only in preview |

### Block quotes

| Property | Value |
| --- | --- |
| Left border | `3px solid var(--color-quote-border)` |
| Padding | `0 0 0 1.1em` |
| Margin | `0 0 1.1em` |
| Text colour | `--color-muted` |
| Font style | normal (not italic) |

Nested quotes add their own border and padding.

### Inline code

| Property | Value |
| --- | --- |
| Font | `--font-code`, size `0.875em` |
| Background | `--color-code-background` |
| Padding | `0.15em 0.35em` |
| Border radius | `4px` |
| Colour | `--color-text` |

### Code blocks

| Property | Value |
| --- | --- |
| Font | `--font-code`, size `0.875rem` (14 px), line height `1.55` |
| Background | `--color-surface` |
| Border | none |
| Border radius | `6px` |
| Padding | `1rem 1.25rem` |
| Margin | `0 0 1.1em` |
| Overflow | `overflow-x: auto`; lines do not wrap |
| Tab size | `4` |

Syntax colours are in [Code highlighting](#code-highlighting).

### Tables

| Property | Value |
| --- | --- |
| Width | as wide as the content, never wider than the column; scrolls horizontally inside itself (`display: block; overflow-x: auto` on the table) |
| Border collapse | `collapse` |
| Cell padding | `0.45rem 0.9rem` |
| Cell border | `1px solid var(--color-border)` |
| Header row | weight 600, background `--color-surface` |
| Even body rows | background `--color-row-alt` |
| Font size | `0.9375rem` (15 px), line height `1.5` |
| Alignment | from the GFM alignment row; default left |
| Margin | `0 0 1.1em` |

### Rules, images, footnotes

- `hr`: no border, `height: 1px`, background `--color-border`, `margin: 2.2em 0`.
- Images: `max-width: 100%`, `height: auto`, `display: block`, `margin: 1.5em auto`, `border-radius: 4px`.
- Footnotes (GFM): size `0.875rem`, colour `--color-muted`, separated from the text by an `hr`.

### Mermaid diagrams

Centred in the column, `margin: 1.5em 0`, `overflow-x: auto`. The diagram uses the `base` Mermaid theme with `fontFamily` set to `--font-text` and colours taken from the tokens (`primaryColor: --color-surface`, `primaryBorderColor: --color-border`, `lineColor: --color-muted`, `primaryTextColor: --color-text`). Syntax errors (story #25) use `--color-error` and `--color-error-background`.

## Interface

The window shows exactly two controls when a document is open: the **file name** and the **mode toggle**. Everything else (open, save, recent files) lives in keyboard shortcuts and the native menu.

| Element | Style |
| --- | --- |
| Toolbar | height `2.5rem`, background `--color-background`, no border; a 1 px `--color-border` bottom border appears only once the document is scrolled |
| File name | centred in the toolbar, `0.8125rem` (13 px), weight 500, colour `--color-muted`; a `•` after it when there are unsaved changes |
| Mode toggle | right side of the toolbar, `1rem` from the edge; a text button `Edit` / `Preview`, `0.8125rem`, colour `--color-muted`, no border, no background; on hover colour `--color-text` and background `--color-surface`, radius `4px`, padding `0.25rem 0.6rem` |
| Focus ring (all controls) | `outline: 2px solid var(--color-accent)`, `outline-offset: 2px`, on `:focus-visible` only |
| Empty state | the column shows one line, "Open a Markdown file to read it.", in `--color-muted`, vertically centred |
| Error banner | `0.75rem 1rem` padding, radius `6px`, border 1 px `--color-error`, text `--color-error`, background `--color-error-background` |

### Editor (edit mode)

The editor uses the same column, the same padding and the same width as the preview, so switching modes does not move the text block. Text is `--font-code` at `0.9375rem` (15 px), line height `1.7`. No line numbers, no gutter, no active line highlight. The caret is `--color-accent`; the selection is `--color-selection`. Markdown and Mermaid token colours come from [Code highlighting](#code-highlighting); headings in the source are weight 600.

### Motion

Only colour and background transitions, `120ms ease-out`. No animated layout. `prefers-reduced-motion: reduce` turns every transition off.

## Colours

### Light theme (default)

| Token | Value | Use | Contrast |
| --- | --- | --- | --- |
| `--color-background` | `#ffffff` | window, column | |
| `--color-text` | `#1f2328` | body, headings | 15.8:1 |
| `--color-muted` | `#59636e` | quotes, file name, toggle, h6 | 6.1:1 |
| `--color-accent` | `#2f62b3` | links, focus, caret, checkboxes | 6.0:1 |
| `--color-border` | `#d8dee4` | h1/h2 rule, table borders, hr | |
| `--color-quote-border` | `#d0d7de` | block quote bar | |
| `--color-surface` | `#f6f8fa` | code blocks, table header, hover | text 14.8:1 |
| `--color-code-background` | `#eff1f3` | inline code | |
| `--color-row-alt` | `#fafbfc` | even table rows | |
| `--color-highlight` | `#fff3b0` | `mark` | |
| `--color-selection` | `#cfe0fb` | text selection | |
| `--color-error` | `#b42318` | error text and border | 6.6:1 |
| `--color-error-background` | `#fef3f2` | error banner | |

### Dark theme

For stories #33 ("Follow the system light or dark theme"), #34 and #26. Story #32 delivers the light theme only, but the tokens are named so the dark theme only swaps values under `[data-theme="dark"]`.

| Token | Value | Contrast |
| --- | --- | --- |
| `--color-background` | `#1c1d21` | |
| `--color-text` | `#e3e4e8` | 13.3:1 |
| `--color-muted` | `#9a9ca5` | 6.2:1 |
| `--color-accent` | `#7aa7f0` | 6.9:1 |
| `--color-border` | `#33353b` | |
| `--color-quote-border` | `#3d4047` | |
| `--color-surface` | `#25262b` | text 11.9:1 |
| `--color-code-background` | `#2c2e33` | |
| `--color-row-alt` | `#212226` | |
| `--color-highlight` | `#5c4d14` | |
| `--color-selection` | `#2d4a77` | |
| `--color-error` | `#f2867b` | 6.8:1 |
| `--color-error-background` | `#3a1f1d` | |

Mermaid uses the same `base` theme with the dark token values (story #26).

## Code highlighting

The CSP forbids inline styles, so highlighted code must carry **classes, not `style` attributes**: `syntect` emits class names (`ClassedHTMLGenerator`, `ClassStyle::SpacedPrefixed { prefix: "hl-" }`) and the colours live in a stylesheet. The editor maps its tokens to the same colours.

| Token | Light | Dark | Examples |
| --- | --- | --- | --- |
| `--code-keyword` | `#cf222e` | `#ff7b72` | `fn`, `if`, `return` |
| `--code-string` | `#0a3069` | `#a5d6ff` | string literals |
| `--code-function` | `#8250df` | `#d2a8ff` | function and type names |
| `--code-constant` | `#0550ae` | `#79c0ff` | numbers, booleans, constants |
| `--code-comment` | `#59636e` | `#8b949e` | comments, italic |
| `--code-tag` | `#116329` | `#7ee787` | HTML tags, Markdown heading marks in the editor |

All six pass 4.5:1 on `--color-surface` in both themes.

## Tokens

The tokens to put in `ui/src/views/theme.css`, replacing the placeholder values there:

```css
:root {
  --reading-width: 46rem;
  --toolbar-height: 2.5rem;
  --font-text: "Segoe UI Variable Text", "Segoe UI", "Noto Sans", Ubuntu, Cantarell,
    "DejaVu Sans", system-ui, sans-serif;
  --font-code: "Cascadia Mono", "Cascadia Code", "JetBrains Mono", "Fira Code",
    "DejaVu Sans Mono", ui-monospace, Consolas, monospace;
  --line-height-text: 1.7;
  --space-block: 1.1em;

  --color-background: #ffffff;
  --color-text: #1f2328;
  --color-muted: #59636e;
  --color-accent: #2f62b3;
  --color-border: #d8dee4;
  --color-quote-border: #d0d7de;
  --color-surface: #f6f8fa;
  --color-code-background: #eff1f3;
  --color-row-alt: #fafbfc;
  --color-highlight: #fff3b0;
  --color-selection: #cfe0fb;
  --color-error: #b42318;
  --color-error-background: #fef3f2;

  --code-keyword: #cf222e;
  --code-string: #0a3069;
  --code-function: #8250df;
  --code-constant: #0550ae;
  --code-comment: #59636e;
  --code-tag: #116329;
}
```

## How tests check this guide

Story #32's scenarios assert on computed styles in the `@ui` runner (Chromium and WebKit), with a default window of 1280 × 800:

| Scenario | Observable assertion |
| --- | --- |
| Centred reading column | the content box of the column is at most 736 px wide, and its left and right offsets in the window differ by at most 1 px |
| Minimal interface | the only visible interactive elements are the file name and the mode toggle (the toggle is asserted once its story is delivered) |
| Careful typography: headings | `h1` computes to 32 px, weight 700, with a 1 px bottom border; `h2` to 24 px, weight 600, with a 1 px bottom border; `h3` to 20 px |
| Careful typography: block quotes | 3 px left border in `--color-quote-border`, text colour `--color-muted`, font style normal |
| Careful typography: code blocks | monospace family from `--font-code`, 14 px, background `--color-surface`, radius 6 px, `overflow-x: auto` |
| Careful typography: tables | collapsed 1 px borders in `--color-border`, header weight 600 on `--color-surface` |
| Resizing the window | at 500 px wide, `document.documentElement.scrollWidth` is not greater than its `clientWidth` |

A token change updates this guide in the same pull request.
