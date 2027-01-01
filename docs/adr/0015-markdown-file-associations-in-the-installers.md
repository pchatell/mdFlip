# 15. Markdown file associations in the installers

- Status: accepted
- Date: 2026-12-23
- Story: #36

## Context

Story #36 asks that the system offers MdFlip for `.md` and `.markdown` files, so that a double-click opens them, and that those files show the MdFlip document icon. #12 already opens the Markdown file named on the command line, which is what a double-click delivers (ADR 0014). What is left is installer configuration. No `type:decision` issue was opened: no runtime dependency, IPC command, capability, CSP, file system access of the app or persisted format changes, and the `.deb` and `.msi` targets are those of ADR 0008.

Tauri 2's `bundle.fileAssociations` has no icon field: the `.msi` registers one ProgId per extension with an `open` verb and no `DefaultIcon`, and the `.deb` only writes `MimeType=` (with `%F` in `Exec=`) in the menu entry.

## Decision

- **Association**: one `bundle.fileAssociations` entry, extensions `md` and `markdown`, MIME type `text/markdown`, role `Viewer`, description "Markdown document" (the *Type* column of Windows Explorer). One entry rather than one per extension, so that `MimeType=` lists `text/markdown` once.
- **Icon on Windows**: no custom WiX template or fragment. A ProgId without `DefaultIcon` is drawn by Explorer with the icon of the program it opens, MdFlip's. A dedicated `.ico` would need a WiX fragment for one registry value; it can come later if the manual check shows the default is not enough.
- **Icon on Linux**: none installed. File managers take a file's icon from the MIME database, which holds one icon per type whatever the default app. A MIME package naming an MdFlip icon for `text/markdown` would change the icon of every Markdown file while MdFlip is installed, even when another app is the default. The owner ruled that the end user decides whether MdFlip handles Markdown files, and that the icon follows that choice only (review of #107). The `.deb` therefore installs no MIME package and no mimetype icon, and Markdown files keep the theme's icon.
- **Acceptance**: both scenarios are `@manual`, checked on the draft release from `docs/release-checklist.md`; `@ac-36.2` is checked on Windows only. Unit tests on `tauri.conf.json` guard the association and that the `.deb` installs no icon override.

## Consequences

- An installer registers MdFlip as a handler; the user or the OS chooses the default app. The installers do not change the default (no Windows `UserChoice`, no `mimeapps.list`): that would need a `type:decision` issue.
- On Linux, `@ac-36.2` is not met: Markdown files keep the theme's icon, even when MdFlip is the default app. Showing the MdFlip icon there would need a per-app icon that the freedesktop MIME database does not offer.
- If a later Tauri version adds an icon to file associations, the Linux icon and this ADR should be revisited.
