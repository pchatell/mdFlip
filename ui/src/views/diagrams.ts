/**
 * Draws the Mermaid blocks of the preview (#24, ADR 0016), in the app
 * theme (#26, ADR 0017). Mermaid is bundled, so it works offline, but in
 * its own chunks: `import()` fetches it with the first document that holds
 * a diagram, never at startup.
 */
import {
  createDiagramDrawer,
  MERMAID_CLASS,
  type DiagramBlock,
  type DiagramTheme,
  type DiagramTokens,
} from "../core";

/** The tokens of the theme the page shows now (ui/src/views/theme.css). */
function pageTokens(): DiagramTokens {
  const style = getComputedStyle(document.documentElement);
  const token = (name: string) => style.getPropertyValue(name).trim();
  return {
    font: token("--font-text"),
    surface: token("--color-surface"),
    border: token("--color-border"),
    muted: token("--color-muted"),
    text: token("--color-text"),
  };
}

const draw = createDiagramDrawer(async () => (await import("mermaid")).default, pageTokens);

/** The attribute set on a block once its diagram replaced its source: its theme. */
const DRAWN = "data-drawn";

/** The source of each block, kept when its diagram replaces it, for a redraw. */
const sources = new WeakMap<HTMLElement, string>();

function sourceOf(block: HTMLElement): string {
  let source = sources.get(block);
  if (source === undefined) {
    source = block.textContent ?? "";
    sources.set(block, source);
  }
  return source;
}

/**
 * Brings the Mermaid blocks of `preview` to `theme`, in document order:
 * draws the ones not drawn yet and redraws the ones drawn in another theme.
 */
export function drawDiagrams(preview: HTMLElement, theme: DiagramTheme): Promise<void> {
  const collect = () =>
    Array.from(
      preview.querySelectorAll<HTMLElement>(`pre.${MERMAID_CLASS}`),
      (block): DiagramBlock => ({
        source: sourceOf(block),
        drawnIn: () => {
          const drawn = block.getAttribute(DRAWN);
          return drawn === "light" || drawn === "dark" ? drawn : null;
        },
        isConnected: () => block.isConnected,
        show: (svg, shownTheme) => {
          // Mermaid's SVG, as it returns it: its labels are sanitized
          // (`securityLevel: "strict"`).
          block.innerHTML = svg;
          block.setAttribute(DRAWN, shownTheme);
        },
      }),
    );
  return draw(collect, theme);
}
