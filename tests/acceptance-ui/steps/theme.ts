// Steps of the `theme` epic, on the UI with the backend mocked.
// - "Follow the system light or dark theme" (issue #33).
// The system appearance is emulated with `prefers-color-scheme`, the media
// feature the webview reports. The colours asserted are the background and
// text tokens of docs/style-guide.md ("Tokens" and "Dark theme").
import { expect, type Page } from "@playwright/test";
import { Given, Then, When } from "./fixtures";

type Appearance = "light" | "dark";

/** Background and text colours of each theme, as browsers compute them. */
const themes: Record<Appearance, { background: string; text: string }> = {
  light: { background: "rgb(255, 255, 255)", text: "rgb(31, 35, 40)" },
  dark: { background: "rgb(28, 29, 33)", text: "rgb(227, 228, 232)" },
};

function appearance(name: string): Appearance {
  if (name !== "light" && name !== "dark") {
    throw new Error(`Unknown appearance "${name}"`);
  }
  return name;
}

async function expectTheme(page: Page, name: Appearance) {
  const body = page.locator("body");
  await expect(body).toHaveCSS("background-color", themes[name].background);
  await expect(body).toHaveCSS("color", themes[name].text);
}

Given("my system uses the {word} appearance", async ({ page }, name: string) => {
  await page.emulateMedia({ colorScheme: appearance(name) });
});

When("I launch MdFlip", async ({ page }) => {
  await page.goto("/");
});

Then("MdFlip uses the {word} theme", async ({ page }, name: string) => {
  await expectTheme(page, appearance(name));
});

Given("MdFlip is open in the light theme", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/");
  await expectTheme(page, "light");
});

// No reload: the window must follow the change while it is open.
When("my system switches to the dark appearance", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "dark" });
});

Then("MdFlip switches to the dark theme", async ({ page }) => {
  await expectTheme(page, "dark");
});
