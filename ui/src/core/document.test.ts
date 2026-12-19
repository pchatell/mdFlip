import { describe, expect, it } from "vitest";
import { afterOpen, emptyScreen, errorMessage, toOpenError, type Screen } from "./document";

const notes = {
  path: "/docs/notes.md",
  fileName: "notes.md",
  content: "# Notes",
  html: "<h1>Notes</h1>\n",
};
const showingNotes: Screen = { document: notes, error: null };

describe("afterOpen", () => {
  it("shows an opened document and clears any error", () => {
    const screen = afterOpen(
      { document: null, error: "old" },
      { status: "opened", document: notes },
    );
    expect(screen).toEqual({ document: notes, error: null });
  });

  it("changes nothing when the dialog is cancelled", () => {
    expect(afterOpen(showingNotes, { status: "cancelled" })).toBe(showingNotes);
  });

  it("shows a message and keeps the document when the file cannot be read", () => {
    const screen = afterOpen(showingNotes, {
      status: "failed",
      error: { kind: "CannotRead", fileName: "locked.md" },
    });
    expect(screen).toEqual({ document: notes, error: 'The file "locked.md" cannot be read.' });
  });

  it("starts empty", () => {
    expect(emptyScreen).toEqual({ document: null, error: null });
  });
});

describe("errorMessage", () => {
  it.each([
    ["NotFound", 'The file "a.md" does not exist.'],
    ["CannotRead", 'The file "a.md" cannot be read.'],
    ["NotUtf8", 'The file "a.md" cannot be read: it is not UTF-8 text.'],
  ] as const)("explains %s", (kind, message) => {
    expect(errorMessage({ kind, fileName: "a.md" })).toBe(message);
  });

  it("still reads well without a file name", () => {
    expect(errorMessage({ kind: "CannotRead", fileName: "" })).toBe("The file cannot be read.");
  });
});

describe("toOpenError", () => {
  it("keeps an error of the contract", () => {
    expect(toOpenError({ kind: "NotUtf8", fileName: "a.md" })).toEqual({
      kind: "NotUtf8",
      fileName: "a.md",
    });
  });

  it("tolerates a missing file name", () => {
    expect(toOpenError({ kind: "NotFound" })).toEqual({ kind: "NotFound", fileName: "" });
  });

  it.each([["a string"], [null], [undefined], [{ kind: "Other", fileName: "a.md" }], [42]])(
    "reads %j as a file that cannot be read",
    (value) => {
      expect(toOpenError(value)).toEqual({ kind: "CannotRead", fileName: "" });
    },
  );
});
