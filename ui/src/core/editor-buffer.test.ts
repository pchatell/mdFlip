import { describe, expect, it } from "vitest";
import { lazyEditorBuffer } from "./editor-buffer";

describe("lazyEditorBuffer", () => {
  it("gives the line count without reading the text", () => {
    let reads = 0;
    const buffer = lazyEditorBuffer(2, () => {
      reads++;
      return "a\nb";
    });
    expect(buffer.lineCount).toBe(2);
    expect(reads).toBe(0);
  });

  it("reads the text when asked, once", () => {
    let reads = 0;
    const buffer = lazyEditorBuffer(2, () => {
      reads++;
      return "a\nb";
    });
    expect(buffer.text).toBe("a\nb");
    expect(buffer.text).toBe("a\nb");
    expect(reads).toBe(1);
  });
});
