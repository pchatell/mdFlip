# 18. Highlight Mermaid in the editor with a hand-written tokenizer, as view decorations

- Status: accepted
- Date: 2027-01-02
- Story: #29
- Extends: ADR 0017

## Context

Story #29 highlights Mermaid syntax inside the `mermaid` fences of the editor, while the Markdown around them and other fences keep their highlighting. ADR 0017 gives the editor `markdownLanguage` alone, with no nested language: a fence's text is plain code. The analyst's plan proposed a `StreamLanguage` nested in the Markdown parser through its `codeParser`. Nesting a language needs `parseCode` of `@lezer/markdown` (or `parseMixed` of `@lezer/common`), which `ui` does not declare: pnpm would not resolve it, and declaring it would add a runtime dependency. `markdown()` accepts `codeLanguages`, but it also bundles the HTML, CSS and JavaScript languages that ADR 0017 keeps out. No CodeMirror package highlights Mermaid, and a third-party one would be a new runtime dependency.

## Decision

- The Mermaid rules are pure TypeScript in `ui/src/core/mermaid-syntax.ts`: `isMermaidFence(info)` (the first word of the info string is `mermaid`, in lower case, like the preview's `ComrakRenderer`) and `mermaidTokens(line)`, a line tokenizer for diagram types, directions and statement words (keywords), links and messages (operators), strings and `%%` comments.
- The editor adds a view plugin, `ui/src/views/mermaid-highlight.ts`, over the existing parse: for the visible lines it finds the `FencedCode` nodes of the syntax tree whose `CodeInfo` is Mermaid and marks the tokens of their `CodeText` with the classes `mmd-keyword`, `mmd-operator`, `mmd-string` and `mmd-comment`, coloured by `editor.css` with the code tokens of the style guide. It recomputes when the text, the viewport or the parse changes.
- No new dependency, no IPC command, no CSP or Rust change. The editor chunk grows by about 1 kB gzip (103.7 to 104.8 kB, measured on a build of `editor-harness.html`).

## Consequences

- The Markdown parse is unchanged, so the heading after a fence, and any other fence, are highlighted as before; only visible lines are tokenized, so the typing latency on 5,000 lines holds (#28 step, 2 to 5 ms median).
- The tokenizer works line by line: a construct that spans lines (a multi-line string or label) is highlighted line by line, and it knows a fixed list of keywords; a new Mermaid diagram type needs a line in the list.
- Mermaid tokens are not part of the syntax tree: other features that read the tree (folding, search by node) do not see them.
