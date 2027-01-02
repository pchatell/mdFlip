/**
 * Mermaid diagrams of the preview (#24, ADR 0016): the backend keeps each
 * `mermaid` fence as a `<pre class="mermaid">` holding its source, and the
 * view has them drawn here, in document order. Mermaid itself is given by
 * the view (`load`), so that it is fetched only for a document with a
 * diagram and this module stays plain TypeScript.
 */

/** The class of the blocks the backend keeps for Mermaid. */
export const MERMAID_CLASS = "mermaid";

/**
 * How Mermaid runs: drawn on request only, labels sanitized (`strict`),
 * and its default theme (following the app theme is another story).
 */
export const MERMAID_CONFIG = {
  startOnLoad: false,
  securityLevel: "strict",
  theme: "default",
} as const;

/** The part of the Mermaid API the preview uses. */
export interface Mermaid {
  initialize(config: typeof MERMAID_CONFIG): void;
  render(id: string, text: string): Promise<{ svg: string }>;
}

/** A Mermaid block of the preview, as the view sees it. */
export interface DiagramBlock {
  /** The diagram source the block holds. */
  readonly source: string;
  /** Whether the block is still in the page (the document may have changed). */
  isConnected(): boolean;
  /** Shows the SVG Mermaid drew in place of the source. */
  show(svg: string): void;
  /** Shows why Mermaid cannot draw the diagram (#25), as plain text. */
  showError(message: string): void;
}

/** The message shown when Mermaid gives no text for its error. */
const UNKNOWN_ERROR = "Mermaid cannot draw this diagram.";

/**
 * What the reader is told about a diagram Mermaid cannot draw (#25):
 * Mermaid's own error text (its parser names the line and what it
 * expected), or a general sentence when it gives none.
 */
export function diagramErrorMessage(error: unknown): string {
  const text =
    typeof error === "string"
      ? error
      : typeof error === "object" && error !== null && "message" in error
        ? String(error.message)
        : "";
  return text.trim() || UNKNOWN_ERROR;
}

/** Draws the blocks of one document. */
export type DiagramDrawer = (blocks: readonly DiagramBlock[]) => Promise<void>;

/** Numbers the diagrams of the session, so that every SVG id is unique. */
let drawn = 0;

/**
 * A drawer that loads Mermaid with `load` on the first document with a
 * diagram, and then draws block after block, one document after the
 * other: Mermaid lays a diagram out in the page and cannot draw two at
 * once. A block that left the page is skipped. A diagram Mermaid cannot
 * draw shows Mermaid's error instead (#25), and the next ones are drawn.
 */
export function createDiagramDrawer(load: () => Promise<Mermaid>): DiagramDrawer {
  let mermaid: Promise<Mermaid> | null = null;
  let queue: Promise<void> = Promise.resolve();

  const ready = () =>
    (mermaid ??= load().then((loaded) => {
      loaded.initialize(MERMAID_CONFIG);
      return loaded;
    }));

  async function drawAll(blocks: readonly DiagramBlock[]) {
    let api: Mermaid;
    try {
      api = await ready();
    } catch (error) {
      mermaid = null;
      console.error("MdFlip: cannot load Mermaid", error);
      return;
    }
    for (const block of blocks) {
      if (!block.isConnected()) {
        continue;
      }
      drawn += 1;
      try {
        const { svg } = await api.render(`mermaid-diagram-${drawn}`, block.source);
        if (block.isConnected()) {
          block.show(svg);
        }
      } catch (error) {
        console.error("MdFlip: cannot draw a Mermaid diagram", error);
        if (block.isConnected()) {
          block.showError(diagramErrorMessage(error));
        }
      }
    }
  }

  return (blocks) => {
    if (blocks.length === 0) {
      return queue;
    }
    queue = queue.then(() => drawAll(blocks));
    return queue;
  };
}
