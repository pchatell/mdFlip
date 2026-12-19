# Release checklist

The `@manual` scenarios of `features/packaging/` describe system results that no automated runner can observe. They are checked by hand on the draft GitHub Release that `release.yml` creates for a `vX.Y.Z` tag, before the release is published. Each item names its scenario tag.

Use a clean machine or virtual machine for each platform: Windows 10 or 11, and a current Ubuntu or Debian desktop.

## Install (`@ac-35.1`)

- [ ] **Windows, `.msi`**: download `MdFlip_<version>_x64_en-US.msi` from the draft release, run it and finish the installer (the installer is unsigned, so SmartScreen may warn first). Open the Start menu, find **MdFlip** with its icon, launch it: a window titled "MdFlip" opens.
- [ ] **Linux, `.deb`**: download `MdFlip_<version>_amd64.deb` and install it with `sudo apt install ./MdFlip_<version>_amd64.deb`. Open the applications menu, find **MdFlip** with its icon, launch it: a window titled "MdFlip" opens.

## Uninstall (`@ac-35.2`)

- [ ] **Windows**: in *Settings > Apps > Installed apps*, uninstall MdFlip. It no longer appears in the Start menu.
- [ ] **Linux**: run `sudo apt remove md-flip` (the Debian package name). MdFlip no longer appears in the applications menu.

## Then

- [ ] Every item above is ticked: publish the draft release. Otherwise delete the draft, open a `fix` ticket, and release a new patch version once it is merged.
