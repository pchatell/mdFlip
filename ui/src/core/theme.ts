/**
 * The theme the reader chooses (#34): the choices the More options menu
 * lists, and how a choice reaches the page. Values follow the `get_theme`
 * and `set_theme` IPC contract (ADR 0011).
 */

/** A fixed theme, or whatever the system appearance is (#33). */
export type ThemeChoice = "light" | "dark" | "system";

/** The default, kept until the reader chooses: follow the system. */
export const DEFAULT_THEME: ThemeChoice = "system";

/** Every choice, in the order the menu lists them. */
export const THEME_CHOICES: readonly ThemeChoice[] = ["system", "light", "dark"];

const labels: Record<ThemeChoice, string> = { system: "System", light: "Light", dark: "Dark" };

/** The name the menu shows for a choice. */
export function themeLabel(choice: ThemeChoice): string {
  return labels[choice];
}

/** Reads the value sent by `get_theme`: anything else follows the system. */
export function toThemeChoice(value: unknown): ThemeChoice {
  return THEME_CHOICES.find((choice) => choice === value) ?? DEFAULT_THEME;
}

/**
 * The `data-theme` attribute of the root element for a choice. A fixed
 * theme sets it; System removes it, so the `prefers-color-scheme` rule of
 * theme.css applies.
 */
export function themeAttribute(choice: ThemeChoice): "light" | "dark" | null {
  return choice === "system" ? null : choice;
}

/** The theme the window shows: light or dark. */
export type EffectiveTheme = "light" | "dark";

/**
 * The theme the window shows for a choice: a fixed theme, or under System
 * the system appearance (`systemDark`, from `prefers-color-scheme`).
 */
export function effectiveTheme(choice: ThemeChoice, systemDark: boolean): EffectiveTheme {
  if (choice === "system") {
    return systemDark ? "dark" : "light";
  }
  return choice;
}
