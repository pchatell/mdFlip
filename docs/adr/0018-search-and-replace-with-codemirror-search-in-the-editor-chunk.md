# 18. Search and replace with @codemirror/search, in the editor chunk

- Status: accepted
- Date: 2027-01-02
- Decision: #122
- Story: #31

## Context

Story #31 adds find, "N of M", replace one and replace all to the CodeMirror editor of ADR 0017. ADR 0017 announced that search brings its own CodeMirror package; every new runtime dependency is a sizing decision. The owner chose option A in #122.

## Decision

- Runtime dependency of `ui`: `@codemirror/search` 6.x. Its only dependency, `crelt`, already came with `@codemirror/view`.
- Literal, case-insensitive matching; regular expressions, case and whole-word options are off and not offered (out of scope of #31).
- The status text ("1 of 3", "No results") comes from a plain `searchStatus(query, count)` in `ui/src/core`, with `currentMatch` for the position of the selected match; a custom search panel (`ui/src/views/search-panel.ts`, the `createPanel` option) shows it, over the package's `SearchQuery`, search state and commands (`findNext`, `findPrevious`, `replaceNext`, `replaceAll`). Typing a query selects its first match from the caret: that is the current occurrence that Replace changes. The panel opens with the package's keymap (Ctrl+F), above the text.
- Loaded with the rest of CodeMirror through the dynamic `import()` of `Editor.svelte`: the editor chunk grows by about 8.4 kB gzip (116.6 to 125 kB, measured for #122), outside the startup budget.
- CSP unchanged: the panel is built with DOM calls and class names, the package's base theme comes through constructable stylesheets, and the panel and match colours are classes in `editor.css` (`mdflip-search`, `cm-searchMatch`, `cm-searchMatch-selected`) with the tokens of the style guide.

## Consequences

- The keystroke budget of #28 (16 ms on 5,000 lines) still holds with search loaded (about 5 ms median in Chromium and WebKit, measured for #31).
- While the panel is open, each change of the text counts the matches again, up to 1,000 (then the total reads "1000+"); the highlight itself covers the visible lines only.
- Regex, whole-word or case-sensitive search, if ever wanted, are a configuration of the same package, not a new dependency.
- Search across files stays out of scope.
