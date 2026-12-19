// Steps of the `files` epic, on the UI with the backend mocked.
// - "Open a Markdown file from disk" (issue #9).
import { expect, type Page } from "@playwright/test";
import { Given, Then, When } from "./fixtures";

const content = (page: Page) => page.getByLabel("Document content");

async function openFile(page: Page, backend: { choose(name: string): void }, name: string) {
  backend.choose(name);
  await page.getByRole("button", { name: "Open" }).click();
}

// A readable document is displayed first, so that the scenario can check it
// stays on screen after the failure.
Given(
  "a file {string} that I am not allowed to read",
  async ({ page, backend, memory }, name: string) => {
    const previous = "# Previous\n\nThe document read before.\n";
    backend.addFile("previous.md", { content: previous });
    backend.addFile(name, { error: "CannotRead" });
    await page.goto("/");
    await openFile(page, backend, "previous.md");
    await expect(content(page)).toHaveText(previous);
    memory.set("displayed", previous);
    memory.set("file", name);
  },
);

When("I open {string}", async ({ page, backend }, name: string) => {
  await openFile(page, backend, name);
});

Then("I see an error message saying the file cannot be read", async ({ page, memory }) => {
  const alert = page.getByRole("alert");
  await expect(alert).toContainText("cannot be read");
  await expect(alert).toContainText(memory.get("file") ?? "");
});

Then("the previously displayed document is unchanged", async ({ page, memory }) => {
  await expect(content(page)).toHaveText(memory.get("displayed") ?? "");
});
