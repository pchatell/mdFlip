// Steps of the `preview` epic, on the UI with the backend mocked.
// - "Render a Markdown file on open" (issue #18).
// - "Render GitHub Flavored Markdown extensions" (issue #19).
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
