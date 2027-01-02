// Steps of the `editing` epic, on the UI.
// - "Search and replace text" (issue #31).
// Edit mode is reached through #27: until then the editor is mounted alone
// on `editor-harness.html`, with the document a step supplies. The search
// panel opens with the editor's shortcut, Ctrl+F.
import { expect, type Page } from "@playwright/test";
import { Given, Then, When } from "./fixtures";

/** The document of the background: "cat" three times, among other words. */
const catDocument = "# Pets\n\nThe cat sleeps.\nA black cat and a white Cat.\n";

/** The editable source text of the editor. */
const source = (page: Page) => page.getByRole("textbox", { name: "Markdown source", exact: true });

/** The search panel of the editor. */
const panel = (page: Page) => page.getByRole("search", { name: "Search and replace" });

/** The text the editor holds, as the page recorded it. */
async function editorText(page: Page): Promise<string> {
  return page.evaluate(() => {
    const changes = window.editorHarness?.changes ?? [];
    return changes.at(-1)?.buffer.text ?? window.editorHarness?.content ?? "";
  });
}

/** How many times `word` appears in the text, in any case. */
function occurrences(text: string, word: string): number {
  return text.toLowerCase().split(word.toLowerCase()).length - 1;
}

/**
 * Puts the caret at the start of the document, opens the search panel with
 * Ctrl+F and types `query` into its search field.
 */
async function search(page: Page, query: string) {
  await source(page).click();
  await page.keyboard.press("Control+Home");
  await page.keyboard.press("Control+f");
  const field = panel(page).getByRole("textbox", { name: "Find", exact: true });
  await expect(field).toBeFocused();
  await page.keyboard.type(query);
}

/** Searches `query` and types `replacement` into the replace field. */
async function searchAndFillReplacement(page: Page, query: string, replacement: string) {
  await search(page, query);
  await panel(page).getByRole("textbox", { name: "Replace", exact: true }).fill(replacement);
}

Given(
  "a document containing {string} three times is open in edit mode",
  async ({ page }, word: string) => {
    expect(occurrences(catDocument, word)).toBe(3);
    await page.addInitScript((text) => {
      window.editorHarness = { content: text };
    }, catDocument);
    await page.goto("/editor-harness.html");
    await expect(source(page)).toBeVisible();
  },
);

When("I search for {string}", async ({ page }, query: string) => {
  await search(page, query);
});

When(
  "I replace the current occurrence of {string} with {string}",
  async ({ page }, query: string, replacement: string) => {
    await searchAndFillReplacement(page, query, replacement);
    await panel(page).getByRole("button", { name: "Replace", exact: true }).click();
  },
);

When(
  "I replace all {string} with {string}",
  async ({ page }, query: string, replacement: string) => {
    await searchAndFillReplacement(page, query, replacement);
    await panel(page).getByRole("button", { name: "Replace all", exact: true }).click();
  },
);

Then("the three occurrences are highlighted", async ({ page }) => {
  const matches = source(page).locator(".cm-searchMatch");
  await expect(matches).toHaveCount(3);
  await expect(matches).toHaveText([/^cat$/i, /^cat$/i, /^cat$/i]);
  // The current one stands out from the others.
  await expect(source(page).locator(".cm-searchMatch-selected")).toHaveCount(1);
  const [other, current] = await Promise.all([
    matches.nth(1).evaluate((element) => getComputedStyle(element).backgroundColor),
    matches.nth(0).evaluate((element) => getComputedStyle(element).backgroundColor),
  ]);
  expect(other).not.toBe("rgba(0, 0, 0, 0)");
  expect(current).not.toBe(other);
});

// Scoped to this story: "I see {string}" of #92 checks the empty state.
Then("I see {string}", { tags: "@issue-31" }, async ({ page }, status: string) => {
  await expect(panel(page).getByRole("status")).toHaveText(status);
});

Then(
  "the document contains {string} twice and {string} once",
  async ({ page }, twice: string, once: string) => {
    await expect.poll(async () => occurrences(await editorText(page), twice)).toBe(2);
    expect(occurrences(await editorText(page), once)).toBe(1);
  },
);

Then("the document contains {string} three times", async ({ page }, word: string) => {
  await expect.poll(async () => occurrences(await editorText(page), word)).toBe(3);
  expect(occurrences(await editorText(page), "cat")).toBe(0);
});
