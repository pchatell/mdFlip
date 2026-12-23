// Steps of the `files` epic, on the UI with the backend mocked.
// - "Read several documents in tabs" (issue #91).
// - "Close a tab" (issue #92).
// "Given {string} is open" is in steps/layout.ts (issue #32) and "When I
// open {string}" in steps/files.ts: it opens through More options > Open…
// in the window already loaded.
import { expect, type Page } from "@playwright/test";
import type { MockBackend, MockFile } from "../support/mock-backend";
import { openFile } from "../support/view-header";
import { Given, Then, When } from "./fixtures";
import { preview, titleOf } from "./preview";

/** Paragraphs around a section, enough to push it below the fold. */
const fillerCount = 40;

/** The `id` the real renderer gives a heading (simple words only). */
const headingId = (text: string) => `user-content-${text.toLowerCase().replace(/ /g, "-")}`;

/**
 * A document titled after `name` and the HTML the real renderer gives for
 * it. A long one has filler, then a section "Usage", then more filler, so
 * that the section can be scrolled to the top; a short one fits the window.
 */
function documentFile(name: string, long: boolean): MockFile {
  const title = titleOf(name);
  const filler = (from: number) =>
    long ? Array.from({ length: fillerCount }, (_, n) => `Paragraph ${from + n} of ${title}.`) : [];
  const before = filler(1);
  const after = filler(fillerCount + 1);
  const content = [`# ${title}`, ...before, "## Usage", ...after].join("\n\n");
  const html = [
    `<h1 id="${headingId(title)}">${title}</h1>`,
    ...before.map((text) => `<p>${text}</p>`),
    `<h2 id="${headingId("Usage")}">Usage</h2>`,
    ...after.map((text) => `<p>${text}</p>`),
  ].join("\n");
  return { content: `${content}\n`, html: `${html}\n` };
}

const tabList = (page: Page) => page.getByRole("tablist", { name: "Open documents", exact: true });

const tab = (page: Page, name: string) => tabList(page).getByRole("tab", { name, exact: true });

/** Opens `name` in the window, loading it first when needed. */
async function openDocument(page: Page, backend: MockBackend, name: string, long: boolean) {
  if (!backend.hasFile(name)) {
    backend.addFile(name, documentFile(name, long));
  }
  if (page.url() === "about:blank") {
    await page.goto("/");
  }
  await openFile(page, backend, name);
  await expectContentOf(page, name);
}

/** The preview shows the document `name`, and only it. */
async function expectContentOf(page: Page, name: string) {
  const headings = preview(page).getByRole("heading", { level: 1 });
  await expect(headings).toHaveText([titleOf(name)]);
}

/** Clicks the tab `name` and waits until its document is displayed. */
async function switchTo(page: Page, backend: MockBackend, name: string) {
  await tab(page, name).click();
  await expect(tab(page, name)).toHaveAttribute("aria-selected", "true");
  await expectContentOf(page, name);
  await expect.poll(() => backend.displayedName()).toBe(name);
}

// The first document is long, with a section "Usage" below the fold; the
// second one fits the window, so it opens at its top.
Given(
  "{string} and {string} are open in tabs",
  async ({ page, backend }, first: string, second: string) => {
    await openDocument(page, backend, first, true);
    await openDocument(page, backend, second, false);
    await expect(tabList(page).getByRole("tab")).toHaveText([first, second]);
  },
);

Given(
  "I have scrolled {string} to the section {string}",
  async ({ page, backend }, name: string, section: string) => {
    if ((await tab(page, name).getAttribute("aria-selected")) !== "true") {
      await switchTo(page, backend, name);
    }
    const heading = preview(page).getByRole("heading", { name: section, exact: true });
    await expect(heading).not.toBeInViewport();
    await heading.evaluate((element) => element.scrollIntoView({ block: "start" }));
    await expect(heading).toBeInViewport();
  },
);

Given("I have switched to the tab {string}", async ({ page, backend }, name: string) => {
  await switchTo(page, backend, name);
});

When("I switch to the tab {string}", async ({ page, backend }, name: string) => {
  await switchTo(page, backend, name);
});

Given("the tab {string} is displayed", async ({ page, backend }, name: string) => {
  if ((await tab(page, name).getAttribute("aria-selected")) !== "true") {
    await switchTo(page, backend, name);
  }
  await expect(tab(page, name)).toHaveAttribute("aria-selected", "true");
  await expectContentOf(page, name);
});

