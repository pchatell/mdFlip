// Steps of the `mermaid` epic, on the UI with the backend mocked.
// - "Render Mermaid diagrams in preview" (issue #24). "When I open it" is
//   in steps/layout.ts.
import { expect, type Locator, type Page } from "@playwright/test";
import type { MockFile } from "../support/mock-backend";
import { preview } from "./preview";
import { Given, Then } from "./fixtures";

/**
 * A small diagram of each type the story names: its source, the
 * `aria-roledescription` Mermaid gives its SVG, and a label drawn in it.
 */
const diagrams: Record<string, { source: string; role: RegExp; label: string }> = {
  flowchart: {
    source: "flowchart TD\n    A[Start] --> B{Ready?}\n    B -->|yes| C[Go]\n",
    role: /^flowchart/,
    label: "Start",
  },
  sequence: {
    source: "sequenceDiagram\n    Alice->>Bob: Hello Bob\n    Bob-->>Alice: Hi Alice\n",
    role: /^sequence$/,
    label: "Hello Bob",
  },
  class: {
    source: "classDiagram\n    Animal <|-- Duck\n    Animal : +int age\n",
    role: /^classDiagram$/,
    label: "Duck",
  },
  gantt: {
    source:
      "gantt\n    dateFormat YYYY-MM-DD\n    title Release plan\n    section Build\n    Write code :a1, 2026-01-01, 3d\n",
    role: /^gantt$/,
    label: "Write code",
  },
  state: {
    source: "stateDiagram-v2\n    [*] --> Still\n    Still --> Moving\n",
    role: /^stateDiagram$/,
    label: "Moving",
  },
};

/** The text of `source` as HTML, as the real renderer escapes it. */
const escape = (source: string) =>
  source.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

/**
 * A file with one `mermaid` block per source, separated by a paragraph,
 * and the HTML the real renderer (`ComrakRenderer`) gives for it.
 */
const mermaidFile = (sources: string[]): MockFile => ({
  content:
    "# Diagrams\n\n" +
    sources.map((source) => `\`\`\`mermaid\n${source}\`\`\`\n`).join("\ntext\n\n"),
  html:
    '<h1 id="user-content-diagrams">Diagrams</h1>\n' +
    sources.map((source) => `<pre class="mermaid">${escape(source)}</pre>\n`).join("<p>text</p>\n"),
});

const diagramOf = (type: string) => {
  const diagram = diagrams[type];
  if (!diagram) {
    throw new Error(`no sample ${type} diagram`);
  }
  return diagram;
};

/** The diagrams drawn in the preview, in document order. */
const drawn = (page: Page) => preview(page).locator("pre.mermaid > svg");

/** Checks `svg` is a drawn diagram: visible, laid out, with its label as text. */
async function isDrawn(svg: Locator, type: string) {
  const { role, label } = diagramOf(type);
  await expect(svg).toBeVisible();
  await expect(svg).toHaveAttribute("aria-roledescription", role);
  await expect(svg.getByText(label, { exact: true }).first()).toBeVisible();
  const box = await svg.boundingBox();
  expect(box?.width ?? 0).toBeGreaterThan(50);
  expect(box?.height ?? 0).toBeGreaterThan(20);
}

Given(
  'a file with a "mermaid" code block containing a {word} diagram',
  ({ backend, memory }, type: string) => {
    backend.addFile("diagram.md", mermaidFile([diagramOf(type).source]));
    memory.set("file", "diagram.md");
  },
);

Then("I see the {word} diagram drawn", async ({ page }, type: string) => {
  const svg = drawn(page);
  await expect(svg).toHaveCount(1);
  await isDrawn(svg, type);
  // The source is no longer shown as text.
  await expect(preview(page).getByText(diagramOf(type).source.split("\n")[0] ?? "")).toHaveCount(0);
});

/** The types of the three diagrams of the several-diagrams file, in order. */
const threeTypes = ["sequence", "flowchart", "state"];

Given('a file with three "mermaid" code blocks', ({ backend, memory }) => {
  backend.addFile("diagrams.md", mermaidFile(threeTypes.map((type) => diagramOf(type).source)));
  memory.set("file", "diagrams.md");
});

Then("I see three diagrams in document order", async ({ page }) => {
  const svgs = drawn(page);
  await expect(svgs).toHaveCount(3);
  for (const [index, type] of threeTypes.entries()) {
    await isDrawn(svgs.nth(index), type);
  }
  const ids = await svgs.evaluateAll((elements) => elements.map((element) => element.id));
  expect(new Set(ids).size).toBe(3);
  // Document order on the screen too: each one below the one before.
  const tops = await svgs.evaluateAll((elements) =>
    elements.map((element) => element.getBoundingClientRect().top),
  );
  expect(tops).toEqual([...tops].sort((a, b) => a - b));
});

// - "Report Mermaid syntax errors" (issue #25).

/** The error shown in place of a diagram Mermaid cannot draw. */
const diagramError = (page: Page) => preview(page).locator("pre.mermaid [role=alert]");

Given(
  'a file with a "mermaid" block containing {string}',
  ({ backend, memory }, source: string) => {
    backend.addFile("invalid.md", mermaidFile([`${source}\n`]));
    memory.set("file", "invalid.md");
    memory.set("source", source);
  },
);

Then("I see an error message in place of the diagram", async ({ page, memory }) => {
  const alert = diagramError(page);
  await expect(alert).toHaveCount(1);
  await expect(alert).toBeVisible();
  // No diagram is drawn, and the error sits in the diagram's block, where
  // the source still shows so that the writer can find what to fix.
  await expect(drawn(page)).toHaveCount(0);
  await expect(preview(page).locator("pre.mermaid")).toHaveCount(1);
  await expect(preview(page).locator("pre.mermaid")).toContainText(memory.get("source") ?? "");
  // Mermaid's own error element, left in the body, is gone too (ADR 0016).
  await expect(page.locator("body > [id^='dmermaid-diagram-']")).toHaveCount(0);
});

Then("the message says what is wrong", async ({ page }) => {
  // Mermaid's own parser error, not a fixed sentence: it names the line
  // (as Mermaid counts it), quotes the source and says what it expected
  // where the diagram stops.
  const alert = diagramError(page);
  await expect(alert).toContainText(/^Parse error on line \d+:/);
  await expect(alert).toContainText("graph TD; A-->");
  await expect(alert).toContainText(/Expecting .*got 'EOF'/);
});

Given(
  "a file with an invalid diagram followed by a paragraph {string}",
  ({ backend, memory }, text: string) => {
    const file = mermaidFile(["graph TD; A-->\n"]);
    backend.addFile("invalid.md", {
      content: `${file.content}\n${text}\n`,
      html: `${file.html}<p>${text}</p>\n`,
    });
    memory.set("file", "invalid.md");
  },
);

Then("I see the paragraph {string}", async ({ page }, text: string) => {
  await expect(diagramError(page)).toBeVisible();
  const paragraph = preview(page).getByText(text, { exact: true });
  await expect(paragraph).toBeVisible();
  await expect(paragraph).toHaveJSProperty("tagName", "P");
});
