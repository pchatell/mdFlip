import { describe, expect, it, vi } from "vitest";
import {
  createDiagramDrawer,
  mermaidConfig,
  type DiagramBlock,
  type DiagramDrawer,
  type DiagramTheme,
  type DiagramTokens,
  type Mermaid,
} from "./diagrams";

/** The tokens of each theme, as the page would give them. */
const tokensOf: Record<DiagramTheme, DiagramTokens> = {
  light: {
    font: "Inter",
    surface: "#f6f8fa",
    border: "#d8dee4",
    muted: "#59636e",
    text: "#1f2328",
  },
  dark: { font: "Inter", surface: "#25262b", border: "#33353b", muted: "#9a9ca5", text: "#e3e4e8" },
};

/** A drawer given the light tokens. */
const drawerOf = (load: () => Promise<Mermaid>) => createDiagramDrawer(load, () => tokensOf.light);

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

/** Draws `blocks` with `draw`, in the light theme unless told otherwise. */
const drawIn = (
  draw: DiagramDrawer,
  blocks: readonly DiagramBlock[],
  theme: DiagramTheme = "light",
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
    await drawIn(drawerOf(load), []);
    expect(load).not.toHaveBeenCalled();
  });

  it("loads and configures Mermaid once while the theme stays, strict", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = drawerOf(load);
    await drawIn(draw, [block("graph TD")]);
    await drawIn(draw, [block("graph LR")]);
    expect(load).toHaveBeenCalledTimes(1);
    expect(mermaid.initialize).toHaveBeenCalledTimes(1);
    expect(mermaid.initialize).toHaveBeenCalledWith(mermaidConfig("light", tokensOf.light));
    expect(mermaid.initialize.mock.calls[0]?.[0]).toMatchObject({
      startOnLoad: false,
      securityLevel: "strict",
    });
  });

  it("draws each block in document order with a unique id", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = drawerOf(load);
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
    await drawIn(drawerOf(one.load), [block("a")]);
    await drawIn(drawerOf(two.load), [block("b")]);
    expect(one.mermaid.render.mock.calls[0]?.[0]).not.toBe(two.mermaid.render.mock.calls[0]?.[0]);
  });

  it("skips the blocks that left the page, as when the document changed", async () => {
    const { mermaid, load } = fakeMermaid();
    const gone = block("a", false);
    const kept = block("b");
    await drawIn(drawerOf(load), [gone, kept]);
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
    await drawIn(drawerOf(load), [leaving]);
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
    const draw = drawerOf(load);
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
    await drawIn(drawerOf(load), [broken, fine]);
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
    const draw = drawerOf(load);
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
  it("is Mermaid's base theme coloured with the tokens, strict and drawn on request", () => {
    for (const theme of ["light", "dark"] as const) {
      const tokens = tokensOf[theme];
      expect(mermaidConfig(theme, tokens)).toEqual({
        startOnLoad: false,
        securityLevel: "strict",
        theme: "base",
        fontFamily: tokens.font,
        themeVariables: {
          darkMode: theme === "dark",
          useGradient: false,
          dropShadow: "none",
          fontFamily: tokens.font,
          primaryColor: tokens.surface,
          primaryBorderColor: tokens.border,
          lineColor: tokens.muted,
          primaryTextColor: tokens.text,
        },
      });
    }
  });

  it("reads the tokens when the theme changes, not before", async () => {
    const { mermaid, load } = fakeMermaid();
    let current: DiagramTheme = "light";
    const tokens = vi.fn(() => tokensOf[current]);
    const draw = createDiagramDrawer(load, tokens);
    expect(tokens).not.toHaveBeenCalled();
    const blocks = [block("a")];
    await drawIn(draw, blocks, "light");
    current = "dark";
    await drawIn(draw, blocks, "dark");
    expect(tokens).toHaveBeenCalledTimes(2);
    expect(mermaid.initialize.mock.calls.map(([config]) => config.themeVariables)).toEqual([
      expect.objectContaining({ darkMode: false, primaryColor: "#f6f8fa" }),
      expect.objectContaining({ darkMode: true, primaryColor: "#25262b" }),
    ]);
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
    await drawIn(drawerOf(load), [drawing], "dark");
    expect(order).toEqual(["initialize base", "render a"]);
    expect(drawing.themes).toEqual(["dark"]);
  });

  it("redraws the drawn blocks from their source when the theme changes", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = drawerOf(load);
    const blocks = [block("a"), block("b")];
    await drawIn(draw, blocks, "light");
    await drawIn(draw, blocks, "dark");
    expect(mermaid.initialize.mock.calls.map(([config]) => config.themeVariables.darkMode)).toEqual(
      [false, true],
    );
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["a", "b", "a", "b"]);
    expect(blocks.map((b) => b.themes)).toEqual([
      ["light", "dark"],
      ["light", "dark"],
    ]);
    const ids = mermaid.render.mock.calls.map(([id]) => id);
    expect(new Set(ids).size).toBe(4);
  });

  it("draws nothing again while the theme stays", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = drawerOf(load);
    const blocks = [block("a")];
    await drawIn(draw, blocks, "dark");
    await drawIn(draw, blocks, "dark");
    expect(mermaid.render).toHaveBeenCalledTimes(1);
  });

  it("does not load Mermaid for a theme change without any diagram", async () => {
    const { load } = fakeMermaid();
    const draw = drawerOf(load);
    await drawIn(draw, [], "light");
    await drawIn(draw, [], "dark");
    expect(load).not.toHaveBeenCalled();
  });

  it("skips the blocks that left the page when redrawing", async () => {
    const { mermaid, load } = fakeMermaid();
    const draw = drawerOf(load);
    const gone = block("a");
    const kept = block("b");
    await drawIn(draw, [gone, kept], "light");
    gone.connected = false;
    await drawIn(draw, [gone, kept], "dark");
    expect(mermaid.render.mock.calls.map(([, text]) => text)).toEqual(["a", "b", "b"]);
    expect(gone.themes).toEqual(["light"]);
    expect(kept.themes).toEqual(["light", "dark"]);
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
    const draw = drawerOf(load);
    const blocks = [block("a"), block("b"), block("c")];
    const light = drawIn(draw, blocks, "light");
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
    const draw = drawerOf(load);
    const blocks: DiagramBlock[] = [];
    const drawing = draw(() => blocks, "dark");
    const late = block("late");
    blocks.push(late);
    await drawing;
    expect(late.themes).toEqual(["dark"]);
  });
});
