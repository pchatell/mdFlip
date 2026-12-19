// Steps of the `files` epic, on the UI with the backend mocked.
// - "Reopen a recent file" (issue #16).
import { expect, type Page } from "@playwright/test";
import { Given, Then, When } from "./fixtures";

const recentButton = (page: Page) => page.getByRole("button", { name: "Recent files" });
const recentList = (page: Page) => page.getByRole("list", { name: "Recent files" });

/** Opens the Recent files menu, freshly read from the backend. */
async function showRecentFiles(page: Page) {
  const button = recentButton(page);
  if ((await button.getAttribute("aria-expanded")) === "true") {
    await button.click();
  }
  await button.click();
  await expect(button).toHaveAttribute("aria-expanded", "true");
}

// Another recent file stays in the list, so that the scenario can check the
// list is shown and only the missing file left it.
Given(
  "{string} is in the recent files but no longer exists",
  async ({ page, backend }, name: string) => {
    backend.addFile("other.md", {
      content: "# Other\n",
      html: '<h1 id="user-content-other">Other</h1>\n',
    });
    backend.addRecent("other.md");
    backend.addRecent(name);
    await page.goto("/");
  },
);

When("I open {string} from the recent files", async ({ page }, name: string) => {
  await showRecentFiles(page);
  await recentList(page).getByRole("button", { name, exact: true }).click();
});

Then("I see a message saying {string} was not found", async ({ page }, name: string) => {
  await expect(page.getByRole("alert")).toContainText(`"${name}" was not found`);
});

Then("{string} is removed from the recent files", async ({ page }, name: string) => {
  await showRecentFiles(page);
  const list = recentList(page);
  await expect(list.getByRole("button", { name: "other.md", exact: true })).toBeVisible();
  await expect(list.getByRole("button", { name, exact: true })).toHaveCount(0);
});
