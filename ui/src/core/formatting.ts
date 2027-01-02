/**
 * The formatting shortcuts of edit mode (#81): bold, italic and link, as
 * pure rules on the source text, free of CodeMirror. The editor applies the
 * edit they return in one transaction, so each shortcut is one undo step.
 *
 * Bold is `**` and italic `*`, as in Obsidian. Both are runs of asterisks,
 * so a run of three around a text (`***x***`) is bold and italic at once:
 * bold is there when the run has two asterisks or more, italic when it has
 * an odd number. Longer runs count as three.
 */

/** The text being edited, read piece by piece: a shortcut reads only around the selection. */
export interface TextSource {
  readonly length: number;
  slice(from: number, to: number): string;
}

/** A selection in the text, `from <= to`; a caret when they are equal. */
export interface TextRange {
  readonly from: number;
  readonly to: number;
}

/** One replacement, in the positions of the text before the edit. */
export interface TextChange {
  readonly from: number;
  readonly to: number;
  readonly insert: string;
}

/** The changes of a shortcut and the selection after it, in the positions of the new text. */
export interface TextEdit {
  readonly changes: readonly TextChange[];
  readonly selection: { readonly anchor: number; readonly head: number };
}

/** The markers of the wrapping shortcuts: bold (Ctrl+B) and italic (Ctrl+I). */
export type EmphasisMarker = "**" | "*";

/** The longest asterisk run that counts: bold and italic together. */
const longestRun = 3;

/** The number of asterisks at the end of `text`, at most `longestRun`. */
function trailingStars(text: string): number {
  let n = 0;
  while (n < text.length && text[text.length - 1 - n] === "*") {
    n++;
  }
  return Math.min(n, longestRun);
}

/** The number of asterisks at the start of `text`, at most `longestRun`. */
function leadingStars(text: string): number {
  let n = 0;
  while (n < text.length && text[n] === "*") {
    n++;
  }
  return Math.min(n, longestRun);
}

/** Whether a run of `stars` asterisks on both sides of a text carries `marker`. */
function carries(stars: number, marker: EmphasisMarker): boolean {
  return marker === "**" ? stars >= 2 : stars % 2 === 1;
}

/** Whether `text` holds an asterisk run that carries `marker`, so would open or close a span of it. */
function holdsRun(text: string, marker: EmphasisMarker): boolean {
  for (const run of text.match(/\*+/g) ?? []) {
    if (carries(Math.min(run.length, longestRun), marker)) {
      return true;
    }
  }
  return false;
}

/**
 * Whether runs of `left` and `right` asterisks around `text` pair up as one
 * span of `marker`: the runs are the same length, and no run inside `text`
 * closes the first span or opens another. Without this, `*a* and *b*` with
 * ` and ` selected would take the closing star of one span and the opening
 * star of the next for a pair.
 */
function pairsUp(left: number, right: number, text: string, marker: EmphasisMarker): boolean {
  return left === right && carries(left, marker) && !holdsRun(text, marker);
}

/**
 * Toggles bold or italic on the selection: removes the marker when the
 * selected text is already formatted with it, the markers just outside the
 * selection or inside its ends, or wraps the selection in it. The formatted
 * text stays selected; with a caret, the markup is inserted empty with the
 * caret in its middle.
 */
export function toggleWrap(source: TextSource, range: TextRange, marker: EmphasisMarker): TextEdit {
  const { from, to } = range;
  const width = marker.length;

  // The markers the selection includes: `**hello**` selected.
  const head = source.slice(from, Math.min(to, from + longestRun));
  const tail = source.slice(Math.max(from, to - longestRun), to);
  const leading = leadingStars(head);
  const trailing = trailingStars(tail);
  const inner = Math.min(leading, trailing);
  if (
    to - from > 2 * inner &&
    pairsUp(leading, trailing, source.slice(from + inner, to - inner), marker)
  ) {
    return {
      changes: [
        { from, to: from + width, insert: "" },
        { from: to - width, to, insert: "" },
      ],
      selection: { anchor: from + inner - width, head: to - inner - width },
    };
  }

  // The markers just around the selection: `hello` selected in `**hello**`.
  const before = source.slice(Math.max(0, from - longestRun), from);
  const after = source.slice(to, Math.min(source.length, to + longestRun));
  const opening = trailingStars(before);
  const closing = leadingStars(after);
  // An opening run is followed by text, and a closing one preceded by it:
  // a selection with a space at an end sits between two spans, not in one.
  const selected = source.slice(from, to);
  if (!/^\s|\s$/.test(selected) && pairsUp(opening, closing, selected, marker)) {
    return {
      changes: [
        { from: from - width, to: from, insert: "" },
        { from: to, to: to + width, insert: "" },
      ],
      selection: { anchor: from - width, head: to - width },
    };
  }

  return {
    changes: [
      { from, to: from, insert: marker },
      { from: to, to, insert: marker },
    ],
    selection: { anchor: from + width, head: to + width },
  };
}

/**
 * Turns the selection into a link, `[text]()`, with the caret between the
 * parentheses, where the address goes. With a caret, inserts `[]()` with the
 * caret between the brackets, where the text goes.
 */
export function linkFromSelection(source: TextSource, range: TextRange): TextEdit {
  const { from, to } = range;
  const text = source.slice(from, to);
  const caret = text === "" ? from + 1 : from + text.length + 3;
  return {
    changes: [{ from, to, insert: `[${text}]()` }],
    selection: { anchor: caret, head: caret },
  };
}
