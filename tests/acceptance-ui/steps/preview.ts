// Steps of the `preview` epic, on the UI with the backend mocked.
// - "Render a Markdown file on open" (issue #18).
import { expect, type Page } from "@playwright/test";
import type { MockFile } from "../support/mock-backend";
import { Then } from "./fixtures";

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