// Keys are written as the user reads them: "Ctrl+Tab", "Ctrl+Shift+Tab".
When("I press {string}", async ({ page }, keys: string) => {
  await page.keyboard.press(keys.replace(/\bCtrl\b/g, "Control"));
});

// From two open documents on, its tab is selected; a document left alone
// after a close (#92) has no tab bar, only its file name in the header.
Then("I see the content of {string}", async ({ page, backend }, name: string) => {
  await expectContentOf(page, name);
  await expect(page.getByRole("alert")).toHaveCount(0);
  if (backend.tabNames().length > 1) {
    await expect(tab(page, name)).toHaveAttribute("aria-selected", "true");
  } else {
    await expect(page.getByRole("tablist")).toHaveCount(0);
    await expect(page.getByRole("banner")).toContainText(name);
  }
  // The backend knows which tab is displayed: it names it in the window title.
  await expect.poll(() => backend.displayedName()).toBe(name);
});

Then("I see the tabs {string} and {string}", async ({ page }, first: string, second: string) => {
  await expect(tabList(page).getByRole("tab")).toHaveText([first, second]);
  await expect(tab(page, second)).toHaveAttribute("aria-selected", "true");
  await expect(tab(page, first)).toHaveAttribute("aria-selected", "false");
});

// A single document keeps today's header: its file name, and no tab.
Then("I see no tab bar", async ({ page, backend }) => {
  await expect(preview(page)).toBeVisible();
  await expect(page.getByRole("tablist")).toHaveCount(0);
  await expect(page.getByRole("tab")).toHaveCount(0);
  expect(backend.tabNames()).toHaveLength(1);
  await expect(page.getByRole("banner")).toContainText(backend.displayedName() ?? "?");
});

Then("the section {string} is in view", async ({ page }, section: string) => {
  const heading = preview(page).getByRole("heading", { name: section, exact: true });
  await expect(heading).toBeInViewport();
});

Then("there are still {int} tabs", async ({ page, backend }, count: number) => {
  await expect(tabList(page).getByRole("tab")).toHaveCount(count);
  expect(backend.tabNames()).toHaveLength(count);
});

/** The close button of the tab `name`. */
const closeButton = (page: Page, name: string) =>
  tabList(page).getByRole("button", { name: `Close ${name}`, exact: true });

/** The tab `name` is gone, on screen and in the backend. */
async function expectClosed(page: Page, backend: MockBackend, name: string) {
  await expect(page.getByRole("tab", { name, exact: true })).toHaveCount(0);
  await expect.poll(() => backend.tabNames()).not.toContain(name);
}

Given("only {string} is open", async ({ page, backend }, name: string) => {
  await openDocument(page, backend, name, false);
  await expect(page.getByRole("tablist")).toHaveCount(0);
  expect(backend.tabNames()).toEqual([name]);
});

// The displayed tab closes with its close button; any other one with a
// middle click, the other way a tab closes (docs/style-guide.md, "Tabs").
When("I close the tab {string}", async ({ page, backend }, name: string) => {
  const target = tab(page, name);
  if ((await target.getAttribute("aria-selected")) === "true") {
    await expect(closeButton(page, name)).toHaveAttribute("title", "Close (Ctrl+W)");
    await closeButton(page, name).click();
  } else {
    await target.click({ button: "middle" });
  }
  await expectClosed(page, backend, name);
});

// With one document left, the header goes back to its file name.
Then("I still see the content of {string}", async ({ page, backend }, name: string) => {
  await expectContentOf(page, name);
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(page.getByRole("tablist")).toHaveCount(0);
  await expect(page.getByRole("banner")).toContainText(name);
  expect(backend.displayedName()).toBe(name);
});

Then("the tab {string} is closed", async ({ page, backend }, name: string) => {
  await expectClosed(page, backend, name);
  const left = backend.tabNames();
  expect(left).toHaveLength(1);
  await expectContentOf(page, left[0] ?? "?");
  await expect.poll(() => backend.displayedName()).toBe(left[0]);
});

// The empty state; Ctrl+W there does nothing (issue #92, Notes).
Then("I see {string}", async ({ page, backend }, text: string) => {
  await expect(page.getByText(text, { exact: true })).toBeVisible();
  await expect(preview(page)).toHaveCount(0);
  await expect(page.getByRole("tablist")).toHaveCount(0);
  expect(backend.tabNames()).toHaveLength(0);
  expect(backend.displayedName()).toBeNull();
  const commands = backend.commands.length;
  await page.keyboard.press("Control+w");
  await expect(page.getByText(text, { exact: true })).toBeVisible();
  expect(backend.commands.slice(commands)).not.toContain("close_document");
});
