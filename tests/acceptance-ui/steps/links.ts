// Steps of the `preview` epic, on the UI with the backend mocked.
// - "Follow links in a document" (issue #22).
// "Then I see a message saying {string} was not found" is shared with
// "Reopen a recent file" (issue #16, steps/recent-files.ts).
import { expect } from "@playwright/test";
import type { MockFile } from "../support/mock-backend";
import { openFile } from "../support/view-header";
import { Given, Then, When } from "./fixtures";
import { preview } from "./preview";

/** The text of the link the scenarios click. */
const linkText = "the link";

/** Paragraphs that push a heading at the end of the document below the fold. */
const fillerCount = 60;

/** The `id` the real renderer gives a heading (simple words only). */
const headingId = (text: string) => `user-content-${text.toLowerCase().replace(/ /g, "-")}`;

/**
 * A document with one link to `href`, then filler, then the heading if
 * any, and the HTML the real renderer (`ComrakRenderer`) gives for it.
 */
function documentWithLink(href: string, heading: string | undefined): MockFile {
  const filler = Array.from({ length: fillerCount }, (_, n) => `Filler paragraph ${n + 1}.`);
  const content = [
    "# Links",
    `[${linkText}](${href})`,
    ...filler,
    ...(heading ? [`## ${heading}`] : []),
  ].join("\n\n");
  const html = [
    '<h1 id="user-content-links">Links</h1>',
    `<p><a href="${href}" rel="noopener noreferrer">${linkText}</a></p>`,
    ...filler.map((text) => `<p>${text}</p>`),
    ...(heading ? [`<h2 id="${headingId(heading)}">${heading}</h2>`] : []),
  ].join("\n");
  return { content: `${content}\n`, html: `${html}\n` };
}

/** The title of the document a linked file holds: its name without extension. */
const titleOf = (name: string) => name.replace(/\.(md|markdown)$/i, "");

/** A linked Markdown file and the HTML the real renderer gives for it. */
function linkedFile(name: string): MockFile {
  const title = titleOf(name);
  return {
    content: `# ${title}\n\nThe linked document.\n`,
    html: `<h1 id="${headingId(title)}">${title}</h1>\n<p>The linked document.</p>\n`,
  };
}

Given("the document has a heading {string}", ({ memory }, heading: string) => {
  memory.set("heading", heading);
});

// The document holding the link is opened first. A Markdown target whose
// name starts with "missing" is not on disk; any other one is.
When("I click a link to {string}", async ({ page, backend, memory }, href: string) => {
  const heading = memory.get("heading");
  backend.addFile("links.md", documentWithLink(href, heading));
  if (/\.(md|markdown)$/i.test(href) && !href.startsWith("missing") && !backend.hasFile(href)) {
    backend.addFile(href, linkedFile(href));
  }
  await page.goto("/");
  await openFile(page, backend, "links.md");
  const link = preview(page).getByRole("link", { name: linkText });
  await expect(link).toBeVisible();
  if (heading) {
    await expect(preview(page).getByRole("heading", { name: heading })).not.toBeInViewport();
  }
  memory.set("url", page.url());
  await link.click();
});

Then(
  "the view scrolls to the heading {string}",
  async ({ page, backend, memory }, name: string) => {
    await expect(preview(page).getByRole("heading", { name })).toBeInViewport();
    expect(page.url()).toBe(memory.get("url"));
    expect(backend.followed).toEqual([]);
  },
);

Then("{string} opens in MdFlip", async ({ page, backend, memory }, name: string) => {
  const document = preview(page);
  await expect(document.getByRole("heading", { level: 1, name: titleOf(name) })).toBeVisible();
  await expect(document.getByText("The linked document.")).toBeVisible();
  await expect(document.getByRole("link", { name: linkText })).toHaveCount(0);
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(page.url()).toBe(memory.get("url"));
  expect(backend.followed).toEqual([name]);
  expect(backend.browser).toEqual([]);
});
