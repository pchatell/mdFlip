import { describe, expect, it } from "vitest";
import { isMermaidFence, mermaidTokens, type MermaidTokenKind } from "./mermaid-syntax";

/** Each token of `line` as its text and kind. */
function tokens(line: string): [string, MermaidTokenKind][] {
  return mermaidTokens(line).map((token) => [line.slice(token.from, token.to), token.kind]);
}

describe("isMermaidFence", () => {
  it("takes a fence whose info string is mermaid", () => {
    expect(isMermaidFence("mermaid")).toBe(true);
    expect(isMermaidFence("  mermaid  ")).toBe(true);
    expect(isMermaidFence("mermaid title")).toBe(true);
  });

  it("leaves any other fence, as the preview does", () => {
    for (const info of ["", "python", "Mermaid", "MERMAID", "mermaidjs", "text mermaid"]) {
      expect(isMermaidFence(info), info).toBe(false);
    }
  });
});

describe("mermaidTokens", () => {
  it("highlights the diagram type, the direction and the link", () => {
    expect(tokens("graph TD; A-->B")).toEqual([
      ["graph", "keyword"],
      ["TD", "keyword"],
      ["-->", "operator"],
    ]);
  });

  it("leaves node names and other characters plain", () => {
    expect(tokens("A[Start] ; B(End) & C{x}")).toEqual([]);
  });

  it("does not take a keyword inside a longer name", () => {
    expect(tokens("endpoint --- graphic")).toEqual([["---", "operator"]]);
  });

  it("knows the diagram types with a suffix", () => {
    expect(tokens("stateDiagram-v2")).toEqual([["stateDiagram-v2", "keyword"]]);
    expect(tokens("xychart-beta")).toEqual([["xychart-beta", "keyword"]]);
    expect(tokens("stateDiagram-v3")).toEqual([["stateDiagram", "keyword"]]);
  });

  it("knows the flowchart links", () => {
    for (const link of ["-->", "---", "==>", "===", "-.->", "-.-", "<-->", "~~~", "--->"]) {
      expect(tokens(`A${link}B`), link).toEqual([[link, "operator"]]);
    }
  });

  it("knows the sequence messages", () => {
    for (const message of ["->", "->>", "-->>", "-x", "--x", "-)", "--)"]) {
      expect(tokens(`Alice${message}Bob: hi`), message).toEqual([[message, "operator"]]);
    }
  });

  it("highlights statements", () => {
    expect(tokens("  subgraph one")).toEqual([["subgraph", "keyword"]]);
    expect(tokens("Note right of Bob: fine")).toEqual([
      ["Note", "keyword"],
      ["right of", "keyword"],
    ]);
    expect(tokens("end")).toEqual([["end", "keyword"]]);
  });

  it("takes a string whole, keywords inside included", () => {
    expect(tokens('A["graph --> end"]')).toEqual([['"graph --> end"', "string"]]);
    expect(tokens('A["open')).toEqual([['"open', "string"]]);
  });

  it("takes a comment to the end of the line", () => {
    expect(tokens("A --> B %% graph TD")).toEqual([
      ["-->", "operator"],
      ["%% graph TD", "comment"],
    ]);
    expect(tokens("%%{init: {}}%%")).toEqual([["%%{init: {}}%%", "comment"]]);
  });

  it("gives nothing for an empty line", () => {
    expect(mermaidTokens("")).toEqual([]);
  });
});
