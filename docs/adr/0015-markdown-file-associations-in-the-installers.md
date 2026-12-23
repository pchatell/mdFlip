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
- **Icon on Linux**: file managers take a file's icon from the MIME database, not from the default app. The `.deb` installs, through `bundle.linux.deb.files`:
  - `/usr/share/mime/packages/mdflip.xml`, which only adds `<icon name="mdflip-markdown"/>` to the `text/markdown` type that shared-mime-info defines (globs `*.md`, `*.markdown`);
  - `/usr/share/icons/hicolor/scalable/mimetypes/mdflip-markdown.svg`, drawn from `app/icons/markdown-document.svg`.
  The dpkg triggers of shared-mime-info and of the hicolor icon cache rebuild both on install and remove.
- **Acceptance**: both scenarios are `@manual`, checked on the draft release from `docs/release-checklist.md`. A unit test on `tauri.conf.json` guards the association, the packaged files and the icon name.

## Consequences

- An installer registers MdFlip as a handler; the user or the OS chooses the default app. The installers do not change the default (no Windows `UserChoice`, no `mimeapps.list`): that would need a `type:decision` issue.
- On Linux, Markdown files show the MdFlip document icon as long as MdFlip is installed, whatever the default app, because the MIME database has one icon per type. Uninstalling MdFlip restores the theme's icon.
- If a later Tauri version adds an icon to file associations, the Linux files and this ADR should be revisited.
