import { describe, expect, it } from "vitest";
import { emptyScreen, type Screen } from "./document";
import { headerFileName, menuFocusAfter } from "./view-header";

describe("headerFileName", () => {
  it("shows the name of the open file", () => {
    const notes = { id: 1, path: "/docs/notes.md", fileName: "notes.md", content: "", html: "" };
    const todo = { id: 2, path: "/docs/todo.md", fileName: "todo.md", content: "", html: "" };
    const screen: Screen = { documents: [notes, todo], displayed: notes.id, error: null };
    expect(headerFileName(screen)).toBe("notes.md");
    expect(headerFileName({ ...screen, displayed: todo.id })).toBe("todo.md");
  });

  it("shows nothing while no file is open", () => {
    expect(headerFileName(emptyScreen)).toBe("");
    expect(
      headerFileName({ documents: [], displayed: null, error: "The file cannot be read." }),
    ).toBe("");
  });
});

describe("menuFocusAfter", () => {
  it.each([
    ["ArrowDown", 0, 1],
    ["ArrowDown", 2, 0],
    ["ArrowDown", -1, 0],
    ["ArrowUp", 1, 0],
    ["ArrowUp", 0, 2],
    ["ArrowUp", -1, 2],
    ["Home", 2, 0],
    ["End", 0, 2],
  ])("%s from item %i of three goes to item %i", (key, current, expected) => {
    expect(menuFocusAfter(key, current, 3)).toBe(expected);
  });

  it("treats an index out of range as nothing focused", () => {
    expect(menuFocusAfter("ArrowDown", 7, 3)).toBe(0);
    expect(menuFocusAfter("ArrowUp", 7, 3)).toBe(2);
  });

  it("does not move on other keys", () => {
    expect(menuFocusAfter("Enter", 1, 3)).toBeNull();
    expect(menuFocusAfter("a", 1, 3)).toBeNull();
  });

  it("does not move in an empty menu", () => {
    expect(menuFocusAfter("ArrowDown", -1, 0)).toBeNull();
  });
});
