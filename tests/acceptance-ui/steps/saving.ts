// Steps of the `files` epic, on the UI with the backend mocked.
// - "Save changes to a file" (issue #10).
// Edit mode is reached through #27: until then "{string} is open in edit
// mode" (steps/editor.ts) mounts the editor alone on `editor-harness.html`,
// with the file name of the view header and the file opened in the mocked
// backend, which `save_document` writes to.
import { expect, type Page } from "@playwright/test";
import { editorText, source } from "./editor";
import { Given, Then, When } from "./fixtures";

/** The text typed at the end of the document. */
const typed = "A third point.";

/** The `•` after the file name of the view header. */
const indicator = (page: Page) =>
  page.locator(".view-header").getByRole("img", { name: "unsaved changes", exact: true });

Given("I have changed its content", async ({ page, memory }) => {
  const before = await editorText(page);
  await source(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(typed);
  const changed = `${before}${typed}`;
  await expect.poll(() => editorText(page)).toBe(changed);
  memory.set("changes", changed);
});

Given("{string} has become read-only", ({ backend }, name: string) => {
  backend.makeReadOnly(name);
});

When("I press the save shortcut", async ({ page }) => {
  await page.keyboard.press("Control+s");
});

Then("the window shows that the document has unsaved changes", async ({ page }) => {
  await expect(page.locator(".view-header")).toContainText("notes.md");
  await expect(indicator(page)).toBeVisible();
  await expect(indicator(page)).toHaveText("•");
});

Then("{string} on disk contains my changes", async ({ backend, memory }, name: string) => {
  const changes = memory.get("changes");
  expect(changes, "no change was made").toBeDefined();
  await expect.poll(() => backend.onDisk(name)).toBe(changes);
});

Then("the unsaved changes indicator disappears", async ({ page }) => {
  await expect(indicator(page)).toHaveCount(0);
  await expect(page.locator(".view-header")).toHaveText("notes.md");
});

Then("I see an error message saying the file cannot be saved", async ({ page }) => {
  await expect(page.getByRole("alert")).toHaveText('The file "notes.md" cannot be saved.');
});

Then("my changes are still in the editor", async ({ page, backend, memory }) => {
  const changes = memory.get("changes") ?? "";
  expect(await editorText(page)).toBe(changes);
  await expect(source(page)).toContainText(typed);
  await expect(indicator(page)).toBeVisible();
  expect(backend.onDisk("notes.md")).not.toBe(changes);
});
