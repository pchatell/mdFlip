// Steps of the `theme` epic, on the UI with the backend mocked.
// - "Follow the system light or dark theme" (issue #33).
// - "Choose the theme manually" (issue #34): the choice is made in the
//   More options menu, and a restart is a page reload, the mocked backend
//   keeping the settings.
// - "Match diagrams to the light or dark theme" (issue #26) uses
//   `chooseTheme` from steps/mermaid.ts.
// The system appearance is emulated with `prefers-color-scheme`, the media
// feature the webview reports. The colours asserted are the background and
// text tokens of docs/style-guide.md ("Tokens" and "Dark theme").
import { expect, type Page } from "@playwright/test";
import type { MockBackend } from "../support/mock-backend";
import { moreOptionsMenu, showMoreOptions } from "../support/view-header";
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

const opposite = (name: Appearance): Appearance => (name === "light" ? "dark" : "light");

/** The memory key of the theme chosen in the menu during the scenario. */
const CHOSEN = "chosen theme";

const themeItem = (page: Page) => moreOptionsMenu(page).getByRole("menuitem", { name: /^Theme/ });

/**
 * Chooses `label` (Light, Dark or System) in More options > Theme. The
 * backend fixture is requested by the steps, so it is installed before the
 * page loads, and it keeps the choice.
 */
export async function chooseTheme(
  page: Page,
  backend: MockBackend,
  memory: Map<string, string>,
  label: string,
) {
  if (page.url() === "about:blank") {
    await page.goto("/");
  }
  await showMoreOptions(page);
  await themeItem(page).click();
  await moreOptionsMenu(page).getByRole("menuitemradio", { name: label, exact: true }).click();
  await expect(moreOptionsMenu(page)).toHaveCount(0);
  await expect.poll(() => backend.theme).toBe(label.toLowerCase());
  memory.set(CHOSEN, label);
}

/** The menu marks `label` as the current theme, and only it. */
async function expectMarked(page: Page, label: string) {
  await showMoreOptions(page);
  await themeItem(page).click();
  const checked = moreOptionsMenu(page).locator('[role="menuitemradio"][aria-checked="true"]');
  await expect(checked).toHaveCount(1);
  await expect(checked).toHaveAccessibleName(label);
  await page.keyboard.press("Escape");
  await expect(moreOptionsMenu(page)).toHaveCount(0);
}

/**
 * The declarations of the dark tokens under the system appearance and
 * under a chosen Dark theme: theme.css keeps them in two blocks, which
 * must stay identical.
 */
async function darkTokenBlocks(page: Page): Promise<[string, string]> {
  return page.evaluate(() => {
    const rules: CSSStyleRule[] = [];
    const collect = (list: CSSRuleList) => {
      for (const rule of Array.from(list)) {
        if (rule instanceof CSSStyleRule) {
          rules.push(rule);
        } else if (rule instanceof CSSMediaRule) {
          collect(rule.cssRules);
        }
      }
    };
    for (const sheet of Array.from(document.styleSheets)) {
      collect(sheet.cssRules);
    }
    const tokens = (selector: string) =>
      rules.find(
        (rule) =>
          rule.selectorText === selector &&
          rule.style.getPropertyValue("--color-background") !== "",
      )?.style.cssText ?? "";
    return [tokens(':root:not([data-theme="light"])'), tokens(':root[data-theme="dark"]')];
  });
}

Then("MdFlip uses the {word} theme", async ({ page, memory }, name: string) => {
  const chosen = memory.get(CHOSEN);
  if (name === "system") {
    // Following the system: the theme changes with the appearance.
    for (const system of ["dark", "light"] as const) {
      await page.emulateMedia({ colorScheme: system });
      await expectTheme(page, system);
    }
    await expectMarked(page, "System");
    return;
  }
  const theme = appearance(name);
  await expectTheme(page, theme);
  if (chosen === undefined) {
    return;
  }
  // A chosen theme wins over the system appearance, whatever it is.
  await page.emulateMedia({ colorScheme: opposite(theme) });
  await expectTheme(page, theme);
  await page.emulateMedia({ colorScheme: theme });
  await expectTheme(page, theme);
  await expectMarked(page, chosen);
  if (theme === "dark") {
    const [system, explicit] = await darkTokenBlocks(page);
    expect(system).not.toBe("");
    expect(explicit).toBe(system);
  }
});

When("I choose the {string} theme", async ({ page, backend, memory }, label: string) => {
  await chooseTheme(page, backend, memory, label);
});

Given("I have chosen the {string} theme", async ({ page, backend, memory }, label: string) => {
  await chooseTheme(page, backend, memory, label);
});

When("I restart MdFlip", async ({ page }) => {
  await page.reload();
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
