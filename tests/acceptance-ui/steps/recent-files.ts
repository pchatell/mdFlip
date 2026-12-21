// Steps of the `files` epic, on the UI with the backend mocked.
// - "Reopen a recent file" (issue #16).
// The recent files are in the More options menu (issue #32).
import { expect } from "@playwright/test";
import { recentFilesList as recentList, showRecentFiles } from "../support/view-header";
import { Given, Then, When } from "./fixtures";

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
  await recentList(page).getByRole("menuitem", { name, exact: true }).click();
});

Then("I see a message saying {string} was not found", async ({ page }, name: string) => {
  await expect(page.getByRole("alert")).toContainText(`"${name}" was not found`);
});

Then("{string} is removed from the recent files", async ({ page }, name: string) => {
  await showRecentFiles(page);
  const list = recentList(page);
  await expect(list.getByRole("menuitem", { name: "other.md", exact: true })).toBeVisible();
  await expect(list.getByRole("menuitem", { name, exact: true })).toHaveCount(0);
});
