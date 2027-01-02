import type { Page } from "@playwright/test";

/** The editable source text of the editor in edit mode (#28). */
export const source = (page: Page) =>
  page.getByRole("textbox", { name: "Markdown source", exact: true });
