/**
 * Mermaid highlighting inside the `mermaid` fences of the editor (#29,
 * ADR 0018). The Markdown parser leaves a fence's text as plain code; this
 * plugin finds the `mermaid` fences of the visible lines in the syntax tree
 * and marks their Mermaid tokens with classes (`mmd-keyword`,
 * `mmd-operator`, `mmd-string`, `mmd-comment`), coloured by `editor.css`.
 * The tokens come from `mermaidTokens` of `ui/src/core`.
 */
import { syntaxTree } from "@codemirror/language";
import type { EditorState, Range } from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  EditorView,
  ViewPlugin,
  type ViewUpdate,
} from "@codemirror/view";
import { isMermaidFence, mermaidTokens, type MermaidTokenKind } from "../core";

/** A node of the syntax tree (the type of `@lezer/common`, not a dependency of `ui`). */
type SyntaxNode = ReturnType<typeof syntaxTree>["topNode"];

const marks: Record<MermaidTokenKind, Decoration> = {
  keyword: Decoration.mark({ class: "mmd-keyword" }),
  operator: Decoration.mark({ class: "mmd-operator" }),
  string: Decoration.mark({ class: "mmd-string" }),
  comment: Decoration.mark({ class: "mmd-comment" }),
};

/** The Mermaid marks of the visible lines of `view`. */
function mermaidMarks(view: EditorView): DecorationSet {
  const { state } = view;
  const found: Range<Decoration>[] = [];
  // A fence that spans two visible ranges is met twice: its lines once.
  const doneLines = new Set<number>();
  const tree = syntaxTree(state);
  for (const { from, to } of view.visibleRanges) {
    tree.iterate({
      from,
      to,
      enter: (node) => {
        if (node.name !== "FencedCode") {
          return true;
        }
        if (isMermaidFence(infoOf(state, node.node))) {
          markFence(state, node.node, from, to, doneLines, found);
        }
        // Nothing to find inside a fence.
        return false;
      },
    });
  }
  return Decoration.set(found, true);
}

/** The info string of a fence, empty when it has none. */
function infoOf(state: EditorState, fence: SyntaxNode): string {
  const info = fence.getChild("CodeInfo");
  return info ? state.sliceDoc(info.from, info.to) : "";
}

/** Marks the tokens of the code lines of `fence` between `from` and `to`. */
function markFence(
  state: EditorState,
  fence: SyntaxNode,
  from: number,
  to: number,
  doneLines: Set<number>,
  found: Range<Decoration>[],
) {
  for (const code of fence.getChildren("CodeText")) {
    let pos = Math.max(code.from, from);
    const end = Math.min(code.to, to);
    while (pos <= end) {
      const line = state.doc.lineAt(pos);
      if (!doneLines.has(line.from)) {
        doneLines.add(line.from);
        // Inside a list or a quote the code text starts after the line's prefix.
        const start = Math.max(line.from, code.from);
        const stop = Math.min(line.to, code.to);
        for (const token of mermaidTokens(state.sliceDoc(start, stop))) {
          found.push(marks[token.kind].range(start + token.from, start + token.to));
        }
      }
      pos = line.to + 1;
    }
  }
}

/** The editor extension: Mermaid marks kept up to date with the text, the parse and the scroll. */
export const mermaidHighlighting = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;

    constructor(view: EditorView) {
      this.decorations = mermaidMarks(view);
    }

    update(update: ViewUpdate) {
      if (
        update.docChanged ||
        update.viewportChanged ||
        syntaxTree(update.startState) !== syntaxTree(update.state)
      ) {
        this.decorations = mermaidMarks(update.view);
      }
    }
  },
  { decorations: (plugin) => plugin.decorations },
);
