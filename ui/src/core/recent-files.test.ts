import { describe, expect, it } from "vitest";
import type { Screen } from "./document";
import { afterRecentOpen, fileNameOf, toRecentFiles } from "./recent-files";

const notes = {
  id: 1,
  path: "/docs/notes.md",
  fileName: "notes.md",
  content: "# Notes",
  html: "<h1>Notes</h1>\n",
};
const showingNotes: Screen = { documents: [notes], displayed: notes.id, error: null };

describe("fileNameOf", () => {
  it.each([
    ["/home/reader/a.md", "a.md"],
    ["C:\\Users\\reader\\b.markdown", "b.markdown"],
    ["c.md", "c.md"],
    ["/docs/", "docs"],
    ["/", "/"],
  ])("reads %s as %s", (path, name) => {
    expect(fileNameOf(path)).toBe(name);
  });
});

describe("toRecentFiles", () => {
  it("keeps the order of the backend and names each file", () => {
    expect(toRecentFiles(["/docs/b.md", "/docs/a.md"])).toEqual([
      { path: "/docs/b.md", fileName: "b.md" },
      { path: "/docs/a.md", fileName: "a.md" },
    ]);
  });

  it("drops entries outside the contract", () => {
    expect(toRecentFiles(["/a.md", 42, "", null])).toEqual([{ path: "/a.md", fileName: "a.md" }]);
  });

  it.each([[null], [undefined], ["a string"], [{ path: "/a.md" }]])(
    "reads %j as no recent file",
    (value) => {
      expect(toRecentFiles(value)).toEqual([]);
    },
  );
});

describe("afterRecentOpen", () => {
  it("says a missing file was not found and left the list", () => {
    const screen = afterRecentOpen(showingNotes, {
      status: "failed",
      error: { kind: "NotFound", fileName: "a.md" },
    });
    expect(screen).toEqual({
      ...showingNotes,
      error: 'The file "a.md" was not found. It was removed from the recent files.',
    });
  });

  it("still reads well without a file name", () => {
    const screen = afterRecentOpen(showingNotes, {
      status: "failed",
      error: { kind: "NotFound", fileName: "" },
    });
    expect(screen.error).toBe("The file does not exist. It was removed from the recent files.");
  });

  it("reads any other outcome as a regular open", () => {
    expect(afterRecentOpen(showingNotes, { status: "cancelled" })).toBe(showingNotes);
    expect(
      afterRecentOpen(showingNotes, {
        status: "failed",
        error: { kind: "CannotRead", fileName: "a.md" },
      }),
    ).toEqual({ ...showingNotes, error: 'The file "a.md" cannot be read.' });
    const other = {
      id: 2,
      path: "/docs/a.md",
      fileName: "a.md",
      content: "# A",
      html: "<h1>A</h1>\n",
    };
    expect(afterRecentOpen(showingNotes, { status: "opened", document: other })).toEqual({
      documents: [notes, other],
      displayed: other.id,
      error: null,
    });
  });
});
