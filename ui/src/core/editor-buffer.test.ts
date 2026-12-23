import { describe, expect, it } from "vitest";
import { lineCount, toEditorBuffer } from "./editor-buffer";

describe("lineCount", () => {
  it("counts one line for an empty text, as the editor shows one", () => {
    expect(lineCount("")).toBe(1);
  });

  it("counts every line separated by a newline", () => {
    expect(lineCount("# Notes\n\nFirst point")).toBe(3);
  });

  it("counts the empty line after a trailing newline", () => {
    expect(lineCount("one\ntwo\n")).toBe(3);
  });

  it("treats a Windows line ending as one line break", () => {
    expect(lineCount("one\r\ntwo\r\n")).toBe(3);
  });

  it("treats a lone carriage return as a line break", () => {
    expect(lineCount("one\rtwo")).toBe(2);
  });
});

describe("toEditorBuffer", () => {
  it("keeps the text and its line count", () => {
    expect(toEditorBuffer("a\nb")).toEqual({ text: "a\nb", lineCount: 2 });
  });
});
