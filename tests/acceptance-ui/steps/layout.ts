// Steps of the `theme` epic, on the UI with the backend mocked.
// - "Read in a clean, elegant layout" (issue #32).
// The values asserted come from docs/style-guide.md, section "How tests
// check this guide". "When I open {string}" is in steps/files.ts.
import { expect, type Locator, type Page } from "@playwright/test";
import type { MockBackend, MockFile } from "../support/mock-backend";
import {
  moreOptionsButton,
  moreOptionsMenu,
  openFile,
  showMoreOptions,
} from "../support/view-header";
import { Given, Then, When } from "./fixtures";
import { preview } from "./preview";

/** The window of the guide's tests. */
const wideWindow = { width: 1280, height: 800 };

/** The guide's reading column: `46rem` at a 16 px root. */
const readingWidth = 736;

/** The labels of the view header buttons the guide allows (the mode toggle comes with #27). */
const headerButtons = ["More options", "Edit (Ctrl+E)", "Read (Ctrl+E)"];

/** Token values of the light theme, as browsers compute them. */
const colours = {
  muted: "rgb(89, 99, 110)",
  border: "rgb(216, 222, 228)",
  quoteBorder: "rgb(208, 215, 222)",
  surface: "rgb(246, 248, 250)",
};

/**
 * A document with the content that most often pushes a page sideways: a
 * long unbroken word, a long URL, a wide code line and a wide table, and
 * the HTML the renderer gives for it (the table once #19 enables GFM).
 */
const readingFile: MockFile = {
  content: "# Notes\n\nSome text.\n",
  html: [
    '<h1 id="user-content-notes">Notes</h1>',
    "<p>Some text with a long word: Donaudampfschifffahrtsgesellschaftskapitänsmützenabzeichenhersteller.</p>",
    '<p><a href="https://example.com/a/very/long/path/that/does/not/break/anywhere/at/all/index.html" rel="noopener noreferrer">https://example.com/a/very/long/path/that/does/not/break/anywhere/at/all/index.html</a></p>',
    `<pre><code>${"let wide = 1; ".repeat(20)}</code></pre>`,
    `<table>\n<thead>\n<tr>\n${Array.from({ length: 12 }, (_, n) => `<th>Column ${n + 1}</th>`).join("\n")}\n</tr>\n</thead>\n<tbody>\n<tr>\n${Array.from({ length: 12 }, (_, n) => `<td>Value ${n + 1}</td>`).join("\n")}\n</tr>\n</tbody>\n</table>`,
  ].join("\n"),
};

/** One document per typography example, and the HTML the renderer gives for it. */
const typographyFiles: Record<string, MockFile> = {
  headings: {
    content: "# One\n\n## Two\n\n### Three\n",
    html: '<h1 id="user-content-one">One</h1>\n<h2 id="user-content-two">Two</h2>\n<h3 id="user-content-three">Three</h3>\n',
  },
  "block quotes": {
    content: "> A quote.\n",
    html: "<blockquote>\n<p>A quote.</p>\n</blockquote>\n",
  },
  "code blocks": {
    content: "```\nlet x = 1;\n```\n",
    html: "<pre><code>let x = 1;\n</code></pre>\n",
  },
  tables: {
    content: "| A | B |\n| --- | --- |\n| 1 | 2 |\n",
    html: "<table>\n<thead>\n<tr>\n<th>A</th>\n<th>B</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>1</td>\n<td>2</td>\n</tr>\n</tbody>\n</table>\n",
  },
};

async function openReadingFile(page: Page, backend: MockBackend, name: string) {
  backend.addFile(name, readingFile);
  await page.goto("/");
  await openFile(page, backend, name);
  await expect(preview(page)).toBeVisible();
}

/** Whether a box scrolls sideways: its content is wider than what it shows. */
const scrollsSideways = (box: Locator) =>
  box.evaluate((element) => element.scrollWidth > element.clientWidth);

When("I open {string} in a wide window", async ({ page, backend }, name: string) => {
  await page.setViewportSize(wideWindow);
  await openReadingFile(page, backend, name);
});

Then("the text is in a centred column of comfortable reading width", async ({ page }) => {
  const column = await preview(page).evaluate((element) => {
    const box = element.getBoundingClientRect();
    const style = getComputedStyle(element);
    const padding = parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
    const content = box.width - padding;
    const left = box.left + parseFloat(style.paddingLeft);
    const right = document.documentElement.clientWidth - (left + content);
    return { content, left, right };
  });
  expect(column.content).toBeLessThanOrEqual(readingWidth);
  // Comfortable: the column takes the whole reading width when it fits.
  expect(column.content).toBeGreaterThan(readingWidth - 1);
  expect(Math.abs(column.left - column.right)).toBeLessThanOrEqual(1);
});

