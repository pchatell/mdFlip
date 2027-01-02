// Steps of the `editing` epic, on the UI with the backend mocked.
// - "Switch between preview and edit modes" (issue #27). "When I open
//   {string}" is in steps/files.ts and "When I press {string}" in
//   steps/tabs.ts. "Then I am in edit mode" is in steps/editor.ts, shared
//   with "Given I am in edit mode" of #28.
import { expect, type Page } from "@playwright/test";
import { renderSimpleMarkdown, type MockBackend } from "../support/mock-backend";
import { openFile } from "../support/view-header";
import { source } from "../support/editor";
import { Given, Then, When } from "./fixtures";
import { preview } from "./preview";

/** The labels of the mode toggle (docs/style-guide.md, "Interface"). */
const editLabel = "Edit (Ctrl+E)";
const readLabel = "Read (Ctrl+E)";

/** The "Preview ⇄ edit toggle" budget of docs/architecture.md, "Performance and lightness". */
const toggleBudgetMs = 100;

/** The mode toggle of the view header, found by its accessible name. */
const modeToggle = (page: Page, label: string) =>
  page.getByRole("banner").getByRole("button", { name: label, exact: true });

/** Opens `name` in the window, loaded first when it is not yet, in preview mode. */
async function openInPreview(page: Page, backend: MockBackend, name: string) {
  if (page.url() === "about:blank") {
    await page.goto("/");
  }
  await openFile(page, backend, name);
  await expect(preview(page)).toBeVisible();
  await expect(modeToggle(page, editLabel)).toBeVisible();
}

/** Opens `name` in the window, then switches it to edit mode with the toggle. */
export async function openInEditMode(page: Page, backend: MockBackend, name: string) {
  await openInPreview(page, backend, name);
  await modeToggle(page, editLabel).click();
  await expect(source(page)).toBeVisible();
}

/** Checks that the window shows the source text of the displayed tab. */
export async function expectEditMode(page: Page) {
  await expect(source(page)).toBeVisible();
  await expect(preview(page)).toHaveCount(0);
  await expect(modeToggle(page, readLabel)).toBeVisible();
}

/** A file the mocked backend renders as the real renderer does. */
export const markdownFile = (content: string) => ({ content, html: renderSimpleMarkdown(content) });

Given("a file {string} containing {string}", ({ backend }, name: string, content: string) => {
  backend.addFile(name, markdownFile(content));
});

Given("{string} is open in preview mode", async ({ page, backend }, name: string) => {
  await openInPreview(page, backend, name);
});

Given("I have added the line {string} below the title", async ({ page }, line: string) => {
  const editor = source(page);
  await editor.locator(".cm-line").first().click();
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.type(line);
  await expect(editor.locator(".cm-line").nth(1)).toHaveText(line);
});

When("I switch to edit mode", async ({ page }) => {
  await modeToggle(page, editLabel).click();
});

// Timed in the page, from the click to the first frame that shows the
// rendered text, against the toggle budget.
When("I switch to preview mode", async ({ page }) => {
  await expect(modeToggle(page, readLabel)).toBeVisible();
  const elapsed = await page.evaluate(async (label) => {
    const button = document.querySelector<HTMLButtonElement>(`header [aria-label="${label}"]`);
    if (!button) {
      throw new Error(`no button labelled ${label}`);
    }
    const start = performance.now();
    button.click();
    const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
    while (!document.querySelector('[aria-label="Document preview"]')) {
      if (performance.now() - start > 5000) {
        throw new Error("the preview did not come back");
      }
      await frame();
    }
    return performance.now() - start;
  }, readLabel);
  console.log(`return to preview: ${elapsed.toFixed(1)} ms`);
  expect(elapsed).toBeLessThan(toggleBudgetMs);
});

Then("I see {string} rendered as a level 1 heading", async ({ page }, text: string) => {
  await expect(
    preview(page).getByRole("heading", { level: 1, name: text, exact: true }),
  ).toBeVisible();
});

// An icon button: the label is its accessible name and its tooltip, and it
// shows an icon, no text.
Then("the mode toggle is an icon button labelled {string}", async ({ page }, label: string) => {
  const button = modeToggle(page, label);
  await expect(button).toBeVisible();
  await expect(button).toHaveAttribute("title", label);
  await expect(button.locator("svg")).toHaveCount(1);
  await expect(button).toHaveText("");
  // The first header button (docs/style-guide.md, "Mode toggle").
  await expect(page.getByRole("banner").getByRole("button").first()).toHaveAccessibleName(label);
});

Then("I see the source text {string}", async ({ page }, text: string) => {
  await expect(source(page)).toHaveText(text);
  await expect(preview(page)).toHaveCount(0);
});

Then("I see the paragraph {string} below the title", async ({ page }, text: string) => {
  const document = preview(page);
  await expect(document.locator("h1 + p")).toHaveText(text);
  await expect(source(page)).toHaveCount(0);
  await expect(modeToggle(page, editLabel)).toBeVisible();
});
