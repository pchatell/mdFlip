import { describe, expect, it } from "vitest";
import { linkFromSelection, toggleWrap, type TextEdit, type TextSource } from "./formatting";

/** The text as a source the rules read. */
const sourceOf = (text: string): TextSource => ({
  length: text.length,
  slice: (from, to) => text.slice(from, to),
});

/** `text` after `edit`, with its changes given in the positions of `text`. */
function apply(text: string, edit: TextEdit): string {
  return [...edit.changes]
    .sort((a, b) => b.from - a.from)
    .reduce((out, c) => out.slice(0, c.from) + c.insert + out.slice(c.to), text);
}

/** The text, the selection after the edit as `[` and `]`, or the caret as `|`. */
function show(text: string, edit: TextEdit): string {
  const out = apply(text, edit);
  const { anchor, head } = edit.selection;
  if (anchor === head) {
    return `${out.slice(0, head)}|${out.slice(head)}`;
  }
  const [from, to] = [Math.min(anchor, head), Math.max(anchor, head)];
  return `${out.slice(0, from)}[${out.slice(from, to)}]${out.slice(to)}`;
}

/** Selects `word` in `text` (its first occurrence) and toggles `marker`. */
function wrap(text: string, word: string, marker: "**" | "*"): string {
  const from = text.indexOf(word);
  const edit = toggleWrap(sourceOf(text), { from, to: from + word.length }, marker);
  return show(text, edit);
}

describe("toggleWrap", () => {
  it("wraps the selection in bold and keeps it selected", () => {
    expect(wrap("Say hello", "hello", "**")).toBe("Say **[hello]**");
  });

  it("wraps the selection in italic with a single asterisk", () => {
    expect(wrap("Say hello", "hello", "*")).toBe("Say *[hello]*");
  });

  it("removes the bold markers around the selection", () => {
    expect(wrap("Say **hello**", "hello", "**")).toBe("Say [hello]");
  });

  it("removes the italic markers around the selection", () => {
    expect(wrap("Say *hello*", "hello", "*")).toBe("Say [hello]");
  });

  it("removes the markers the selection includes", () => {
    expect(wrap("Say **hello**", "**hello**", "**")).toBe("Say [hello]");
    expect(wrap("Say *hello*", "*hello*", "*")).toBe("Say [hello]");
  });

  it("adds italic to bold text, and bold to italic text", () => {
    expect(wrap("Say **hello**", "hello", "*")).toBe("Say ***[hello]***");
    expect(wrap("Say *hello*", "hello", "**")).toBe("Say ***[hello]***");
  });

  it("removes one emphasis from bold italic text and keeps the other", () => {
    expect(wrap("Say ***hello***", "hello", "*")).toBe("Say **[hello]**");
    expect(wrap("Say ***hello***", "hello", "**")).toBe("Say *[hello]*");
    expect(wrap("Say ***hello***", "***hello***", "*")).toBe("Say **[hello]**");
  });

  it("does not take a marker on one side only for formatting", () => {
    expect(wrap("Say **hello", "hello", "**")).toBe("Say ****[hello]**");
  });

  it("does not take a selection made of asterisks only for formatted text", () => {
    expect(wrap("a ** b", "**", "*")).toBe("a *[**]* b");
  });

  it("does not pair the markers of two different spans", () => {
    expect(wrap("*a* and *b*", " and ", "*")).toBe("*a**[ and ]**b*");
    expect(wrap("**bold** and *x*", " and ", "*")).toBe("**bold***[ and ]**x*");
    expect(wrap("*a* and *b*", "*a* and *b*", "*")).toBe("*[*a* and *b*]*");
  });

  it("removes a marker around text that holds the other emphasis", () => {
    expect(wrap("**bold *it* text**", "**bold *it* text**", "**")).toBe("[bold *it* text]");
    expect(wrap("**bold *it* text**", "bold *it* text", "**")).toBe("[bold *it* text]");
  });

  it("wraps a selection spanning several lines as a whole", () => {
    expect(wrap("one\ntwo", "one\ntwo", "**")).toBe("**[one\ntwo]**");
  });

  it("inserts empty markup with the caret between the markers", () => {
    const edit = toggleWrap(sourceOf(""), { from: 0, to: 0 }, "**");
    expect(show("", edit)).toBe("**|**");
    expect(edit.selection).toEqual({ anchor: 2, head: 2 });
  });

  it("removes empty markup when the caret is between the markers", () => {
    const edit = toggleWrap(sourceOf("a ****"), { from: 4, to: 4 }, "**");
    expect(show("a ****", edit)).toBe("a |");
  });

  it("reads only the text around the selection", () => {
    const read: [number, number][] = [];
    const text = `${"x".repeat(10_000)} hello ${"y".repeat(10_000)}`;
    const source: TextSource = {
      length: text.length,
      slice: (from, to) => {
        read.push([from, to]);
        return text.slice(from, to);
      },
    };
    const from = text.indexOf("hello");
    toggleWrap(source, { from, to: from + 5 }, "**");
    for (const [a, b] of read) {
      expect(a).toBeGreaterThanOrEqual(from - 3);
      expect(b).toBeLessThanOrEqual(from + 5 + 3);
    }
  });
});

describe("linkFromSelection", () => {
  it("turns the selection into a link with the caret in the address", () => {
    const text = "Read the docs";
    const from = text.indexOf("docs");
    const edit = linkFromSelection(sourceOf(text), { from, to: from + 4 });
    expect(show(text, edit)).toBe("Read the [docs](|)");
  });

  it("inserts an empty link with the caret in the text without a selection", () => {
    const edit = linkFromSelection(sourceOf("Read "), { from: 5, to: 5 });
    expect(show("Read ", edit)).toBe("Read [|]()");
  });
});
