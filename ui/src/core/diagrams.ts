/**
 * Mermaid diagrams of the preview (#24, ADR 0016): the backend keeps each
 * `mermaid` fence as a `<pre class="mermaid">` holding its source, and the
 * view has them drawn here, in document order. Mermaid itself is given by
 * the view (`load`), so that it is fetched only for a document with a
 * diagram and this module stays plain TypeScript. Diagrams follow the
 * app theme (#26): a theme change redraws them from their source.
 */
import type { EffectiveTheme } from "./theme";

/** The class of the blocks the backend keeps for Mermaid. */
export const MERMAID_CLASS = "mermaid";

/**
 * The Mermaid theme of the diagrams (#26, ADR 0017): its built-in
 * `default` theme in the light app theme, its `dark` theme in the dark one.
 */
export type DiagramTheme = "default" | "dark";

/** The Mermaid theme matching the effective app theme. */
export function diagramTheme(appTheme: EffectiveTheme): DiagramTheme {
  return appTheme === "dark" ? "dark" : "default";
}

/**
 * How Mermaid runs: drawn on request only, labels sanitized (`strict`,
 * which must stay: ADR 0016), in the theme of the app.
 */
export function mermaidConfig(theme: DiagramTheme) {
  return { startOnLoad: false, securityLevel: "strict", theme } as const;
}

/** The configuration given to Mermaid. */
export type MermaidConfig = ReturnType<typeof mermaidConfig>;

/** The part of the Mermaid API the preview uses. */
export interface Mermaid {
  initialize(config: MermaidConfig): void;
  render(id: string, text: string): Promise<{ svg: string }>;
}

/** A Mermaid block of the preview, as the view sees it. */
export interface DiagramBlock {
  /** The diagram source the block holds, kept once its diagram is shown. */
  readonly source: string;
  /** The theme its diagram is shown in, or `null` while it shows its source. */
  drawnIn(): DiagramTheme | null;
  /** Whether the block is still in the page (the document may have changed). */
  isConnected(): boolean;
  /** Shows the SVG Mermaid drew, in `theme`, in place of what it showed. */
  show(svg: string, theme: DiagramTheme): void;
}

/**
 * Brings the blocks of one document to `theme`: draws the ones still
 * showing their source and redraws the ones drawn in another theme. The
 * blocks are collected when the drawing starts, not when it is requested.
 */
export type DiagramDrawer = (
  collect: () => readonly DiagramBlock[],
  theme: DiagramTheme,
) => Promise<void>;

/** Numbers the diagrams of the session, so that every SVG id is unique. */
let drawn = 0;

/**
 * A drawer that loads Mermaid with `load` on the first document with a
 * diagram, and then draws block after block, one request after the other:
 * Mermaid lays a diagram out in the page and cannot draw two at once. Each
 * request draws in the latest theme asked for, so a theme change made
 * while a document is drawn is not lost, and blocks are collected when
 * their turn comes, so none drawn meanwhile is missed. A block that left
 * the page, or already shows the theme, is skipped. A diagram Mermaid
 * cannot draw keeps what it showed (telling the reader why is story #25).
 */
export function createDiagramDrawer(load: () => Promise<Mermaid>): DiagramDrawer {
  let mermaid: Promise<Mermaid> | null = null;
  let queue: Promise<void> = Promise.resolve();
  /** The theme of the latest request. */
  let wanted: DiagramTheme = "default";
  /** The theme Mermaid was last initialized with. */
  let configured: DiagramTheme | null = null;

  const ready = () =>
    (mermaid ??= load().then(
      (loaded) => loaded,
      (error: unknown) => {
        mermaid = null;
        throw error;
      },
    ));

  /** Whether `block` is in the page and not shown in the latest theme. */
  const stale = (block: DiagramBlock) => block.isConnected() && block.drawnIn() !== wanted;

  async function drawAll(collect: () => readonly DiagramBlock[]) {
    const blocks = collect().filter(stale);
    if (blocks.length === 0) {
      return;
    }
    let api: Mermaid;
    try {
      api = await ready();
    } catch (error) {
      console.error("MdFlip: cannot load Mermaid", error);
      return;
    }
    for (const block of blocks) {
      if (!stale(block)) {
        continue;
      }
      const theme = wanted;
      if (configured !== theme) {
        api.initialize(mermaidConfig(theme));
        configured = theme;
      }
      drawn += 1;
      try {
        const { svg } = await api.render(`mermaid-diagram-${drawn}`, block.source);
        if (block.isConnected()) {
          block.show(svg, theme);
        }
      } catch (error) {
        console.error("MdFlip: cannot draw a Mermaid diagram", error);
      }
    }
  }

  return (collect, theme) => {
    wanted = theme;
    queue = queue.then(() => drawAll(collect));
    return queue;
  };
}
