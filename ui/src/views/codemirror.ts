/**
 * The CodeMirror 6 editor of edit mode (#28, ADR 0017). Only `Editor.svelte`
 * imports this module, through a dynamic `import()`, so CodeMirror stays in
 * its own chunk, out of the JS loaded at startup.
 *
 * The CSP forbids inline styles: CodeMirror injects its base theme through
 * constructable stylesheets, and the Markdown highlighting is a set of class
 * names, coloured by `editor.css`.
 */
import { defaultKeymap, history, historyKeymap, isolateHistory } from "@codemirror/commands";
import { markdownLanguage } from "@codemirror/lang-markdown";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import {
  EditorSelection,
  EditorState,
  Prec,
  type StateCommand,
  type Text,
} from "@codemirror/state";
import { drawSelection, EditorView, keymap, lineNumbers } from "@codemirror/view";
import { tags } from "@lezer/highlight";
import {
  linkFromSelection,
  toggleWrap,
  type TextEdit,
  type TextRange,
  type TextSource,
} from "../core";
import "./editor.css";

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
 * A command applying a formatting rule of `core/formatting` to each
 * selection range, in one transaction kept as its own undo step (#81).
 */
function formatCommand(rule: (source: TextSource, range: TextRange) => TextEdit): StateCommand {
  return ({ state, dispatch }) => {
    const source: TextSource = {
      length: state.doc.length,
      slice: (from, to) => state.doc.sliceString(from, to),
    };
    const spec = state.changeByRange((range) => {
      const edit = rule(source, range);
      return {
        changes: [...edit.changes],
        range: EditorSelection.range(edit.selection.anchor, edit.selection.head),
      };
    });
    dispatch(
      state.update(spec, {
        scrollIntoView: true,
        userEvent: "input.format",
        annotations: isolateHistory.of("full"),
      }),
    );
    return true;
  };
}

/**
 * The formatting shortcuts (#81), with Obsidian's bindings; `Mod` is Ctrl
 * on Windows and Linux. They take precedence over `defaultKeymap`, which
 * binds `Mod-i` to selecting the parent syntax node.
 */
export const formatKeymap = [
  { key: "Mod-b", run: formatCommand((source, range) => toggleWrap(source, range, "**")) },
  { key: "Mod-i", run: formatCommand((source, range) => toggleWrap(source, range, "*")) },
  { key: "Mod-k", run: formatCommand(linkFromSelection) },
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
        Prec.high(keymap.of(formatKeymap)),
        keymap.of([...defaultKeymap, ...historyKeymap]),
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
