import { describe, expect, it } from "vitest";
import { emptyScreen, type Screen } from "./document";
import { afterLaunch, toLaunchResult } from "./launch";

const todo = {
  id: 1,
  path: "/docs/todo.md",
  fileName: "todo.md",
  content: "# Todo",
  html: '<h1 id="user-content-todo">Todo</h1>\n',
};
const notes = {
  id: 2,
  path: "/docs/notes.md",
  fileName: "notes.md",
  content: "# Notes",
  html: '<h1 id="user-content-notes">Notes</h1>\n',
};
const showingTodo: Screen = { documents: [todo], displayed: todo.id, error: null };

describe("toLaunchResult", () => {
  it("reads an opened document", () => {
    expect(toLaunchResult({ status: "opened", document: notes })).toEqual({
      status: "opened",
      document: notes,
    });
  });

  it("reads a failure with its kind and file name", () => {
    const error = { kind: "NotFound", fileName: "missing.md", path: "/docs/missing.md" };
    expect(toLaunchResult({ status: "failed", error })).toEqual({
      status: "failed",
      error: { kind: "NotFound", fileName: "missing.md" },
    });
  });

  it.each([
    [null],
    ["notes.md"],
    [{ status: "opened" }],
    [{ status: "opened", document: { ...notes, id: "2" } }],
    [{ status: "unknown" }],
  ])("reads %j as a file that cannot be read", (value) => {
    expect(toLaunchResult(value)).toEqual({
      status: "failed",
      error: { kind: "CannotRead", fileName: "" },
    });
  });
});

describe("afterLaunch", () => {
  it("opens the launched document in a new tab", () => {
    const screen = afterLaunch(showingTodo, { status: "opened", document: notes });
    expect(screen.documents).toEqual([todo, notes]);
    expect(screen.displayed).toBe(notes.id);
    expect(screen.error).toBeNull();
  });

  it("displays the tab of a file already open", () => {
    const screen = afterLaunch(
      { documents: [todo, notes], displayed: notes.id, error: null },
      { status: "opened", document: todo },
    );
    expect(screen.documents).toEqual([todo, notes]);
    expect(screen.displayed).toBe(todo.id);
  });

  it("says a missing file was not found over the empty state", () => {
    const screen = afterLaunch(emptyScreen, {
      status: "failed",
      error: { kind: "NotFound", fileName: "missing.md" },
    });
    expect(screen).toEqual({
      documents: [],
      displayed: null,
      error: 'The file "missing.md" was not found.',
    });
  });

  it("says a missing file was not found above the displayed document", () => {
    const screen = afterLaunch(showingTodo, {
      status: "failed",
      error: { kind: "NotFound", fileName: "missing.md" },
    });
    expect(screen.documents).toEqual([todo]);
    expect(screen.displayed).toBe(todo.id);
    expect(screen.error).toBe('The file "missing.md" was not found.');
  });

  it("says why another failure could not be opened", () => {
    const screen = afterLaunch(emptyScreen, {
      status: "failed",
      error: { kind: "NotUtf8", fileName: "binary.md" },
    });
    expect(screen.error).toBe('The file "binary.md" cannot be read: it is not UTF-8 text.');
  });

  it("clears an earlier message once a document opens", () => {
    const failed = { ...showingTodo, error: "The file was not found." };
    expect(afterLaunch(failed, { status: "opened", document: notes }).error).toBeNull();
  });
});
