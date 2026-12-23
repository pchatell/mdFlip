# Release checklist

The `@manual` scenarios of `features/packaging/` describe system results that no automated runner can observe. They are checked by hand on the draft GitHub Release that `release.yml` creates for a `vX.Y.Z` tag, before the release is published. Each item names its scenario tag.

Use a clean machine or virtual machine for each platform: Windows 10 or 11, and a current Ubuntu or Debian desktop.

## Install (`@ac-35.1`)

- [ ] **Windows, `.msi`**: download `MdFlip_<version>_x64_en-US.msi` from the draft release, run it and finish the installer (the installer is unsigned, so SmartScreen may warn first). Open the Start menu, find **MdFlip** with its icon, launch it: a window titled "MdFlip" opens.
- [ ] **Linux, `.deb`**: download `MdFlip_<version>_amd64.deb` and install it with `sudo apt install ./MdFlip_<version>_amd64.deb`. Open the applications menu, find **MdFlip** with its icon, launch it: a window titled "MdFlip" opens.

## Uninstall (`@ac-35.2`)

- [ ] **Windows**: in *Settings > Apps > Installed apps*, uninstall MdFlip. It no longer appears in the Start menu.
- [ ] **Linux**: run `sudo apt remove md-flip` (the Debian package name). MdFlip no longer appears in the applications menu.

## Open Markdown files by double-click (`@ac-36.1`)

Prepare two files, `notes.md` and `notes.markdown`, each with a `# Notes` heading.

- [ ] **Windows**: with the `.msi` installed, right-click `notes.md` and choose *Open with*: **MdFlip** is offered. Choose it (and *Always*), then double-click `notes.md`: it opens in MdFlip. Do the same with `notes.markdown`.
- [ ] **Linux**: with the `.deb` installed, right-click `notes.md` in the file manager and choose *Open With…*: **MdFlip** is offered. Set it as default, then double-click `notes.md`: it opens in MdFlip. Do the same with `notes.markdown`.

## Document icon (`@ac-36.2`)

The installers register MdFlip as a handler; the default app is the user's choice, made in the step above.

- [ ] **Windows**: in File Explorer, `notes.md` shows the MdFlip icon on a page, and its *Type* column reads "Markdown document". This item checks an assumption of ADR 0015 that no test covers: Explorer draws the program icon for a ProgId with no `DefaultIcon`. If `notes.md` shows a generic icon instead, open a follow-up ticket for a WiX fragment that writes `DefaultIcon`, and handle the release as below.
- [ ] **Linux**: in the file manager (Files on Ubuntu), `notes.md` shows the MdFlip document icon (a page with the blue MdFlip mark). If it still shows the old icon, log out and back in once, then check again.

## Then

- [ ] Every item above is ticked: publish the draft release. Otherwise delete the draft, open a `fix` ticket, and release a new patch version once it is merged.
