/**
 * The Mermaid syntax of a `mermaid` fence in the editor (#29): which fences
 * hold Mermaid, and the tokens of one line of Mermaid source. Pure rules;
 * the editor (`ui/src/views/codemirror.ts`) turns the tokens into classes.
 */

/** What a Mermaid token is, each kind with its own colour. */
export type MermaidTokenKind = "keyword" | "operator" | "string" | "comment";

/** A token of a line, from `from` (included) to `to` (excluded). */
export interface MermaidToken {
  kind: MermaidTokenKind;
  from: number;
  to: number;
}

/**
 * Whether a fence's info string makes it a Mermaid block: its first word is
 * `mermaid`, in lower case, as in the preview (#24, `ComrakRenderer`).
 */
export function isMermaidFence(info: string): boolean {
  return info.trim().split(/\s+/)[0] === "mermaid";
}

/** Diagram types, directions and the words that open or close a statement. */
const keywords = new Set([
  // Diagram types.
  "graph",
  "flowchart",
  "sequenceDiagram",
  "classDiagram",
  "stateDiagram",
  "stateDiagram-v2",
  "erDiagram",
  "journey",
  "gantt",
  "pie",
  "quadrantChart",
  "requirementDiagram",
  "gitGraph",
  "C4Context",
  "C4Container",
  "C4Component",
  "C4Dynamic",
  "C4Deployment",
  "mindmap",
  "timeline",
  "kanban",
  "sankey-beta",
  "xychart-beta",
  "block-beta",
  "packet-beta",
  "architecture-beta",
  "radar-beta",
  // Directions.
  "TD",
  "TB",
  "BT",
  "RL",
  "LR",
  // Statements.
  "subgraph",
  "end",
  "direction",
  "classDef",
  "class",
  "style",
  "linkStyle",
  "click",
  "participant",
  "actor",
  "autonumber",
  "activate",
  "deactivate",
  "loop",
  "alt",
  "else",
  "opt",
  "par",
  "and",
  "critical",
  "break",
  "rect",
  "note",
  "Note",
  "over",
  "state",
  "title",
  "section",
  "dateFormat",
  "axisFormat",
  "commit",
  "branch",
  "checkout",
  "merge",
]);

/**
 * The lexical rules, tried in order at each position: the first that
 * matches gives the token. A word is one token, a keyword or not, so a
 * keyword inside a longer name (`endpoint`) is not highlighted.
 */
const rules: { kind: MermaidTokenKind | null; pattern: RegExp }[] = [
  { kind: "comment", pattern: /%%.*/y },
  { kind: "string", pattern: /"[^"]*"?/y },
  // Links and messages: `-->`, `---`, `==>`, `-.->`, `<-->`, `~~~`, `->>`, `-x`, `-)`.
  { kind: "operator", pattern: /-{1,2}(?:>>?|[x)])|<?(?:-\.+-|-{2,}|={2,}|~{3,})>?/y },
  { kind: "keyword", pattern: /(?:left|right) of\b/y },
  { kind: null, pattern: /\w+(?:-(?:v2|beta)\b)?/y },
];

/** The tokens of one line of Mermaid source, in order. */
export function mermaidTokens(line: string): MermaidToken[] {
  const tokens: MermaidToken[] = [];
  let at = 0;
  while (at < line.length) {
    const token = tokenAt(line, at);
    if (!token) {
      at += 1;
      continue;
    }
    if (token.kind) {
      tokens.push({ kind: token.kind, from: at, to: token.to });
    }
    at = token.to;
  }
  return tokens;
}

/** The token starting at `at`, its kind `null` for a plain word; none for any other character. */
function tokenAt(line: string, at: number): { kind: MermaidTokenKind | null; to: number } | null {
  for (const { kind, pattern } of rules) {
    pattern.lastIndex = at;
    const match = pattern.exec(line);
    if (match) {
      const to = at + match[0].length;
      if (kind === null) {
        return { kind: keywords.has(match[0]) ? "keyword" : null, to };
      }
      return { kind, to };
    }
  }
  return null;
}
