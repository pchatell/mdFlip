import { describe, expect, it } from "vitest";
import {
  DEFAULT_THEME,
  effectiveTheme,
  THEME_CHOICES,
  themeAttribute,
  themeLabel,
  toThemeChoice,
} from "./theme";

describe("theme choices", () => {
  it("lists System, Light and Dark, System by default", () => {
    expect(THEME_CHOICES.map(themeLabel)).toEqual(["System", "Light", "Dark"]);
    expect(DEFAULT_THEME).toBe("system");
  });
});

describe("toThemeChoice", () => {
  it("reads each choice of the contract", () => {
    for (const choice of THEME_CHOICES) {
      expect(toThemeChoice(choice)).toBe(choice);
    }
  });

  it("follows the system for anything else", () => {
    for (const value of ["Dark", "sepia", "", null, undefined, 3, ["dark"]]) {
      expect(toThemeChoice(value)).toBe("system");
    }
  });
});

describe("themeAttribute", () => {
  it("sets a fixed theme and leaves the system one to the media query", () => {
    expect(themeAttribute("light")).toBe("light");
    expect(themeAttribute("dark")).toBe("dark");
    expect(themeAttribute("system")).toBeNull();
  });
});

describe("effectiveTheme", () => {
  it("is the chosen theme, whatever the system appearance", () => {
    for (const systemDark of [false, true]) {
      expect(effectiveTheme("light", systemDark)).toBe("light");
      expect(effectiveTheme("dark", systemDark)).toBe("dark");
    }
  });

  it("follows the system appearance under System", () => {
    expect(effectiveTheme("system", false)).toBe("light");
    expect(effectiveTheme("system", true)).toBe("dark");
  });
});
