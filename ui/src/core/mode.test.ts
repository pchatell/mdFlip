import { describe, expect, it } from "vitest";
import { afterOpen, emptyScreen, type OpenedDocument, type Screen } from "./document";
import {
  afterEdit,
  DEFAULT_MODE,
  forgetMode,
  modeOf,
  modeShortcut,
  modeToggle,
  toggledMode,
  withMode,
  type Modes,
} from "./mode";

const doc = (id: number, name: string): OpenedDocument => ({
  id,
  path: `/docs/${name}`,
  fileName: name,
  content: "# Title",
  html: "<h1>Title</h1>",
});

const opened = (...documents: OpenedDocument[]): Screen =>
  documents.reduce<Screen>(
    (screen, document) => afterOpen(screen, { status: "opened", document }),
    emptyScreen,
  );

const key = (
  key: string,
  modifiers: { ctrl?: boolean; shift?: boolean; alt?: boolean; meta?: boolean } = {},
) => ({
  key,
  ctrlKey: modifiers.ctrl ?? false,
  shiftKey: modifiers.shift ?? false,
  altKey: modifiers.alt ?? false,
  metaKey: modifiers.meta ?? false,
});

describe("modes", () => {
  it("opens every tab in preview mode", () => {
    expect(DEFAULT_MODE).toBe("preview");
    expect(modeOf(new Map(), 1)).toBe("preview");
  });

  it("toggles between preview and edit", () => {
    expect(toggledMode("preview")).toBe("edit");
    expect(toggledMode("edit")).toBe("preview");
  });

  it("keeps the mode of each tab apart", () => {
    const modes: Modes = withMode(new Map(), 1, "edit");
    expect(modeOf(modes, 1)).toBe("edit");
    expect(modeOf(modes, 2)).toBe("preview");
    const both = withMode(modes, 2, "edit");
    expect(modeOf(withMode(both, 1, "preview"), 2)).toBe("edit");
    expect(modeOf(modes, 2)).toBe("preview");
  });

  it("forgets the mode of a closed tab", () => {
    const modes = withMode(withMode(new Map(), 1, "edit"), 2, "edit");
    const left = forgetMode(modes, 1);
    expect(left.has(1)).toBe(false);
    expect(modeOf(left, 2)).toBe("edit");
    expect(modes.has(1)).toBe(true);
  });
});

describe("modeToggle", () => {
  it("offers edit mode in preview, with the pencil", () => {
    expect(modeToggle("preview")).toEqual({ label: "Edit (Ctrl+E)", icon: "pencil" });
  });

  it("offers reading in edit mode, with the open book", () => {
    expect(modeToggle("edit")).toEqual({ label: "Read (Ctrl+E)", icon: "book-open" });
  });
});

describe("modeShortcut", () => {
  it("is Ctrl+E, whatever the case", () => {
    expect(modeShortcut(key("e", { ctrl: true }))).toBe(true);
    expect(modeShortcut(key("E", { ctrl: true }))).toBe(true);
  });

  it("is no other key or modifier", () => {
    expect(modeShortcut(key("e"))).toBe(false);
    expect(modeShortcut(key("w", { ctrl: true }))).toBe(false);
    expect(modeShortcut(key("E", { ctrl: true, shift: true }))).toBe(false);
    expect(modeShortcut(key("e", { ctrl: true, alt: true }))).toBe(false);
    expect(modeShortcut(key("e", { meta: true }))).toBe(false);
    expect(modeShortcut(key("e", { ctrl: true, meta: true }))).toBe(false);
  });
});

describe("afterEdit", () => {
  it("gives the tab its edited text and rendering, the others unchanged", () => {
    const notes = doc(1, "notes.md");
    const todo = doc(2, "todo.md");
    const screen = opened(notes, todo);
    const next = afterEdit(screen, 1, "# Title\n\nParagraph", "<h1>Title</h1><p>Paragraph</p>");
    expect(next.documents[0]).toEqual({
      ...notes,
      content: "# Title\n\nParagraph",
      html: "<h1>Title</h1><p>Paragraph</p>",
    });
    expect(next.documents[1]).toBe(todo);
    expect(next.displayed).toBe(2);
    expect(screen.documents[0]).toBe(notes);
  });

  it("changes nothing for a tab closed meanwhile", () => {
    const screen = opened(doc(1, "notes.md"));
    expect(afterEdit(screen, 9, "text", "<p>text</p>")).toBe(screen);
  });
});
