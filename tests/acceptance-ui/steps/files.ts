// Steps of the `files` epic, on the UI with the backend mocked.
// - "Open a Markdown file from disk" (issue #9).
// - "When I open {string}" is shared with "Render a Markdown file on open"
//   (issue #18).
import { expect, type Page } from "@playwright/test";
import type { MockBackend } from "../support/mock-backend";
import { Given, Then, When } from "./fixtures";
import { preview, sampleFile } from "./preview";

async function openFile(page: Page, backend: MockBackend, name: string) {
  backend.choose(name);
  await page.getByRole("button", { name: "Open" }).click();
}

// A readable document is displayed first, so that the scenario can check it
// stays on screen after the failure.
Given(
  "a file {string} that I am not allowed to read",
  async ({ page, backend, memory }, name: string) => {
    backend.addFile("previous.md", {
      content: "# Previous\n\nThe document read before.\n",
      html: '<h1 id="user-content-previous">Previous</h1>\n<p>The document read before.</p>\n',
    });
    backend.addFile(name, { error: "CannotRead" });
    await page.goto("/");
    await openFile(page, backend, "previous.md");
    await expect(preview(page).getByRole("heading", { name: "Previous" })).toBeVisible();
    memory.set("displayed", await preview(page).innerHTML());
    memory.set("file", name);
  },
);

// Without an earlier step, the window is not loaded yet and the file is a
// sample Markdown document.
When("I open {string}", async ({ page, backend }, name: string) => {
  if (!backend.hasFile(name)) {
    backend.addFile(name, sampleFile);
  }
  if (page.url() === "about:blank") {
    await page.goto("/");
  }
  await openFile(page, backend, name);
});

Then("I see an error message saying the file cannot be read", async ({ page, memory }) => {
  const alert = page.getByRole("alert");
  await expect(alert).toContainText("cannot be read");
  await expect(alert).toContainText(memory.get("file") ?? "");
});

Then("the previously displayed document is unchanged", async ({ page, memory }) => {
  await expect(preview(page)).toBeVisible();
  expect(await preview(page).innerHTML()).toBe(memory.get("displayed"));
});
