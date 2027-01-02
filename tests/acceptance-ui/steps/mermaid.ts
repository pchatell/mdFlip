// Steps of the `mermaid` epic, on the UI with the backend mocked.
// - "Render Mermaid diagrams in preview" (issue #24). "When I open it" is
//   in steps/layout.ts.
// - "Match diagrams to the light or dark theme" (issue #26): the light
//   theme comes from the emulated system appearance (the default choice is
//   System), the dark one from the More options menu before a file is
//   open, and the switch while reading from the system appearance. The
//   colours asserted are the tokens docs/style-guide.md gives diagrams.
import { expect, type Locator, type Page } from "@playwright/test";
import type { MockBackend, MockFile } from "../support/mock-backend";
import { openFile } from "../support/view-header";
import { preview } from "./preview";
import { chooseTheme } from "./theme";
import { Given, Then, When } from "./fixtures";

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

type Appearance = "light" | "dark";

/**
 * The fill and outline of a flowchart node in each theme, as browsers
 * compute them: `--color-surface` and `--color-border` of the theme
 * (docs/style-guide.md, "Mermaid diagrams" and "Dark theme").
 */
const nodeColours: Record<Appearance, { fill: string; stroke: string }> = {
  light: { fill: "rgb(246, 248, 250)", stroke: "rgb(216, 222, 228)" },
  dark: { fill: "rgb(37, 38, 43)", stroke: "rgb(51, 53, 59)" },
};

function appearanceOf(name: string): Appearance {
  if (name !== "light" && name !== "dark") {
    throw new Error(`Unknown theme "${name}"`);
  }
  return name;
}

/** The fill and outline of the first node of the flowchart drawn in the preview. */
const nodeColour = (page: Page) =>
  drawn(page)
    .locator(".node .label-container")
    .first()
    .evaluate((shape) => {
      const style = getComputedStyle(shape);
      return { fill: style.fill, stroke: style.stroke };
    });

/**
 * Checks the preview shows the flowchart, drawn once, in `name` colours.
 * It first waits for the block to be drawn in `name`: until then a redraw
 * may replace the SVG being measured.
 */
async function flowchartIn(page: Page, name: Appearance) {
  await expect(preview(page).locator("pre.mermaid")).toHaveAttribute("data-drawn", name);
  const svg = drawn(page);
  await expect(svg).toHaveCount(1);
  await expect.poll(() => nodeColour(page)).toEqual(nodeColours[name]);
  await isDrawn(svg, "flowchart");
  await expect(svg).toHaveAttribute("id", /^mermaid-diagram-\d+$/);
}

/** The app in `name`: light from the system appearance, dark chosen in the menu. */
async function useTheme(
  page: Page,
  backend: MockBackend,
  memory: Map<string, string>,
  name: Appearance,
) {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/");
  if (name === "dark") {
    await chooseTheme(page, backend, memory, "Dark");
  }
}

Given("the app uses the {word} theme", async ({ page, backend, memory }, name: string) => {
  await useTheme(page, backend, memory, appearanceOf(name));
});

When("I open a file with a flowchart", async ({ page, backend }) => {
  backend.addFile("flowchart.md", mermaidFile([diagramOf("flowchart").source]));
  await openFile(page, backend, "flowchart.md");
  await expect(preview(page)).toBeVisible();
});

Then("the flowchart uses {word} colours", async ({ page }, name: string) => {
  await flowchartIn(page, appearanceOf(name));
});

Given("a file with a flowchart is open in the light theme", async ({ page, backend, memory }) => {
  await useTheme(page, backend, memory, "light");
  backend.addFile("flowchart.md", mermaidFile([diagramOf("flowchart").source]));
  await openFile(page, backend, "flowchart.md");
  await flowchartIn(page, "light");
  memory.set("first diagram", (await drawn(page).getAttribute("id")) ?? "");
});

// No reload: the open document must follow the change.
When("the app switches to the dark theme", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "dark" });
});

Then("the flowchart is redrawn in dark colours", async ({ page, backend, memory }) => {
  await flowchartIn(page, "dark");
  // A new drawing, not the light one recoloured.
  await expect(drawn(page)).not.toHaveAttribute("id", memory.get("first diagram") ?? "");
  // A theme chosen in the menu while reading redraws it too.
  await chooseTheme(page, backend, memory, "Light");
  await flowchartIn(page, "light");
  await chooseTheme(page, backend, memory, "Dark");
  await flowchartIn(page, "dark");
});
