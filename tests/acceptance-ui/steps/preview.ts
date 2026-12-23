// Steps of the `preview` epic, on the UI with the backend mocked.
// - "Render a Markdown file on open" (issue #18).
// - "Render GitHub Flavored Markdown extensions" (issue #19).
// - "Highlight code blocks in preview" (issue #20).
import { expect, type Page } from "@playwright/test";
import type { MockFile } from "../support/mock-backend";
import { openFile } from "../support/view-header";
import { Given, Then, When } from "./fixtures";

/** The rendered document in the window. */
export const preview = (page: Page) => page.getByRole("article", { name: "Document preview" });

/** The title of a sample file: its name without extension, capitalized ("notes.md": "Notes"). */
export function titleOf(name: string): string {
  const stem = name.replace(/\.(md|markdown)$/i, "");
  return stem.charAt(0).toUpperCase() + stem.slice(1);
}

/**
 * A Markdown file named `name` (simple words only), and the HTML the real
 * renderer (`ComrakRenderer`) gives for it: its title as a heading, then
 * one line of text.
 */
export function sampleFileFor(name: string): MockFile {
  const title = titleOf(name);
  const id = `user-content-${title.toLowerCase()}`;
  return {
    content: `# ${title}\n\nSome *Markdown* text.\n`,
    html: `<h1 id="${id}">${title}</h1>\n<p>Some <em>Markdown</em> text.</p>\n`,
  };
}

Then("I see the rendered document, not the source text", async ({ page }) => {
  const document = preview(page);
  await expect(document.getByRole("heading", { level: 1, name: "Notes" })).toBeVisible();
  await expect(document.locator("em")).toHaveText("Markdown");
  await expect(page.getByText("# Notes")).toHaveCount(0);
  await expect(page.getByText("*Markdown*")).toHaveCount(0);
});

// "Render GitHub Flavored Markdown extensions" (issue #19).

/** The open task of a Markdown file and the HTML the real renderer gives for it. */
const taskFile = (task: string): MockFile => {
  const text = task.replace(/^- \[ \] /, "");
  return {
    content: `${task}\n`,
    html: `<ul>\n<li><input type="checkbox" disabled=""> ${text}</li>\n</ul>\n`,
  };
};

Given("a file with the task {string}", async ({ page, backend, memory }, task: string) => {
  backend.addFile("tasks.md", taskFile(task));
  await page.goto("/");
  await openFile(page, backend, "tasks.md");
  await expect(preview(page).getByRole("checkbox")).toBeVisible();
  memory.set("content", taskFile(task).content);
  memory.set("displayed", await preview(page).innerHTML());
});

// The checkbox is disabled, so the click is forced: a reader's click
// reaches it all the same.
When("I click the task checkbox in preview", async ({ page, backend, memory }) => {
  memory.set("commands", String(backend.commands.length));
  const checkbox = preview(page).getByRole("checkbox");
  await expect(checkbox).toBeDisabled();
  await checkbox.click({ force: true });
});

Then("the file content is unchanged", async ({ page, backend, memory }) => {
  const checkbox = preview(page).getByRole("checkbox");
  await expect(checkbox).not.toBeChecked();
  expect(await preview(page).innerHTML()).toBe(memory.get("displayed"));
  expect(backend.commands.slice(Number(memory.get("commands")))).toEqual([]);
  expect(backend.file("tasks.md")).toEqual({
    content: memory.get("content"),
    html: expect.any(String),
  });
});

// "Highlight code blocks in preview" (issue #20). "When I open it" is in
// steps/layout.ts.

/** The code of the fenced block of the sample files. */
const sampleCode = 'let greeting = "<hello>";\n';

/**
 * A file with one fenced block of `sampleCode`, tagged `lang` or without a
 * language, and the HTML the real renderer gives for it: a language it does
 * not know, or none, gives plain escaped code with no `hl-` token.
 */
const codeFile = (lang: string): MockFile => {
  const code = sampleCode.replace(/</g, "&lt;").replace(/>/g, "&gt;");
  const attributes = lang === "" ? "" : ` class="language-${lang}"`;
  return {
    content: `# Code\n\n\`\`\`${lang}\n${sampleCode}\`\`\`\n`,
    html: `<h1 id="user-content-code">Code</h1>\n<pre><code${attributes}>${code}</code></pre>\n`,
  };
};

Given("a file with a fenced code block tagged {string}", ({ backend, memory }, lang: string) => {
  backend.addFile("code.md", codeFile(lang));
  memory.set("file", "code.md");
});

Given("a file with a fenced code block without a language", ({ backend, memory }) => {
  backend.addFile("code.md", codeFile(""));
  memory.set("file", "code.md");
});

/** The code of the block shown, as the reader reads it. */
const codeBlock = (page: Page) => preview(page).locator("pre > code");

/** Checks the code is shown, as typed, in the guide's monospace font. */
async function showsMonospaceCode(page: Page) {
  const code = codeBlock(page);
  await expect(code).toHaveText(sampleCode);
  await expect(code).toHaveCSS("font-family", /^"?Cascadia Mono"?,.*monospace$/);
  await expect(code).toHaveCSS("white-space", "pre");
}

Then("the code is shown in a monospace font", async ({ page }) => {
  await showsMonospaceCode(page);
});

Then("the code is shown in a monospace font without highlighting", async ({ page }) => {
  await showsMonospaceCode(page);
  const code = codeBlock(page);
  await expect(code.locator("span")).toHaveCount(0);
  // One colour for the whole block: the text colour of the document.
  const colours = await code.evaluate((element) => {
    const document = element.closest("article");
    return {
      code: getComputedStyle(element).color,
      text: document ? getComputedStyle(document).color : "",
    };
  });
  expect(colours.code).toBe(colours.text);
});

Then("no error is shown", async ({ page }) => {
  await expect(preview(page)).toBeVisible();
  await expect(page.getByRole("alert")).toHaveCount(0);
});