Then(
  "the only controls visible are the file name, the mode toggle and the More options button",
  async ({ page }) => {
    const header = page.getByRole("banner");
    await expect(header.getByText("notes.md", { exact: true })).toBeVisible();
    await expect(moreOptionsButton(page)).toBeVisible();
    // Every visible control outside the document itself.
    const controls = await page
      .locator("button, a[href], input, select, textarea, [role='button'], [role='menuitem']")
      .evaluateAll((elements) =>
        elements
          .filter((element) => !element.closest("article"))
          .filter((element) => element.getClientRects().length > 0)
          .map((element) => element.getAttribute("aria-label") ?? element.textContent?.trim()),
      );
    expect(controls.length).toBeGreaterThan(0);
    for (const control of controls) {
      expect(headerButtons).toContain(control);
    }
    // The file actions are not on screen until the menu opens.
    await expect(page.getByRole("button", { name: "Open", exact: true })).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Recent files", exact: true })).toHaveCount(0);
  },
);

Given("{string} is open", async ({ page, backend }, name: string) => {
  await openReadingFile(page, backend, name);
});

When("I open the More options menu", async ({ page }) => {
  await showMoreOptions(page);
});

Then("it offers {string} and {string}", async ({ page }, first: string, second: string) => {
  const menu = moreOptionsMenu(page);
  await expect(menu.getByRole("menuitem", { name: first, exact: true })).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: second, exact: true })).toBeVisible();
  // The guide's keyboard: the arrows move, Escape closes and gives the focus back.
  await expect(menu.getByRole("menuitem", { name: first, exact: true })).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(menu.getByRole("menuitem", { name: second, exact: true })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await expect(moreOptionsButton(page)).toBeFocused();
});

Given(
  /^a document containing (headings|block quotes|code blocks|tables)$/,
  async ({ backend, memory }, element: string) => {
    backend.addFile(`${element}.md`, typographyFiles[element]);
    memory.set("file", `${element}.md`);
  },
);

When("I open it", async ({ page, backend, memory }) => {
  await page.setViewportSize(wideWindow);
  await page.goto("/");
  await openFile(page, backend, memory.get("file") ?? "");
  await expect(preview(page)).toBeVisible();
});

Then(
  /^(headings|block quotes|code blocks|tables) follows the MdFlip typography style$/,
  async ({ page }, element: string) => {
    const document = preview(page);
    switch (element) {
      case "headings": {
        const sizes = [
          ["h1", "32px", "700"],
          ["h2", "26px", "600"],
          ["h3", "22px", "600"],
        ];
        for (const [tag, size, weight] of sizes) {
          const heading = document.locator(tag);
          await expect(heading).toHaveCSS("font-size", size);
          await expect(heading).toHaveCSS("font-weight", weight);
          await expect(heading).toHaveCSS("border-bottom-style", "none");
          await expect(heading).toHaveCSS("border-top-style", "none");
          await expect(heading).toHaveCSS("text-decoration-line", "none");
        }
        break;
      }
      case "block quotes": {
        const quote = document.locator("blockquote");
        await expect(quote).toHaveCSS("border-left-width", "3px");
        await expect(quote).toHaveCSS("border-left-style", "solid");
        await expect(quote).toHaveCSS("border-left-color", colours.quoteBorder);
        await expect(quote).toHaveCSS("color", colours.muted);
        await expect(quote.locator("p")).toHaveCSS("color", colours.muted);
        await expect(quote).toHaveCSS("font-style", "normal");
        break;
      }
      case "code blocks": {
        const block = document.locator("pre");
        await expect(block.locator("code")).toHaveCSS(
          "font-family",
          /^"?Cascadia Mono"?,.*monospace$/,
        );
        await expect(block.locator("code")).toHaveCSS("font-size", "14px");
        await expect(block).toHaveCSS("background-color", colours.surface);
        await expect(block).toHaveCSS("border-top-left-radius", "6px");
        await expect(block).toHaveCSS("overflow-x", "auto");
        break;
      }
      case "tables": {
        const table = document.locator("table");
        await expect(table).toHaveCSS("border-collapse", "collapse");
        for (const cell of [table.locator("th").first(), table.locator("td").first()]) {
          await expect(cell).toHaveCSS("border-top-width", "1px");
          await expect(cell).toHaveCSS("border-top-style", "solid");
          await expect(cell).toHaveCSS("border-top-color", colours.border);
        }
        const header = table.locator("th").first();
        await expect(header).toHaveCSS("font-weight", "600");
        await expect(header).toHaveCSS("background-color", colours.surface);
        break;
      }
    }
  },
);

When("I narrow the window to {int} pixels", async ({ page }, width: number) => {
  await page.setViewportSize({ width, height: wideWindow.height });
});

Then("the text reflows without horizontal scrolling", async ({ page }) => {
  const document = preview(page);
  await expect(document).toBeVisible();
  expect(await scrollsSideways(page.locator("html"))).toBe(false);
  expect(await scrollsSideways(page.getByRole("main"))).toBe(false);
  expect(await scrollsSideways(document)).toBe(false);
  // The text wraps inside the window.
  const window = page.viewportSize()?.width ?? 0;
  for (const paragraph of await document.locator("p").all()) {
    const box = await paragraph.boundingBox();
    expect((box?.x ?? 0) + (box?.width ?? 0)).toBeLessThanOrEqual(window);
  }
  // Wide content scrolls inside its own box.
  expect(await scrollsSideways(document.locator("pre"))).toBe(true);
  expect(await scrollsSideways(document.locator("table"))).toBe(true);
});
