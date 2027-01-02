import { describe, expect, it, vi } from "vitest";
import {
  createDiagramDrawer,
  diagramErrorMessage,
  MERMAID_CONFIG,
  type DiagramBlock,
  type Mermaid,
} from "./diagrams";

/** A block of the preview holding `source`, recording what it is shown. */
function block(source: string, connected = true) {
  const shown: string[] = [];
  const errors: string[] = [];
  const value: DiagramBlock & { shown: string[]; errors: string[]; connected: boolean } = {
    source,
    shown,
    errors,
    connected,
    isConnected: () => value.connected,
    show: (svg) => shown.push(svg),
    showError: (message) => errors.push(message),
  };
  return value;
}

/** A fake Mermaid drawing `<svg id>` for each render, recording its calls. */
function fakeMermaid() {
  const mermaid = {
    initialize: vi.fn<Mermaid["initialize"]>(),
    render: vi.fn<Mermaid["render"]>((id, text) =>
      Promise.resolve({ svg: `<svg id="${id}">${text}</svg>` }),
    ),
  };
  const load = vi.fn(() => Promise.resolve(mermaid));
  return { mermaid, load };
}

describe("drawing the Mermaid diagrams of the preview", () => {
  it("does not load Mermaid when the document has no diagram", async () => {
    const { load } = fakeMermaid();
    await createDiagramDrawer(load)([]);
    expect(load).not.toHaveBeenCalled();
  });

  it("loads and configures Mermaid once, strict and with its default theme", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    await draw([block("graph TD")]);
    await draw([block("graph LR")]);
    expect(load).toHaveBeenCalledTimes(1);
    expect(mermaid.initialize).toHaveBeenCalledTimes(1);
    expect(mermaid.initialize).toHaveBeenCalledWith(MERMAID_CONFIG);
    expect(MERMAID_CONFIG).toEqual({
      startOnLoad: false,
      securityLevel: "strict",
      theme: "default",
    });
  });

  it("draws each block in document order with a unique id", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    const first = [block("a"), block("b"), block("c")];
    await draw(first);
    const again = block("d");
    await draw([again]);
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["a", "b", "c", "d"]);
    const ids = mermaid.render.mock.calls.map(([id]) => id);
    expect(new Set(ids).size).toBe(4);
    for (const id of ids) {
      expect(id).toMatch(/^mermaid-diagram-\d+$/);
    }
    expect(first.map((b) => b.shown)).toEqual(
      first.map((b, index) => [`<svg id="${ids[index]}">${b.source}</svg>`]),
    );
    expect(again.shown).toEqual([`<svg id="${ids[3]}">d</svg>`]);
  });

  it("gives unique ids across drawers too", async () => {
    const one = fakeMermaid();
    const two = fakeMermaid();
    await createDiagramDrawer(one.load)([block("a")]);
    await createDiagramDrawer(two.load)([block("b")]);
    expect(one.mermaid.render.mock.calls[0]?.[0]).not.toBe(two.mermaid.render.mock.calls[0]?.[0]);
  });

  it("skips the blocks that left the page, as when the document changed", async () => {
    const { mermaid, load } = fakeMermaid();
    const gone = block("a", false);
    const kept = block("b");
    await createDiagramDrawer(load)([gone, kept]);
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["b"]);
    expect(gone.shown).toEqual([]);
    expect(kept.shown).toHaveLength(1);
  });

  it("does not show a diagram whose block left the page while it was drawn", async () => {
    const { mermaid, load } = fakeMermaid();
    const leaving = block("a");
    mermaid.render.mockImplementationOnce((id) => {
      leaving.connected = false;
      return Promise.resolve({ svg: `<svg id="${id}"></svg>` });
    });
    await createDiagramDrawer(load)([leaving]);
    expect(leaving.shown).toEqual([]);
  });

  it("draws one document after the other, never two renders at once", async () => {
    const { mermaid, load } = fakeMermaid();
    let running = 0;
    let most = 0;
    mermaid.render.mockImplementation(async (id) => {
      running += 1;
      most = Math.max(most, running);
      await new Promise((resolve) => setTimeout(resolve, 1));
      running -= 1;
      return { svg: `<svg id="${id}"></svg>` };
    });
    const draw = createDiagramDrawer(load);
    await Promise.all([draw([block("a"), block("b")]), draw([block("c")])]);
    expect(most).toBe(1);
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["a", "b", "c"]);
  });

  it("shows Mermaid's error in place of a diagram it cannot draw, and draws the next ones", async () => {
    const { mermaid, load } = fakeMermaid();
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    mermaid.render.mockRejectedValueOnce(
      new Error("Parse error on line 1:\ngraph TD; A-->\n--------------^\nExpecting 'NODE_STRING'"),
    );
    const broken = block("graph TD; A-->");
    const fine = block("graph TD");
    await createDiagramDrawer(load)([broken, fine]);
    expect(broken.shown).toEqual([]);
    expect(broken.errors).toEqual([
      "Parse error on line 1:\ngraph TD; A-->\n--------------^\nExpecting 'NODE_STRING'",
    ]);
    expect(fine.shown).toHaveLength(1);
    expect(fine.errors).toEqual([]);
    expect(error).toHaveBeenCalledOnce();
    error.mockRestore();
  });

  it("does not show an error whose block left the page while it was drawn", async () => {
    const { mermaid, load } = fakeMermaid();
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    const leaving = block("nope");
    mermaid.render.mockImplementationOnce(() => {
      leaving.connected = false;
      return Promise.reject(new Error("Parse error"));
    });
    await createDiagramDrawer(load)([leaving]);
    expect(leaving.errors).toEqual([]);
    error.mockRestore();
  });

  it("can draw again after Mermaid failed to load", async () => {
    const { mermaid } = fakeMermaid();
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    const load = vi
      .fn<() => Promise<Mermaid>>()
      .mockRejectedValueOnce(new Error("offline"))
      .mockResolvedValue(mermaid);
    const draw = createDiagramDrawer(load);
    const first = block("a");
    await draw([first]);
    expect(first.shown).toEqual([]);
    const second = block("b");
    await draw([second]);
    expect(second.shown).toHaveLength(1);
    expect(load).toHaveBeenCalledTimes(2);
    error.mockRestore();
  });
});

describe("the message of a diagram Mermaid cannot draw", () => {
  it("is Mermaid's own error text, trimmed", () => {
    expect(diagramErrorMessage(new Error("  Parse error on line 1:\nExpecting 'EOF'\n"))).toBe(
      "Parse error on line 1:\nExpecting 'EOF'",
    );
    expect(diagramErrorMessage("No diagram type detected")).toBe("No diagram type detected");
    expect(diagramErrorMessage({ message: "Lexical error on line 2" })).toBe(
      "Lexical error on line 2",
    );
  });

  it("falls back to a general sentence when Mermaid gives no text", () => {
    for (const error of [undefined, null, 42, {}, new Error(""), "  "]) {
      expect(diagramErrorMessage(error)).toBe("Mermaid cannot draw this diagram.");
    }
  });
});
