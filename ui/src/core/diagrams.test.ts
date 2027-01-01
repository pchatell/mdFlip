import { describe, expect, it, vi } from "vitest";
import {
  createDiagramDrawer,
  diagramTheme,
  mermaidConfig,
  type DiagramBlock,
  type DiagramDrawer,
  type DiagramTheme,
  type Mermaid,
} from "./diagrams";

/** A block of the preview holding `source`, recording what it is shown. */
function block(source: string, connected = true) {
  const shown: string[] = [];
  const themes: DiagramTheme[] = [];
  const value: DiagramBlock & {
    shown: string[];
    themes: DiagramTheme[];
    connected: boolean;
  } = {
    source,
    shown,
    themes,
    connected,
    drawnIn: () => themes.at(-1) ?? null,
    isConnected: () => value.connected,
    show: (svg, theme) => {
      shown.push(svg);
      themes.push(theme);
    },
  };
  return value;
}

/** Draws `blocks` with `draw`, in the default theme unless told otherwise. */
const drawIn = (
  draw: DiagramDrawer,
  blocks: readonly DiagramBlock[],
  theme: DiagramTheme = "default",
) => draw(() => blocks, theme);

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
    await drawIn(createDiagramDrawer(load), []);
    expect(load).not.toHaveBeenCalled();
  });

  it("loads and configures Mermaid once while the theme stays, strict", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    await drawIn(draw, [block("graph TD")]);
    await drawIn(draw, [block("graph LR")]);
    expect(load).toHaveBeenCalledTimes(1);
    expect(mermaid.initialize).toHaveBeenCalledTimes(1);
    expect(mermaid.initialize).toHaveBeenCalledWith({
      startOnLoad: false,
      securityLevel: "strict",
      theme: "default",
    });
  });

  it("draws each block in document order with a unique id", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    const first = [block("a"), block("b"), block("c")];
    await drawIn(draw, first);
    const again = block("d");
    await drawIn(draw, [again]);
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
    await drawIn(createDiagramDrawer(one.load), [block("a")]);
    await drawIn(createDiagramDrawer(two.load), [block("b")]);
    expect(one.mermaid.render.mock.calls[0]?.[0]).not.toBe(two.mermaid.render.mock.calls[0]?.[0]);
  });

  it("skips the blocks that left the page, as when the document changed", async () => {
    const { mermaid, load } = fakeMermaid();
    const gone = block("a", false);
    const kept = block("b");
    await drawIn(createDiagramDrawer(load), [gone, kept]);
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
    await drawIn(createDiagramDrawer(load), [leaving]);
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
    await Promise.all([drawIn(draw, [block("a"), block("b")]), drawIn(draw, [block("c")])]);
    expect(most).toBe(1);
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["a", "b", "c"]);
  });

  it("leaves the source of a diagram Mermaid cannot draw, and draws the next ones", async () => {
    const { mermaid, load } = fakeMermaid();
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    mermaid.render.mockRejectedValueOnce(new Error("Parse error"));
    const broken = block("nope");
    const fine = block("graph TD");
    await drawIn(createDiagramDrawer(load), [broken, fine]);
    expect(broken.shown).toEqual([]);
    expect(fine.shown).toHaveLength(1);
    expect(error).toHaveBeenCalledOnce();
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
    await drawIn(draw, [first]);
    expect(first.shown).toEqual([]);
    const second = block("b");
    await drawIn(draw, [second]);
    expect(second.shown).toHaveLength(1);
    expect(load).toHaveBeenCalledTimes(2);
    error.mockRestore();
  });
});

