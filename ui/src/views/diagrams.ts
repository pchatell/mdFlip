/**
 * Draws the Mermaid blocks of the preview (#24, ADR 0016). Mermaid is
 * bundled, so it works offline, but in its own chunks: `import()` fetches
 * it with the first document that holds a diagram, never at startup.
 */
import { createDiagramDrawer, MERMAID_CLASS, type DiagramBlock } from "../core";

const draw = createDiagramDrawer(async () => (await import("mermaid")).default);

/** The attribute set on a block once its diagram replaced its source. */
const DRAWN = "data-drawn";

/** Draws, in document order, the Mermaid blocks of `preview` not drawn yet. */
export function drawDiagrams(preview: HTMLElement): Promise<void> {
  const blocks = preview.querySelectorAll<HTMLElement>(`pre.${MERMAID_CLASS}:not([${DRAWN}])`);
  return draw(
    Array.from(blocks, (block): DiagramBlock => ({
      source: block.textContent ?? "",
      isConnected: () => block.isConnected && !block.hasAttribute(DRAWN),
      show: (svg) => {
        // Mermaid's SVG, as it returns it: its labels are sanitized
        // (`securityLevel: "strict"`).
        block.innerHTML = svg;
        block.setAttribute(DRAWN, "");
      },
    })),
  );
}
