# 11. Theme choice kept in the settings file

- Status: accepted
- Date: 2026-12-22
- Decision: #90
- Story: #34

## Context

The reader can choose the Light, Dark or System theme (#34) and the choice must survive restarts. ADR 0008 keeps settings in one versioned `settings.json` and expected the theme to join it. The owner chose option A in #90, over bumping the file to version 2 (B) and keeping the choice in the webview's `localStorage` (C, a second store outside the `SettingsStore` port).

## Decision

- The domain adds `ThemeChoice` (`Light | Dark | System`, default `System`) as a `theme` field of `Settings`.
- `settings.json` gets the optional field `"theme": "light" | "dark" | "system"` and stays at `"version": 1`. A missing field or an unknown value (another string, a number, `null`) loads as `system` without losing the recent files. Every save writes the field.
- New IPC commands: `get_theme() -> "light" | "dark" | "system"` and `set_theme(choice) -> ()`, through the use cases `GetTheme` and `ChooseTheme` on the `SettingsStore` port, under the same `SettingsState` lock as the recent files, which are kept. An unknown `choice` is refused and saves nothing; it and a failed save are returned as an error sentence.
- The UI sets `data-theme="light"` or `"dark"` on the root element for an explicit choice and removes it for System, where the `prefers-color-scheme` rule of #33 applies. The choice applies at once; a failed save is logged and only costs the restart. The choice lives in the More options menu, in a "Theme" group (System, Light, Dark, the current one checked).

## Consequences

- No new dependency, Tauri capability, permission or CSP source.
- Files written before #34 load unchanged, with the System theme. Builds before #34 ignore the field (ADR 0008).
- An additive optional field does not bump `version`; a breaking change still does (ADR 0008).
- `theme.css` holds the dark values twice (under the media query unless Light is chosen, and for a chosen Dark); a `@ui` step checks that the two blocks stay identical.
- The saved choice is read after the first paint: a reader who chose the opposite of the system appearance may see the system theme for a moment at launch.
