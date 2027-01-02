import { history, undo } from "@codemirror/commands";
import { EditorSelection, EditorState, type Transaction } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { formatKeymap } from "./codemirror";

/** An editor state holding `doc`, with `word` selected, and the undo history. */
function stateWith(doc: string, word: string): EditorState {
  const from = doc.indexOf(word);
  return EditorState.create({
    doc,
    selection: EditorSelection.single(from, from + word.length),
    extensions: [history()],
  });
}

/** Runs the command bound to `key` on `state` and returns the state after it. */
function press(state: EditorState, key: string): EditorState {
  const binding = formatKeymap.find((b) => b.key === key);
  let next = state;
  const dispatch = (tr: Transaction) => {
    next = tr.state;
  };
  expect(binding?.run({ state, dispatch })).toBe(true);
  return next;
}

/** Undoes the last step of `state`. */
function undone(state: EditorState): EditorState {
  let next = state;
  undo({ state, dispatch: (tr) => (next = tr.state) });
  return next;
}

describe("formatKeymap", () => {
  it("binds bold, italic and link", () => {
    const say = stateWith("Say hello", "hello");
    expect(press(say, "Mod-b").doc.toString()).toBe("Say **hello**");
    expect(press(say, "Mod-i").doc.toString()).toBe("Say *hello*");
    expect(press(stateWith("Read the docs", "docs"), "Mod-k").doc.toString()).toBe(
      "Read the [docs]()",
    );
  });

  it("keeps the formatted text selected", () => {
    const after = press(stateWith("Say hello", "hello"), "Mod-b");
    const { from, to } = after.selection.main;
    expect(after.doc.sliceString(from, to)).toBe("hello");
  });

  it("makes each shortcut one undo step", () => {
    const start = stateWith("Say hello", "hello");
    const bold = press(start, "Mod-b");
    const both = press(bold, "Mod-i");
    expect(both.doc.toString()).toBe("Say ***hello***");
    expect(undone(both).doc.toString()).toBe("Say **hello**");
    expect(undone(undone(both)).doc.toString()).toBe("Say hello");
  });
});
