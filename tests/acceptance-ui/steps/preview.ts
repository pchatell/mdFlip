// Steps of the `preview` epic, on the UI with the backend mocked.
// - "Render a Markdown file on open" (issue #18).
import { expect, type Page } from "@playwright/test";
import type { MockFile } from "../support/mock-backend";
import { Then } from "./fixtures";

/** The rendered document in the window. */
export const preview = (page: Page) => page.getByRole("article", { name: "Document preview" });

/** A Markdown file and the HTML the real renderer (`ComrakRenderer`) gives for it. */
export const sampleFile = {
  content: "# Notes\n\nSome *Markdown* text.\n",
  html: '<h1 id="user-content-notes">Notes</h1>\n<p>Some <em>Markdown</em> text.</p>\n',
} satisfies MockFile;

Then("I see the rendered document, not the source text", async ({ page }) => {
  const document = preview(page);
  await expect(document.getByRole("heading", { level: 1, name: "Notes" })).toBeVisible();
  await expect(document.locator("em")).toHaveText("Markdown");
  await expect(page.getByText("# Notes")).toHaveCount(0);
  await expect(page.getByText("*Markdown*")).toHaveCount(0);
});
