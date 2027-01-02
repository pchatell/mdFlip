/**
 * Draws the Mermaid blocks of the preview (#24, ADR 0016). Mermaid is
 * bundled, so it works offline, but in its own chunks: `import()` fetches
 * it with the first document that holds a diagram, never at startup.
 */
import { createDiagramDrawer, MERMAID_CLASS, type DiagramBlock, type Mermaid } from "../core";

/**
 * Mermaid, with the element a failed render leaves in `document.body`
 * removed (#25, ADR 0016): Mermaid lays the diagram out in a temporary
 * `#d<id>` element and does not always take it away when it rejects.
 */
async function loadMermaid(): Promise<Mermaid> {
  const mermaid = (await import("mermaid")).default;
  return {
    initialize: (config) => mermaid.initialize(config),
    render: async (id, text) => {
      try {
        return await mermaid.render(id, text);
      } catch (error) {
        document.getElementById(`d${id}`)?.remove();
        throw error;
      }
    },
  };
}

const draw = createDiagramDrawer(loadMermaid);

/** The attribute set on a block once its diagram replaced its source. */
const DRAWN = "data-drawn";

/** The attribute set on a block that shows Mermaid's error (#25). */
const FAILED = "data-error";

/** Draws, in document order, the Mermaid blocks of `preview` not drawn yet. */
export function drawDiagrams(preview: HTMLElement): Promise<void> {
  const blocks = preview.querySelectorAll<HTMLElement>(
    `pre.${MERMAID_CLASS}:not([${DRAWN}]):not([${FAILED}])`,
  );
  return draw(
    Array.from(blocks, (block): DiagramBlock => ({
      source: block.textContent ?? "",
      isConnected: () =>
        block.isConnected && !block.hasAttribute(DRAWN) && !block.hasAttribute(FAILED),
      show: (svg) => {
        // Mermaid's SVG, as it returns it: its labels are sanitized
        // (`securityLevel: "strict"`).
        block.innerHTML = svg;
        block.setAttribute(DRAWN, "");
      },
      showError: (message) => {
        // Inside the block, like a drawn SVG (Svelte's `{@html}` removes
        // only the nodes it inserted), above the source the writer fixes.
        // Text only: the message may quote the source.
        const alert = document.createElement("div");
        alert.className = "mermaid-error";
        alert.setAttribute("role", "alert");
        alert.textContent = message;
        block.prepend(alert);
        block.setAttribute(FAILED, "");
      },
    })),
  );
}
