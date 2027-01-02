// Steps of the `editing` epic, on the UI.
// - "Edit text with Markdown syntax highlighting" (issue #28).
// A file open in edit mode is opened in the window and switched with the
// mode toggle of #27 (steps/mode.ts). The other steps mount the editor
// alone on `editor-harness.html`, with the document a step supplies, which
// records each change with its time for the latency budget.
import { expect, type Page } from "@playwright/test";
import { source } from "../support/editor";
import { Given, Then, When } from "./fixtures";
import { expectEditMode, markdownFile, openInEditMode } from "./mode";

declare global {
  interface Window {
    /** Set by the page of the editor (`ui/src/harness/editor-harness.ts`). */
    editorHarness?: {
      content?: string;
      changes?: { buffer: { text: string; lineCount: number }; at: number }[];
    };
    /** The time of each `keydown`, recorded by the latency step. */
    keyDowns?: number[];
  }
}

/** The class the editor gives each kind of Markdown element. */
const highlightClasses: Record<string, string> = {
  "a heading": "md-heading",
  "bold text": "md-strong",
  "a link": "md-link",
  "inline code": "md-code",
};

/**
 * A section of a long Markdown document: a heading, a paragraph with inline
 * markup, a list and a code block, each followed by a blank line.
 */
const section = (k: number) => [
  `## Section ${k}`,
  "",
  `The first line of section ${k}, with **bold** text and \`code\`.`,
  "A second line of the paragraph, with a [link](https://example.com).",
  "",
  "- a list item",
  "- another item",
  "",
  "```",
  "let x = 1;",
  "```",
  "",
];

/** The text of a 5,000-line Markdown document, its sections one after the other. */
const largeDocument = Array.from({ length: Math.ceil(5000 / section(0).length) }, (_, k) =>
  section(k + 1),
)
  .flat()
  .slice(0, 5000)
  .join("\n");

/** The line of the large document typed into: the first line of its first paragraph. */
const typedLine = 2;

/** The document of "notes.md". */
const notes = "# Notes\n\nFirst point.\nSecond point.\n\n- a list item\n";

/** The characters typed to measure the latency, one keystroke each. */
const typedCharacters = "abcdefghijkl";

/** The latency budget of docs/architecture.md, "Performance and lightness". */
const latencyBudgetMs = 16;

/** Opens the editor with `content` and waits until it can be typed into. */
async function openEditor(page: Page, content: string) {
  await page.addInitScript((text) => {
    window.editorHarness = { content: text };
  }, content);
  await page.goto("/editor-harness.html");
  await expect(source(page)).toBeVisible();
}

/** The text the editor holds, as the page recorded it. */
async function editorText(page: Page): Promise<string> {
  return page.evaluate(() => {
    const changes = window.editorHarness?.changes ?? [];
    return changes.at(-1)?.buffer.text ?? window.editorHarness?.content ?? "";
  });
}

// As a `Given` (#28), before the window is loaded: an empty editor. As a
// `Then` (#27), once a document is open: the window shows its source text.
Given("I am in edit mode", async ({ page }) => {
  if (page.url() === "about:blank") {
    await openEditor(page, "");
  } else {
    await expectEditMode(page);
  }
});

Given("I am in edit mode and have typed {string}", async ({ page }, text: string) => {
  await openEditor(page, "");
  await source(page).click();
  await page.keyboard.type(text);
  await expect.poll(() => editorText(page)).toBe(text);
});

// A file a step did not write holds the document of "notes.md".
Given("{string} is open in edit mode", async ({ page, backend, memory }, name: string) => {
  if (!backend.hasFile(name)) {
    backend.addFile(name, markdownFile(notes));
  }
  const file = backend.file(name);
  memory.set("source", file && "content" in file ? file.content : "");
  await openInEditMode(page, backend, name);
});

Given("a file of 5,000 lines is open in edit mode", async ({ page }) => {
  await openEditor(page, largeDocument);
});

When("I type {string}", async ({ page }, text: string) => {
  await source(page).click();
  await page.keyboard.type(text);
  await expect.poll(() => editorText(page)).toBe(text);
});

When("I undo", async ({ page }) => {
  await page.keyboard.press("Control+z");
});

When("I look at the editor", async ({ page }) => {
  await expect(source(page)).toBeVisible();
});

// Each keystroke is timed from its `keydown` event to the moment the editor
// has applied the change and the page has laid it out (recorded by the
// harness), at the end of the first paragraph line of the document. The
// median of the keystrokes is compared with the budget, so one slow frame
// of the runner does not decide alone.
When("I type a character", async ({ page }) => {
  await source(page).locator(".cm-line").nth(typedLine).click();
  await page.keyboard.press("End");
  await page.evaluate(() => {
    const downs: number[] = [];
    window.keyDowns = downs;
    document.addEventListener("keydown", (event) => downs.push(event.timeStamp), {
      capture: true,
    });
  });
  for (const character of typedCharacters) {
    await page.keyboard.type(character);
    await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(resolve)));
  }
});

Then("it is highlighted as {}", async ({ page }, element: string) => {
  const className = highlightClasses[element];
  expect(className, `no highlight class for "${element}"`).toBeDefined();
  const typed = await editorText(page);
  // The element's own text, without its Markdown markup.
  const words =
    typed
      .replace(/[#*`[\]()]/g, " ")
      .trim()
      .split(/\s+/)[0] ?? "";
  const highlighted = source(page).locator(`.${className}`, { hasText: words });
  await expect(highlighted.first()).toBeVisible();
});

Then("{string} is removed", async ({ page }, text: string) => {
  await expect.poll(() => editorText(page)).toBe("");
  await expect(source(page)).not.toContainText(text);
});

Then("I see a line number next to each line", async ({ page, memory }) => {
  const lines = source(page).locator(".cm-line");
  const lineCount = (memory.get("source") ?? notes).split("\n").length;
  await expect(lines).toHaveCount(lineCount);
  const numbers = page.locator(".cm-lineNumbers .cm-gutterElement").filter({ visible: true });
  await expect(numbers).toHaveText(Array.from({ length: lineCount }, (_, n) => `${n + 1}`));
  for (let n = 0; n < lineCount; n++) {
    const line = await lines.nth(n).boundingBox();
    const number = await numbers.nth(n).boundingBox();
    expect(line && number, `line ${n + 1} or its number is not shown`).toBeTruthy();
    if (line && number) {
      // Beside the line: left of it, on the same row.
      expect(number.x + number.width).toBeLessThanOrEqual(line.x + 1);
      expect(Math.abs(number.y - line.y)).toBeLessThan(2);
    }
  }
});

Then("it appears without visible delay", async ({ page }) => {
  const line = source(page).locator(".cm-line").nth(typedLine);
  await expect(line).toHaveText(`${largeDocument.split("\n")[typedLine]}${typedCharacters}`);
  const latencies = await page.evaluate(() => {
    const downs = window.keyDowns ?? [];
    const changes = window.editorHarness?.changes ?? [];
    return changes.map((change, n) => change.at - (downs[n] ?? Number.NaN));
  });
  expect(latencies).toHaveLength(typedCharacters.length);
  const sorted = [...latencies].sort((a, b) => a - b);
  const median = sorted[Math.floor(sorted.length / 2)] ?? Number.POSITIVE_INFINITY;
  console.log(
    `typing latency on 5,000 lines: median ${median.toFixed(2)} ms, all ${sorted.map((ms) => ms.toFixed(1)).join(", ")}`,
  );
  expect(median).toBeLessThan(latencyBudgetMs);
});