describe("the theme of the diagrams", () => {
  it("is Mermaid's default theme in the light app theme, its dark one in the dark", () => {
    expect(diagramTheme("light")).toBe("default");
    expect(diagramTheme("dark")).toBe("dark");
  });

  it("keeps Mermaid strict and drawn on request in every theme", () => {
    for (const theme of ["default", "dark"] as const) {
      expect(mermaidConfig(theme)).toEqual({
        startOnLoad: false,
        securityLevel: "strict",
        theme,
      });
    }
  });

  it("initializes Mermaid with the theme asked for before drawing", async () => {
    const { mermaid, load } = fakeMermaid();
    const order: string[] = [];
    mermaid.initialize.mockImplementation((config) => order.push(`initialize ${config.theme}`));
    mermaid.render.mockImplementation((id, text) => {
      order.push(`render ${text}`);
      return Promise.resolve({ svg: `<svg id="${id}"></svg>` });
    });
    const drawing = block("a");
    await drawIn(createDiagramDrawer(load), [drawing], "dark");
    expect(order).toEqual(["initialize dark", "render a"]);
    expect(drawing.themes).toEqual(["dark"]);
  });

  it("redraws the drawn blocks from their source when the theme changes", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    const blocks = [block("a"), block("b")];
    await drawIn(draw, blocks, "default");
    await drawIn(draw, blocks, "dark");
    expect(mermaid.initialize.mock.calls.map(([config]) => config.theme)).toEqual([
      "default",
      "dark",
    ]);
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["a", "b", "a", "b"]);
    expect(blocks.map((b) => b.themes)).toEqual([
      ["default", "dark"],
      ["default", "dark"],
    ]);
    const ids = mermaid.render.mock.calls.map(([id]) => id);
    expect(new Set(ids).size).toBe(4);
  });

  it("draws nothing again while the theme stays", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    const blocks = [block("a")];
    await drawIn(draw, blocks, "dark");
    await drawIn(draw, blocks, "dark");
    expect(mermaid.render).toHaveBeenCalledTimes(1);
  });

  it("does not load Mermaid for a theme change without any diagram", async () => {
    const { load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    await drawIn(draw, [], "default");
    await drawIn(draw, [], "dark");
    expect(load).not.toHaveBeenCalled();
  });

  it("skips the blocks that left the page when redrawing", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    const gone = block("a");
    const kept = block("b");
    await drawIn(draw, [gone, kept], "default");
    gone.connected = false;
    await drawIn(draw, [gone, kept], "dark");
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["a", "b", "b"]);
    expect(gone.themes).toEqual(["default"]);
    expect(kept.themes).toEqual(["default", "dark"]);
  });

  it("loses no block when the theme changes during a drawing, one render at a time", async () => {
    const { mermaid, load } = fakeMermaid();
    let running = 0;
    let most = 0;
    let release: () => void = () => {};
    const first = new Promise<void>((resolve) => (release = resolve));
    let calls = 0;
    mermaid.render.mockImplementation(async (id) => {
      running += 1;
      most = Math.max(most, running);
      calls += 1;
      if (calls === 1) {
        await first;
      } else {
        await new Promise((resolve) => setTimeout(resolve, 1));
      }
      running -= 1;
      return { svg: `<svg id="${id}"></svg>` };
    });
    const draw = createDiagramDrawer(load);
    const blocks = [block("a"), block("b"), block("c")];
    const light = drawIn(draw, blocks, "default");
    // The theme changes while "a" is being drawn in light.
    await vi.waitFor(() => expect(calls).toBe(1));
    const dark = drawIn(draw, blocks, "dark");
    release();
    await Promise.all([light, dark]);
    expect(most).toBe(1);
    expect(blocks.map((b) => b.drawnIn())).toEqual(["dark", "dark", "dark"]);
    // "a" was drawn in light, then redrawn; "b" and "c" went straight to dark.
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["a", "b", "c", "a"]);
  });

  it("collects the blocks when their turn comes, not when asked", async () => {
    const { load } = fakeMermaid();
    const draw = createDiagramDrawer(load);
    const blocks: DiagramBlock[] = [];
    const drawing = draw(() => blocks, "dark");
    const late = block("late");
    blocks.push(late);
    await drawing;
    expect(late.themes).toEqual(["dark"]);
  });
});
