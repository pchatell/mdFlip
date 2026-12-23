import { describe, expect, it } from "vitest";
import type { Screen } from "./document";
import { afterFollow, anchorTarget, HEADING_ID_PREFIX, toFollowResult } from "./links";

const notes = {
  id: 1,
  path: "/docs/notes.md",
  fileName: "notes.md",
  content: "# Notes",
  html: '<h1 id="user-content-notes">Notes</h1>\n',
};
const other = {
  id: 2,
  path: "/docs/other.md",
  fileName: "other.md",
  content: "# Other",
  html: '<h1 id="user-content-other">Other</h1>\n',
};
const showingNotes: Screen = { documents: [notes], displayed: notes.id, error: null };

describe("anchorTarget", () => {
  it.each([
    ["#install", "user-content-install"],
    [" #install ", "user-content-install"],
    ["#caf%C3%A9", "user-content-café"],
    ["#100%", "user-content-100%"],
    ["#", "user-content-"],
  ])("leads %j to the heading id %j", (href, id) => {
    expect(anchorTarget(href)).toBe(id);
  });

  it.each([["https://example.com"], ["other.md"], ["other.md#usage"], [""]])(
    "leaves %j to the backend",
    (href) => {
      expect(anchorTarget(href)).toBeNull();
    },
  );

  it("uses the prefix of the backend", () => {
    expect(HEADING_ID_PREFIX).toBe("user-content-");
  });
});

describe("toFollowResult", () => {
  it("reads each kind of the contract", () => {
    expect(toFollowResult({ kind: "external" })).toEqual({ status: "external" });
    expect(toFollowResult({ kind: "ignored" })).toEqual({ status: "ignored" });
    expect(toFollowResult({ kind: "document", document: other })).toEqual({
      status: "opened",
      document: other,
    });
  });

  it.each([
    [null],
    ["external"],
    [{ kind: "other" }],
    [{ kind: "document" }],
    [{ kind: "document", document: { path: "/a.md" } }],
    [{ kind: "document", document: { ...other, id: "2" } }],
    [{ kind: "document", document: { ...other, id: undefined } }],
  ])("reads %j as an ignored link", (value) => {
    expect(toFollowResult(value)).toEqual({ status: "ignored" });
  });
});

describe("afterFollow", () => {
  it("opens the linked document in a new tab, keeps the source tab and clears any error", () => {
    expect(
      afterFollow({ ...showingNotes, error: "old" }, { status: "opened", document: other }),
    ).toEqual({ documents: [notes, other], displayed: other.id, error: null });
  });

  it("displays the tab of a linked document already open", () => {
    const both: Screen = { documents: [notes, other], displayed: other.id, error: null };
    expect(afterFollow(both, { status: "opened", document: notes })).toEqual({
      ...both,
      displayed: notes.id,
    });
  });

  it("changes nothing for a link handed to the browser or ignored", () => {
    expect(afterFollow(showingNotes, { status: "external" })).toBe(showingNotes);
    expect(afterFollow(showingNotes, { status: "ignored" })).toBe(showingNotes);
  });

  it("says a missing file was not found and keeps the document", () => {
    expect(
      afterFollow(showingNotes, {
        status: "failed",
        error: { kind: "NotFound", fileName: "missing.md" },
      }),
    ).toEqual({ ...showingNotes, error: 'The file "missing.md" was not found.' });
  });

  it("explains any other failure like an open", () => {
    expect(
      afterFollow(showingNotes, {
        status: "failed",
        error: { kind: "NotUtf8", fileName: "a.md" },
      }).error,
    ).toBe('The file "a.md" cannot be read: it is not UTF-8 text.');
    expect(
      afterFollow(showingNotes, { status: "failed", error: { kind: "NotFound", fileName: "" } })
        .error,
    ).toBe("The file does not exist.");
  });
});
