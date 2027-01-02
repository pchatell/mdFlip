import { describe, expect, it } from "vitest";
import { afterOpen, emptyScreen, type OpenedDocument, type Screen } from "./document";
import {
  afterEdit,
  afterSave,
  displayedIsDirty,
  isDirty,
  pendingSave,
  saveErrorMessage,
  saveShortcut,
  toSaveError,
  unsavedLabel,
} from "./saving";
import { afterClose } from "./tabs";

const doc = (id: number, name: string, content: string): OpenedDocument => ({
  id,
  path: `/docs/${name}`,
  fileName: name,
  content,
  html: "",
});
const notes = doc(1, "notes.md", "# Notes\n");
const todo = doc(2, "todo.md", "# Todo\n");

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

describe("unsaved changes", () => {
  it("are none for a document just opened", () => {
    const screen = opened(notes);
    expect(isDirty(screen, 1)).toBe(false);
    expect(displayedIsDirty(screen)).toBe(false);
    expect(displayedIsDirty(emptyScreen)).toBe(false);
  });

  it("flag the tab whose text was edited, and only it", () => {
    const screen = afterEdit(opened(notes, todo), 1, "# Notes\n\nMore.\n");
    expect(isDirty(screen, 1)).toBe(true);
    expect(isDirty(screen, 2)).toBe(false);
    expect(displayedIsDirty(screen)).toBe(false);
    expect(displayedIsDirty({ ...screen, displayed: 1 })).toBe(true);
  });

  it("go away when the edit is undone back to the saved text", () => {
    const edited = afterEdit(opened(notes), 1, "changed");
    expect(isDirty(afterEdit(edited, 1, "# Notes\n"), 1)).toBe(false);
  });

  it("ignore an id that names no open document", () => {
    const screen = opened(notes);
    expect(afterEdit(screen, 9, "text")).toBe(screen);
  });

  it("of a closed tab are dropped, the others kept", () => {
    let screen = afterEdit(opened(notes, todo), 1, "a");
    screen = afterEdit(screen, 2, "b");
    const closed = afterClose(screen, 2);
    expect(isDirty(closed, 1)).toBe(true);
    expect(isDirty(closed, 2)).toBe(false);
  });
});

describe("the save shortcut", () => {
  it("is Ctrl+S", () => {
    expect(saveShortcut(key("s", { ctrl: true }))).toBe(true);
    expect(saveShortcut(key("S", { ctrl: true }))).toBe(true);
  });

  it("is no other key", () => {
    expect(saveShortcut(key("s"))).toBe(false);
    expect(saveShortcut(key("s", { ctrl: true, shift: true }))).toBe(false);
    expect(saveShortcut(key("s", { ctrl: true, alt: true }))).toBe(false);
    expect(saveShortcut(key("s", { ctrl: true, meta: true }))).toBe(false);
    expect(saveShortcut(key("w", { ctrl: true }))).toBe(false);
  });

  it("writes the edited text of the displayed tab", () => {
    const screen = afterEdit(opened(notes), 1, "changed");
    expect(pendingSave(screen)).toEqual({ id: 1, text: "changed" });
  });

  it("writes nothing without unsaved changes or a displayed tab", () => {
    expect(pendingSave(opened(notes))).toBeNull();
    expect(pendingSave(emptyScreen)).toBeNull();
    const otherTab = afterEdit(opened(notes, todo), 1, "changed");
    expect(pendingSave(otherTab)).toBeNull();
  });
});

describe("after a save", () => {
  it("the saved text is the tab's text and the indicator goes", () => {
    const edited = afterEdit(opened(notes), 1, "changed");
    const screen = afterSave(edited, 1, "changed", { status: "saved" });
    expect(isDirty(screen, 1)).toBe(false);
    expect(screen.documents[0]?.content).toBe("changed");
    expect(screen.error).toBeNull();
    expect(isDirty(afterEdit(screen, 1, "# Notes\n"), 1)).toBe(true);
  });

  it("a text edited again while saving keeps its indicator", () => {
    const edited = afterEdit(opened(notes), 1, "changed");
    const typing = afterEdit(edited, 1, "changed again");
    const screen = afterSave(typing, 1, "changed", { status: "saved" });
    expect(isDirty(screen, 1)).toBe(true);
    expect(pendingSave(screen)).toEqual({ id: 1, text: "changed again" });
  });

  it("that failed, the changes stay and a message says why", () => {
    const edited = afterEdit(opened(notes), 1, "changed");
    const screen = afterSave(edited, 1, "changed", {
      status: "failed",
      error: { kind: "CannotWrite", fileName: "notes.md" },
    });
    expect(isDirty(screen, 1)).toBe(true);
    expect(screen.documents[0]?.content).toBe("# Notes\n");
    expect(screen.error).toBe('The file "notes.md" cannot be saved.');
  });

  it("of a tab closed meanwhile, nothing changes", () => {
    const screen = opened(todo);
    expect(afterSave(screen, 1, "changed", { status: "saved" })).toBe(screen);
  });
});

describe("a failed save", () => {
  it("reads as a sentence, with or without a file name", () => {
    expect(saveErrorMessage({ kind: "CannotWrite", fileName: "notes.md" })).toBe(
      'The file "notes.md" cannot be saved.',
    );
    expect(saveErrorMessage({ kind: "NotFound", fileName: "" })).toBe("The file cannot be saved.");
  });

  it("is read from the backend's error", () => {
    expect(toSaveError({ kind: "CannotWrite", fileName: "notes.md" })).toEqual({
      kind: "CannotWrite",
      fileName: "notes.md",
    });
    expect(toSaveError({ kind: "NotFound" })).toEqual({ kind: "NotFound", fileName: "" });
  });

  it("outside the contract is a file that cannot be written", () => {
    for (const value of ["boom", null, { kind: "Other" }]) {
      expect(toSaveError(value)).toEqual({ kind: "CannotWrite", fileName: "" });
    }
  });
});

describe("the accessible name", () => {
  it("adds unsaved changes when there are some", () => {
    expect(unsavedLabel("notes.md", true)).toBe("notes.md, unsaved changes");
    expect(unsavedLabel("notes.md", false)).toBe("notes.md");
  });
});
