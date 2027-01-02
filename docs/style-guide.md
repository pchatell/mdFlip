# MdFlip style guide

The visual reference for MdFlip: reading column, typography, colours, spacing and the few controls on screen. Story #32 ("Read in a clean, elegant layout") asserts against it, and every story that draws something on screen follows it.

The spirit is Typora's calm and Obsidian's structure: the document is the interface. One calm column of text, generous white space, quiet colours, and a thin view header that holds the file name, the mode toggle and one menu. Section [Inspiration and licences](#inspiration-and-licences) lists what comes from Obsidian and what may not.

A clickable mockup, [`docs/mockup/index.html`](mockup/index.html), shows these rules at work: preview by default, the mode toggle, the More options menu, the empty state, tabs, the unsaved-changes prompt, Mermaid diagrams and both themes. Open it from disk in a browser; it needs no network. It illustrates this guide: where the two differ, this guide wins. Its file dialogs stand in for the native system dialogs.

All sizes are in `rem` against a root of 16 px, so the guide also gives pixel values for tests. Every colour and font value below becomes a CSS custom property in `ui/src/views/theme.css` when story #32 is developed (section [Tokens](#tokens)).

## Principles

1. **Content first.** Nothing on screen competes with the text. Controls are small, muted and few.
2. **One reading column.** Text never spans the whole window, and never forces horizontal scrolling of the page.
3. **Hierarchy through size and weight, not colour.** One accent colour, used only for links, focus, the caret and checkboxes.
4. **System fonts only.** No font file is shipped and none is fetched: the CSP allows only `'self'`, and bundling a font is a size and licensing choice that needs its own decision.
5. **Readable for everyone.** Every text colour meets WCAG AA (4.5:1) on its background, checked in [Colours](#colours).

## Inspiration and licences

Obsidian is proprietary software: it is free to use, but not open source, and Obsidian reserves its rights on the text, images and code of the app. So MdFlip **takes ideas, never assets**: no CSS, colour values, icons or fonts copied from the Obsidian app. Interface patterns, keyboard conventions and Markdown syntax are not protected and are free to reuse.

| Taken from Obsidian (idea only) | Where in this guide |
| --- | --- |
| A readable line length instead of full-width text | [Layout](#layout) |
| Headings set apart by size and weight only, no underlines | [Headings](#headings) |
| A view header with the file name, a reading or editing toggle and a "More options" menu | [Interface](#interface) |
| A "No file is open" empty state with direct actions | [Interface](#interface) |
| Muted line numbers in the editor, faint Markdown markup | [Editor](#editor-edit-mode) |
| Callouts written `> [!note]`, the same syntax as GitHub alerts | [Callouts](#callouts) |
| Tabs for open documents | [Tabs](#tabs) |
| The shortcut set Ctrl+E (toggle mode), Ctrl+O, Ctrl+N, Ctrl+B, Ctrl+I, Ctrl+K | [Interface](#interface), stories #30 and the formatting story |

| Free asset used | Licence | How |
| --- | --- | --- |
| [Lucide](https://lucide.dev) icons, the open icon set Obsidian also uses | ISC | a handful of SVG paths copied inline into `ui/src/views/icons/`, with the ISC notice in that folder. No npm dependency. |

A community Obsidian theme under MIT could be reused with its notice, but none is needed: every value below is MdFlip's own.

## Layout

| Property | Value | Pixels |
| --- | --- | --- |
| Reading column max width (content box), the "readable line length" | `46rem` | 736 px, about 75 characters per line |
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

All headings: weight 600, line height `1.3`, colour `--color-text`, `margin: 1.6em 0 0.5em`, **no border, no underline**: size and weight carry the hierarchy. The first element of the document has `margin-top: 0`.

| Level | Size | Pixels | Extra |
| --- | --- | --- | --- |
| `h1` | `2rem` | 32 px | weight 700, letter spacing `-0.015em` |
| `h2` | `1.625rem` | 26 px | letter spacing `-0.01em` |
| `h3` | `1.375rem` | 22 px | |
| `h4` | `1.1875rem` | 19 px | |
| `h5` | `1.0625rem` | 17 px | |
| `h6` | `1rem` | 16 px | colour `--color-muted` |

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

### Callouts

Written `> [!note] Optional title` (Obsidian) or `> [!NOTE]` (GitHub alerts); the type is case-insensitive. Rendering them is a story of its own, not yet in the backlog; this is the look it follows.

| Property | Value |
| --- | --- |
| Box | `padding: 0.75rem 1rem`, `margin: 0 0 1.1em`, radius `6px`, left border `3px` in the type colour, background the type colour at 8 % opacity (`color-mix(in srgb, <colour> 8%, transparent)`) |
| Title row | weight 600, colour `--color-text`, a 16 px Lucide icon in the type colour, `gap: 0.5rem`; the default title is the type name (`Note`, `Tip`…) |
| Body | colour `--color-text`, same spacing as the document |

| Type (aliases) | Colour token | Light | Dark | Icon |
| --- | --- | --- | --- | --- |
| `note`, `info` | `--callout-note` | `#2f62b3` | `#7aa7f0` | `info` |
| `tip`, `hint` | `--callout-tip` | `#1a7f37` | `#56d364` | `lightbulb` |
| `important` | `--callout-important` | `#8250df` | `#d2a8ff` | `message-square-warning` |
| `warning`, `caution`, `attention` | `--callout-warning` | `#9a6700` | `#e3b341` | `triangle-alert` |
| `danger`, `error` | `--callout-danger` | `#b42318` | `#f2867b` | `octagon-alert` |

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
- Image placeholder (an image that is missing, unreadable or not shown): the alt text, `display: inline-block`, `padding: 0.25em 0.6em`, `1px dashed --color-border`, `border-radius: 4px`, background `--color-surface`, colour `--color-muted`, italic, `0.875em`.
- Footnotes (GFM): size `0.875rem`, colour `--color-muted`, separated from the text by an `hr`.

### Mermaid diagrams

Centred in the column, `margin: 1.5em 0`, `overflow-x: auto`. Until the theme story (#26), the diagram uses Mermaid's `default` theme (#24, ADR 0016). Then it uses the `base` Mermaid theme with `fontFamily` set to `--font-text` and colours taken from the tokens (`primaryColor: --color-surface`, `primaryBorderColor: --color-border`, `lineColor: --color-muted`, `primaryTextColor: --color-text`). Syntax errors (story #25) use `--color-error` and `--color-error-background`.

## Interface

The window has one thin **view header** above the document, like Obsidian's. With one document open it shows exactly three things: the **file name**, the **mode toggle** and the **More options** button. From two open documents on, [tabs](#tabs) take the place of the file name in the same row, so opening a second document never moves the text. Everything else (open, recent files, and later new, save, save as) lives in the More options menu and in keyboard shortcuts.

| Element | Style |
| --- | --- |
| View header | height `2.5rem`, background `--color-background`, no border; a 1 px `--color-border` bottom border appears only once the document is scrolled |
| File name | centred in the header, `0.8125rem` (13 px), weight 500, colour `--color-muted`; a `•` after it when there are unsaved changes |
| Header buttons | right side, `0.5rem` from the edge, `0.25rem` apart; icon buttons of `1.75rem` (28 px) square, radius `4px`, icon 16 px, colour `--color-muted`; hover: colour `--color-text`, background `--color-surface` |
| Mode toggle | first header button. In preview it shows the Lucide `pencil` icon, label "Edit (Ctrl+E)"; in edit mode the `book-open` icon, label "Read (Ctrl+E)". The label is the `aria-label` and the tooltip |
| More options | second header button, Lucide `ellipsis` icon, label "More options"; opens the menu below |
| Focus ring (all controls) | `outline: 2px solid var(--color-accent)`, `outline-offset: 2px`, on `:focus-visible` only |
| Error banner | `0.75rem 1rem` padding, radius `6px`, border 1 px `--color-error`, text `--color-error`, background `--color-error-background` |

Icons are Lucide, inline SVG, `stroke="currentColor"`, `stroke-width: 1.75`, no fill.

### Tabs

Every open document has a tab, in a single window (stories #91 and #92). With one document there is no tab, only the file name.

| Property | Value |
| --- | --- |
| Row | in the view header, from the left edge to the header buttons, `0.5rem` from the edge; tabs in the order they were opened, `0.25rem` apart |
| Tab | height `1.75rem`, width `14rem`, shrinking to `6rem` when the row is full, radius `4px`, no border; below `6rem` each, the row scrolls horizontally without a scrollbar and keeps the displayed tab in view |
| File name | `0.8125rem`, weight 500, `0.625rem` from the left, cut with an ellipsis; the full path is the tooltip. Two files with the same name add their folder: `notes.md (work)` |
| Colours | displayed tab: `--color-text` on `--color-surface`; the others: `--color-muted`, no background; hover: as the displayed tab |
| Close button | `1.25rem` square, right side, Lucide `x` at 12 px, `--color-muted`, label "Close <file name>", tooltip "Close (Ctrl+W)"; visible on the displayed tab and on hover; hover: `--color-text` on `--color-code-background` |
| Unsaved changes | a `•` in place of the close button, which comes back on hover |
| Mouse | click shows the document, middle click closes it |
| Keyboard | Ctrl+Tab next, Ctrl+Shift+Tab previous, both wrap around; Ctrl+W closes the displayed document; Left and Right move between tabs when one has the focus |
| Accessibility | `tablist` labelled "Open documents", one `tab` per document with `aria-selected`; the tab's label adds "unsaved changes" when there are some |

Each tab keeps its own mode, reading position and unsaved changes. Closing the last document shows the [empty state](#empty-state).

### More options menu

| Property | Value |
| --- | --- |
| Position | under the button, right-aligned with it, `4px` gap |
| Box | min width `14rem`, background `--color-background`, border 1 px `--color-border`, radius `8px`, shadow `0 4px 16px rgb(0 0 0 / 0.12)` (dark: `0 4px 16px rgb(0 0 0 / 0.5)`), padding `0.25rem` |
| Item | height `1.875rem`, padding `0 0.625rem`, radius `4px`, `0.8125rem`, colour `--color-text`; hover and keyboard focus: background `--color-surface` |
| Shortcut hint | right-aligned in the item, colour `--color-faint`, `--font-text` |
| Separator | 1 px `--color-border`, `margin: 0.25rem 0` |
| Keyboard | arrows move, Enter chooses, Escape or Tab closes and returns focus to the button |

Items, in this order, each shown once its story is delivered: `New` (Ctrl+N), `Open…` (Ctrl+O), `Recent files` (opens a submenu of up to 10 file names, newest first), separator, `Save` (Ctrl+S), `Save as…` (Ctrl+Shift+S), separator, `Theme`.

`Theme` (#34) shows the current choice as a hint in `--color-faint` and opens a group of three radio items, `System`, `Light` and `Dark`; the current one carries the Lucide `check` icon in `--color-accent`. Right opens the group and Left closes it, like Recent files. Choosing applies the theme at once and closes the menu.

### Empty state

Like Obsidian's "No file is open": centred in the window, vertically and horizontally.

- Title "No file is open", `1.125rem`, weight 600, colour `--color-muted`.
- Under it, `1rem` apart, text links in `--color-accent`: "Open a file (Ctrl+O)", then the recent files, one link per file name (up to 5), under a small heading "Recent files" in `0.8125rem`, `--color-faint`.
- The view header shows no file name and no mode toggle; the More options button stays.

### Editor (edit mode)

The editor uses the same column and the same width as the preview, so switching modes does not move the text block. Text is `--font-code` at `0.9375rem` (15 px), line height `1.7`. The caret is `--color-accent`; the selection is `--color-selection`. No active line highlight.

| Element | Style |
| --- | --- |
| Line numbers | in a gutter **outside** the text column (it takes from the column's left padding, so text stays where it is in preview); right-aligned, `--font-code` at `0.8125rem`, colour `--color-faint`, `min-width: 3ch`, `padding-right: 1rem`, no gutter border or background; the current line's number is `--color-muted` |
| Markdown markup (`#`, `**`, `_`, `>`, `-`, backticks, link brackets) | `--color-faint` |
| Heading lines | weight 600, `--color-text`, body size (no size change in source) |
| Bold, italic, strikethrough text | rendered bold, italic, struck as in preview |
| Link text / URL | `--color-accent` / `--color-muted` |
| Code spans and fenced code | `--font-code` on `--color-code-background`; fenced blocks use the [Code highlighting](#code-highlighting) colours |
| Search panel (Ctrl+F, #31) | above the text, 1 px `--color-border` bottom border, `--font-text` at `0.8125rem`; a row Find field, status ("1 of 3", "No results") in `--color-faint`, Previous, Next; a row Replace field, Replace, Replace all; a close button on the right. Fields `1.75rem` high, radius `4px`, 1 px `--color-border`; buttons as header buttons, with text |
| Search matches | every match on `--color-highlight`; the current one on `--color-selection` with a 1 px `--color-accent` outline |

Mermaid source inside fenced blocks uses the same token colours (story #29).

### Motion

Only colour and background transitions, `120ms ease-out`. No animated layout. `prefers-reduced-motion: reduce` turns every transition off.

## Colours

### Light theme (default)

| Token | Value | Use | Contrast |
| --- | --- | --- | --- |
| `--color-background` | `#ffffff` | window, column | |
| `--color-text` | `#1f2328` | body, headings | 15.8:1 |
| `--color-muted` | `#59636e` | quotes, file name, header icons, h6 | 6.1:1 |
| `--color-faint` | `#656d76` | line numbers, Markdown markup, shortcut hints | 5.3:1 (4.9:1 on surface) |
| `--color-accent` | `#2f62b3` | links, focus, caret, checkboxes | 6.0:1 |
| `--color-border` | `#d8dee4` | table borders, hr, menu | |
| `--color-quote-border` | `#d0d7de` | block quote bar | |
| `--color-surface` | `#f6f8fa` | code blocks, table header, hover | text 14.8:1 |
| `--color-code-background` | `#eff1f3` | inline code | |
| `--color-row-alt` | `#fafbfc` | even table rows | |
| `--color-highlight` | `#fff3b0` | `mark` | |
| `--color-selection` | `#cfe0fb` | text selection | |
| `--color-error` | `#b42318` | error text and border | 6.6:1 |
| `--color-error-background` | `#fef3f2` | error banner | |

### Dark theme

Delivered by story #33 ("Follow the system light or dark theme"), used by #34 and #26. The dark theme only swaps values: `theme.css` sets them under `@media (prefers-color-scheme: dark)`, so MdFlip follows the system appearance at launch and while it runs, without a reload. `:root` declares `color-scheme: light dark` so native parts (scrollbars, form controls) follow too. The manual choice (#34) sets `data-theme="light"` or `"dark"` on the root element: the media block applies only when Light is not chosen, a `:root[data-theme="dark"]` block repeats the same values, and each choice also sets `color-scheme`. System removes the attribute. The choice is kept in the settings and applied at the next launch. The code colours are in [Code highlighting](#code-highlighting) and the callout colours in [Callouts](#callouts).

On Linux, WebKitGTK reports the GTK theme preference (`gtk-application-prefer-dark-theme`, set by the desktop's dark style), which most desktops keep in step with their appearance setting.

| Token | Value | Contrast |
| --- | --- | --- |
| `--color-background` | `#1c1d21` | |
| `--color-text` | `#e3e4e8` | 13.3:1 |
| `--color-muted` | `#9a9ca5` | 6.2:1 |
| `--color-faint` | `#8a8d97` | 5.1:1 (4.6:1 on surface) |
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

Highlighted code must carry **classes, not `style` attributes**, so that the theme switches its colours without a new render (the CSP allows inline styles only since ADR 0016, for Mermaid): `syntect` emits class names (`ClassedHTMLGenerator`, `ClassStyle::SpacedPrefixed { prefix: "hl-" }`) and the colours live in a stylesheet. The editor maps its tokens to the same colours.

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

The light values of `ui/src/views/theme.css` (the dark values are in [Dark theme](#dark-theme)):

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
  --color-faint: #656d76;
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

  --callout-note: #2f62b3;
  --callout-tip: #1a7f37;
  --callout-important: #8250df;
  --callout-warning: #9a6700;
  --callout-danger: #b42318;
}
```

## How tests check this guide

Story #32's scenarios assert on computed styles in the `@ui` runner (Chromium and WebKit), with a default window of 1280 × 800:

| Scenario | Observable assertion |
| --- | --- |
| Centred reading column | the content box of the column is at most 736 px wide, and its left and right offsets in the window differ by at most 1 px |
| Minimal interface | with a document open, the only visible controls are the file name, the mode toggle and the More options button (the toggle is asserted once #27 is delivered); Open and Recent files are reached through the More options menu |
| Careful typography: headings | `h1` computes to 32 px, weight 700; `h2` to 26 px, weight 600; `h3` to 22 px; no heading has a border |
| Careful typography: block quotes | 3 px left border in `--color-quote-border`, text colour `--color-muted`, font style normal |
| Careful typography: code blocks | monospace family from `--font-code`, 14 px, background `--color-surface`, radius 6 px, `overflow-x: auto` |
| Careful typography: tables | collapsed 1 px borders in `--color-border`, header weight 600 on `--color-surface` |
| Resizing the window | at 500 px wide, `document.documentElement.scrollWidth` is not greater than its `clientWidth` |

Story #33's scenarios emulate the system appearance with `prefers-color-scheme` and assert the body's computed background and text colours: `rgb(255, 255, 255)` and `rgb(31, 35, 40)` in the light theme, `rgb(28, 29, 33)` and `rgb(227, 228, 232)` in the dark theme. The change scenario switches the emulated appearance without reloading the page. Story #34's scenarios choose the theme in the More options menu: a chosen Light or Dark theme must hold under both emulated appearances, System must follow both, the menu marks the choice, and a restart is a page reload with the mocked backend keeping the setting.

A token change updates this guide in the same pull request.
