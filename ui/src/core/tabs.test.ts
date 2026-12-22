import { describe, expect, it } from "vitest";
import {
  afterOpen,
  displayedDocument,
  emptyScreen,
  type OpenedDocument,
  type Screen,
} from "./document";
import {
  adjacentTab,
  afterShow,
  focusedTabStep,
  positionOf,
  rememberPosition,
  shortcutStep,
  showsTabs,
  tabLabels,
} from "./tabs";

const doc = (id: number, path: string): OpenedDocument => ({
  id,
  path,
  fileName: path.split("/").at(-1) ?? path,
  content: "",
  html: "",
});
const notes = doc(1, "/docs/notes.md");
const todo = doc(2, "/docs/todo.md");
const other = doc(3, "/docs/other.md");

const opened = (...documents: OpenedDocument[]): Screen =>
  documents.reduce<Screen>(
    (screen, document) => afterOpen(screen, { status: "opened", document }),
    emptyScreen,
  );

const key = (key: string, modifiers: { ctrl?: boolean; shift?: boolean; alt?: boolean } = {}) => ({
  key,
  ctrlKey: modifiers.ctrl ?? false,
  shiftKey: modifiers.shift ?? false,
  altKey: modifiers.alt ?? false,
  metaKey: false,
});

describe("opening documents", () => {
  it("gives a second document its own tab and displays it", () => {
    const screen = opened(notes, todo);
    expect(screen.documents).toEqual([notes, todo]);
    expect(displayedDocument(screen)).toBe(todo);
  });

  it("displays the tab of a document already open, without a new tab", () => {
    const screen = opened(notes, todo, { ...notes, content: "read again" });
    expect(screen.documents).toEqual([notes, todo]);
    expect(displayedDocument(screen)).toBe(notes);
  });
});

describe("showsTabs", () => {
  it("shows no tab bar for no document or a single one", () => {
    expect(showsTabs(emptyScreen)).toBe(false);
    expect(showsTabs(opened(notes))).toBe(false);
  });

  it("shows the tab bar from two documents on", () => {
    expect(showsTabs(opened(notes, todo))).toBe(true);
  });
});

describe("afterShow", () => {
  it("displays the chosen tab and clears a message", () => {
    const screen = afterShow({ ...opened(notes, todo), error: "old" }, notes.id);
    expect(displayedDocument(screen)).toBe(notes);
    expect(screen.error).toBeNull();
  });

  it("ignores an id that names no open document", () => {
    const screen = opened(notes, todo);
    expect(afterShow(screen, 42)).toBe(screen);
  });
});

describe("adjacentTab", () => {
  const three = opened(notes, todo, other);

  it("moves to the next tab and wraps around after the last", () => {
    expect(adjacentTab(afterShow(three, notes.id), 1)).toBe(todo.id);
    expect(adjacentTab(three, 1)).toBe(notes.id);
  });

  it("moves to the previous tab and wraps around before the first", () => {
    expect(adjacentTab(three, -1)).toBe(todo.id);
    expect(adjacentTab(afterShow(three, notes.id), -1)).toBe(other.id);
  });

  it("stays on a single tab and has nothing to move to without one", () => {
    expect(adjacentTab(opened(notes), 1)).toBe(notes.id);
    expect(adjacentTab(emptyScreen, 1)).toBeNull();
  });

  it("starts from the first tab when none is displayed", () => {
    expect(adjacentTab({ ...three, displayed: null }, 1)).toBe(todo.id);
  });
});

describe("shortcutStep", () => {
  it("reads Ctrl+Tab as next and Ctrl+Shift+Tab as previous", () => {
    expect(shortcutStep(key("Tab", { ctrl: true }))).toBe(1);
    expect(shortcutStep(key("Tab", { ctrl: true, shift: true }))).toBe(-1);
  });

  it("ignores Tab alone, other modifiers and other keys", () => {
    expect(shortcutStep(key("Tab"))).toBeNull();
    expect(shortcutStep(key("Tab", { shift: true }))).toBeNull();
    expect(shortcutStep(key("Tab", { ctrl: true, alt: true }))).toBeNull();
    expect(shortcutStep({ ...key("Tab", { ctrl: true }), metaKey: true })).toBeNull();
    expect(shortcutStep(key("w", { ctrl: true }))).toBeNull();
  });
});

describe("focusedTabStep", () => {
  it("moves right to the next tab and left to the previous one", () => {
    expect(focusedTabStep("ArrowRight")).toBe(1);
    expect(focusedTabStep("ArrowLeft")).toBe(-1);
    expect(focusedTabStep("Enter")).toBeNull();
  });
});

describe("tabLabels", () => {
  it("labels each tab with its file name", () => {
    expect([...tabLabels([notes, todo]).values()]).toEqual(["notes.md", "todo.md"]);
  });

  it("adds the folder when two open files share a name", () => {
    const work = doc(4, "C:\\work\\notes.md");
    const labels = tabLabels([notes, todo, { ...work, fileName: "notes.md" }]);
    expect(labels.get(notes.id)).toBe("notes.md (docs)");
    expect(labels.get(todo.id)).toBe("todo.md");
    expect(labels.get(work.id)).toBe("notes.md (work)");
  });

  it("falls back to the path when the file name is missing, and to the name at the root", () => {
    const labels = tabLabels([
      { ...doc(5, "/a.md"), fileName: "" },
      { ...doc(6, "a.md"), fileName: "" },
    ]);
    expect([...labels.values()]).toEqual(["a.md", "a.md"]);
  });
});

describe("reading positions", () => {
  it("brings a tab back to where it was left", () => {
    const positions = rememberPosition(rememberPosition(new Map(), 1, 480), 2, 0);
    expect(positionOf(positions, 1)).toBe(480);
    expect(positionOf(positions, 2)).toBe(0);
  });

  it("starts a tab never left at its top", () => {
    expect(positionOf(new Map(), 7)).toBe(0);
  });

  it("never keeps a negative offset and leaves the earlier map alone", () => {
    const before = new Map<number, number>();
    const after = rememberPosition(before, 1, -12);
    expect(positionOf(after, 1)).toBe(0);
    expect(before.size).toBe(0);
  });
});
