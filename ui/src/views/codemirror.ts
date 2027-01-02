/**
 * The CodeMirror 6 editor of edit mode (#28, ADR 0017). Only `Editor.svelte`
 * imports this module, through a dynamic `import()`, so CodeMirror stays in
 * its own chunk, out of the JS loaded at startup.
 *
 * The CSP forbids inline styles: CodeMirror injects its base theme through
 * constructable stylesheets, and the Markdown highlighting is a set of class
 * names, coloured by `editor.css`.
 *
 * Search and replace (#31, ADR 0018) is `@codemirror/search` with its own
 * panel (`search-panel.ts`), opened with Ctrl+F: literal, case-insensitive.
 */
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { markdownLanguage } from "@codemirror/lang-markdown";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import {
  closeSearchPanel,
  findNext,
  findPrevious,
  openSearchPanel,
  search,
} from "@codemirror/search";
import { EditorState, type Text } from "@codemirror/state";
import { drawSelection, EditorView, type KeyBinding, keymap, lineNumbers } from "@codemirror/view";
import { tags } from "@lezer/highlight";
import "./editor.css";
import { createSearchPanel } from "./search-panel";

/**
 * Markdown tokens to class names. A heading, emphasis or link class also
 * goes on the markup inside it, which then carries `md-mark` as well.
 */
const markdownClasses = HighlightStyle.define([
  { tag: tags.heading, class: "md-heading" },
  { tag: tags.strong, class: "md-strong" },
  { tag: tags.emphasis, class: "md-emphasis" },
  { tag: tags.strikethrough, class: "md-strikethrough" },
  { tag: tags.link, class: "md-link" },
  { tag: tags.url, class: "md-url" },
  { tag: tags.monospace, class: "md-code" },
  { tag: tags.quote, class: "md-quote" },
  { tag: tags.processingInstruction, class: "md-mark" },
]);

/**
 * The search keys of the story only (#31, ADR 0018): Ctrl+F opens the panel,
 * F3 / Ctrl+G and their Shift variants go to the next / previous match,
 * Escape closes it. Not the whole `searchKeymap`, which also binds Ctrl+D,
 * Ctrl+Shift+L and Ctrl+Alt+G (multi-selection, go to line): no story
 * describes those.
 */
const findKeymap: readonly KeyBinding[] = [
  { key: "Mod-f", run: openSearchPanel, scope: "editor search-panel" },
  {
    key: "F3",
    run: findNext,
    shift: findPrevious,
    scope: "editor search-panel",
    preventDefault: true,
  },
  {
    key: "Mod-g",
    run: findNext,
    shift: findPrevious,
    scope: "editor search-panel",
    preventDefault: true,
  },
  { key: "Escape", run: closeSearchPanel, scope: "editor search-panel" },
];

/**
 * An editor in `parent`, holding `content`. `onChange` gets the document
 * after each change; a CodeMirror `Text` is a tree, so reading its `lines`
 * is cheap, and `toString()` copies the whole document: call it only when
 * the text is needed.
 */
export function createEditor(
  parent: HTMLElement,
  content: string,
  onChange: (doc: Text) => void,
): EditorView {
  return new EditorView({
    parent,
    state: EditorState.create({
      doc: content,
      extensions: [
        lineNumbers(),
        history(),
        drawSelection(),
        // Literal and case-insensitive: regular expressions are out of scope (#31).
        search({ literal: true, caseSensitive: false, top: true, createPanel: createSearchPanel }),
        keymap.of([...defaultKeymap, ...historyKeymap, ...findKeymap]),
        // GitHub Flavored Markdown, like the preview (#19). The language
        // alone, not `markdown()`: that one also loads the HTML, CSS and
        // JavaScript languages to highlight raw HTML, which the preview
        // drops anyway, and nearly doubles the chunk (179 kB gzip, not 105).
        markdownLanguage,
        syntaxHighlighting(markdownClasses),
        EditorView.lineWrapping,
        EditorView.contentAttributes.of({ "aria-label": "Markdown source" }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onChange(update.state.doc);
          }
        }),
      ],
    }),
  });
}
