# 18. Diagrams follow the effective app theme, drawn with Mermaid's base theme and the tokens

- Status: accepted
- Date: 2027-01-01
- Story: #26
- Amends: ADR 0016 (Mermaid theme)

## Context

Story #26 has Mermaid diagrams follow the light or dark theme, including when the theme changes while a document is open. ADR 0016 drew every diagram with Mermaid's `default` theme, once. The app theme is the reader's fixed choice (#34), or the system appearance when the choice is System (#33). `docs/style-guide.md` ("Mermaid diagrams") asks for Mermaid's `base` theme coloured with the design tokens once this story lands; the analyst's plan suggested Mermaid's built-in `default` and `dark` themes instead. Mermaid 12's `base` theme also outlines shapes with a gradient and adds a light grey drop shadow by default.

## Decision

- The diagram theme is the effective theme (`effectiveTheme(choice, systemDark)` in `ui/src/core/theme.ts`): the fixed choice, or `prefers-color-scheme` under System, listened to while the window is open.
- Mermaid runs with `theme: 'base'` and `themeVariables` read from the page's computed tokens when the theme changes: `fontFamily` from `--font-text`, `primaryColor` from `--color-surface`, `primaryBorderColor` from `--color-border`, `lineColor` from `--color-muted`, `primaryTextColor` from `--color-text`, `darkMode` in the dark theme, `useGradient: false` and `dropShadow: 'none'`. This follows the style guide rather than the built-in `dark` theme, so diagrams share the palette of the rest of the window. `startOnLoad: false` and `securityLevel: 'strict'` stay.
- Each block remembers its source (a `WeakMap` in the view) and the theme it is drawn in (`data-drawn="light|dark"`). One drawer request brings every block of the preview to the latest theme asked for: it draws the blocks still showing their source and redraws from source those drawn in another theme, one render at a time. Blocks are collected when the request's turn comes, and each render uses the latest theme, so a theme change during a drawing loses no block.
- Mermaid is initialized again only when the theme changes; a theme change on a document without diagrams does not load Mermaid.

## Consequences

- A theme change redraws every diagram of the displayed document (a new SVG id each time); the other tabs are drawn again from their source when shown, as before.
- The colours Mermaid derives from the tokens (edge label background, secondary and tertiary colours of other diagram types) are Mermaid's, not the guide's; a later story may pin more `themeVariables`.
- No IPC, capability, CSP or dependency change; the entry chunk is unchanged in size class (the new code is a few hundred bytes).
- ADR 0016 remains for everything else (loading, CSP, sanitizing).
