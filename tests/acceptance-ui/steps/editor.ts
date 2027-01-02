// Steps of the `editing` epic, on the UI.
// - "Edit text with Markdown syntax highlighting" (issue #28).
// - "Highlight Mermaid syntax in mermaid blocks" (issue #29).
// Edit mode is reached through #27: until then the editor is mounted alone
// on `editor-harness.html`, with the document a step supplies.
import { expect, type Page } from "@playwright/test";
import { Given, Then, When } from "./fixtures";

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

/** The editable source text of the editor. */
const source = (page: Page) => page.getByRole("textbox", { name: "Markdown source", exact: true });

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

Given("I am in edit mode", async ({ page }) => {
  await openEditor(page, "");
});

Given("I am in edit mode and have typed {string}", async ({ page }, text: string) => {
  await openEditor(page, "");
  await source(page).click();
  await page.keyboard.type(text);
  await expect.poll(() => editorText(page)).toBe(text);
});

Given("{string} is open in edit mode", async ({ page }) => {
  await openEditor(page, notes);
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

Then("I see a line number next to each line", async ({ page }) => {
  const lines = source(page).locator(".cm-line");
  const lineCount = notes.split("\n").length;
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

// Steps of "Highlight Mermaid syntax in mermaid blocks" (issue #29).

/** A fenced code block of `language` holding `code`. */
const fence = (language: string, code: string) => `\`\`\`${language}\n${code}\n\`\`\``;

/** A regular expression matching exactly `text`. */
const exactly = (text: string) => new RegExp(`^${text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`);

/** The elements the editor marks as Mermaid syntax (`mmd-keyword`, `mmd-operator`, ...). */
const mermaidSyntax = (page: Page) => source(page).locator('[class*="mmd-"]');

When(
  "I type a {string} block containing {string}",
  async ({ page }, language: string, code: string) => {
    const block = fence(language, code);
    await source(page).click();
    // Line by line: Enter starts a line, like a writer's keystroke.
    const lines = block.split("\n");
    for (const [n, line] of lines.entries()) {
      if (n > 0) {
        await page.keyboard.press("Enter");
      }
      await page.keyboard.type(line);
    }
    await expect.poll(() => editorText(page)).toBe(block);
  },
);

Then(
  "{string}, {string} and {string} are highlighted as Mermaid syntax",
  async ({ page }, first: string, second: string, third: string) => {
    for (const text of [first, second, third]) {
      await expect(
        mermaidSyntax(page).filter({ hasText: exactly(text) }),
        `"${text}" is not marked as Mermaid syntax`,
      ).toHaveCount(1);
    }
  },
);

Given("a {string} block followed by {string}", async ({ page }, language: string, text: string) => {
  await openEditor(page, `${fence(language, "graph TD\n  A --> B")}\n${text}\n`);
});

Given(
  "a {string} code block containing {string}",
  async ({ page }, language: string, code: string) => {
    await openEditor(page, `${fence(language, code)}\n`);
  },
);

When("I view the source in edit mode", async ({ page }) => {
  await expect(source(page)).toBeVisible();
  await expect(source(page).locator(".cm-line").first()).toHaveText(/^```/);
});

Then("{string} is highlighted as a heading", async ({ page }, text: string) => {
  const line = source(page).locator(".cm-line", { hasText: exactly(text) });
  await expect(line).toHaveCount(1);
  // The heading text, without its `#` marks, carries the heading class.
  const words = text.replace(/^#+\s*/, "");
  await expect(line.locator(".md-heading:not(.md-mark)", { hasText: words })).toHaveCount(1);
  await expect(line.locator('[class*="mmd-"]')).toHaveCount(0);
  // The block before it is still Mermaid: the heading is not read as its source.
  await expect(mermaidSyntax(page).filter({ hasText: exactly("graph") })).toHaveCount(1);
});

Then("{string} is not highlighted as a Mermaid keyword", async ({ page }, word: string) => {
  const line = source(page).locator(".cm-line", { hasText: word });
  await expect(line).toHaveCount(1);
  await expect(line.locator(".mmd-keyword")).toHaveCount(0);
  await expect(mermaidSyntax(page)).toHaveCount(0);
});
