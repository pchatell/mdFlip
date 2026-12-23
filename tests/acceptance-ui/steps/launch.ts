// Steps of the `files` epic, on the UI with the backend mocked.
// - "Open a Markdown file from the system" (issue #12): the system launches
//   MdFlip with a file (command line, double-click, "Open with"), and the
//   backend sends the launch to the window through `watch_launches`.
// Which argument names the file, and how a relative path resolves, is
// checked in Rust (`launch_file`, `OpenFromLaunch`).
import { expect, type Page } from "@playwright/test";
import type { MockBackend } from "../support/mock-backend";
import { Given, Then, When } from "./fixtures";
import { preview, sampleFileFor, titleOf } from "./preview";

const tabList = (page: Page) => page.getByRole("tablist", { name: "Open documents", exact: true });

/** The window shows the document `name`, and only it. */
async function expectContentOf(page: Page, name: string) {
  await expect(preview(page).getByRole("heading", { level: 1 })).toHaveText([titleOf(name)]);
}

/** The system opens `name` with MdFlip, which is already running. */
async function launch(page: Page, backend: MockBackend, name: string) {
  if (!backend.hasFile(name)) {
    backend.addFile(name, sampleFileFor(name));
  }
  if (page.url() === "about:blank") {
    await page.goto("/");
  }
  await backend.launch(name);
}

Given("{string} is open in MdFlip", async ({ page, backend }, name: string) => {
  await launch(page, backend, name);
  await expectContentOf(page, name);
});

When("I open {string} from my file explorer", async ({ page, backend }, name: string) => {
  await launch(page, backend, name);
});

Then(
  "{string} opens in a new tab of the same window",
  async ({ page, context, backend }, name: string) => {
    await expectContentOf(page, name);
    const tabs = tabList(page).getByRole("tab");
    await expect(tabs).toHaveCount(2);
    await expect(tabs.last()).toHaveText(name);
    await expect(tabs.last()).toHaveAttribute("aria-selected", "true");
    await expect(tabs.first()).toHaveAttribute("aria-selected", "false");
    expect(backend.tabNames()).toHaveLength(2);
    expect(backend.tabNames()[1]).toBe(name);
    // One window: no other page was opened.
    expect(context.pages()).toHaveLength(1);
    await expect.poll(() => backend.displayedName()).toBe(name);
  },
);

// MdFlip starts with the arguments of the command: the backend opens the
// file before the window loads, and the window gets it once it subscribes.
// No file is written: one the scenario did not create does not exist.
When("I run {string}", async ({ page, backend }, command: string) => {
  const [program, ...args] = command.split(/\s+/);
  expect(program).toBe("mdflip");
  const file = args.find((arg) => /\.(md|markdown)$/i.test(arg));
  if (file !== undefined) {
    await backend.launch(file);
  }
  await page.goto("/");
});

// With nothing open, the message shows over the empty window.
Then(
  "I see an error message saying {string} was not found",
  async ({ page, backend }, name: string) => {
    await expect(page.getByRole("alert")).toContainText(`"${name}" was not found`);
    expect(backend.tabNames()).not.toContain(name);
    if (backend.tabNames().length === 0) {
      await expect(page.getByText("No file is open", { exact: true })).toBeVisible();
      await expect(preview(page)).toHaveCount(0);
    }
  },
);
