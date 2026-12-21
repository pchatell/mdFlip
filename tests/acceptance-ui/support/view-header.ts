import { expect, type Page } from "@playwright/test";
import type { MockBackend } from "./mock-backend";

/**
 * The view header of the window (docs/style-guide.md, "Interface"): the
 * file name and the More options button, whose menu holds "Open…" and
 * "Recent files". Every step that opens a file goes through it.
 */
export const moreOptionsButton = (page: Page) =>
  page.getByRole("banner").getByRole("button", { name: "More options", exact: true });

export const moreOptionsMenu = (page: Page) =>
  page.getByRole("menu", { name: "More options", exact: true });

export const recentFilesItem = (page: Page) =>
  moreOptionsMenu(page).getByRole("menuitem", { name: "Recent files", exact: true });

export const recentFilesList = (page: Page) =>
  moreOptionsMenu(page).getByRole("group", { name: "Recent files", exact: true });

/** Opens the More options menu, unless it is already open. */
export async function showMoreOptions(page: Page): Promise<void> {
  const button = moreOptionsButton(page);
  if ((await button.getAttribute("aria-expanded")) !== "true") {
    await button.click();
  }
  await expect(moreOptionsMenu(page)).toBeVisible();
}

/** Picks `name` in the open dialog, reached through More options > Open…. */
export async function openFile(page: Page, backend: MockBackend, name: string): Promise<void> {
  backend.choose(name);
  await showMoreOptions(page);
  await moreOptionsMenu(page).getByRole("menuitem", { name: "Open…", exact: true }).click();
  await expect(moreOptionsMenu(page)).toHaveCount(0);
}

/** Shows the recent files in the More options menu, freshly read from the backend. */
export async function showRecentFiles(page: Page): Promise<void> {
  await showMoreOptions(page);
  const item = recentFilesItem(page);
  if ((await item.getAttribute("aria-expanded")) === "true") {
    await item.click();
  }
  await item.click();
  await expect(item).toHaveAttribute("aria-expanded", "true");
}
