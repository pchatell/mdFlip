# 8. Release pipeline and manual install checks

- Status: accepted
- Date: 2026-12-19
- Story: #35

## Context

Story #35 asks for an installer per platform, `.msi` on Windows and `.deb` on Linux, that puts MdFlip in the system menu and removes it on uninstall. The `build` CI job already builds both installers and enforces the 10 MB budget, but nothing publishes them. Installing a package and looking at the system menu cannot be observed by the acceptance runners. No `type:decision` issue was opened: the targets, the budget and the `@manual` layer are already set in `docs/architecture.md`, and nothing changes in the app's capabilities, CSP or IPC.

## Decision

- **Trigger**: `release.yml` runs on `v*` tags only (tags are pushed on `main`, ADR 0004). A first job fails when the tag differs from `v` + the workspace version, so an installer never carries another version than its release.
- **Build**: the same steps as the `build` CI job on `ubuntu-latest` and `windows-latest`, size budget included. The steps are copied rather than shared, so that this story does not change `ci.yml`.
- **Publication**: the installers go to a **draft** GitHub Release, created with the `gh` CLI and the job's `GITHUB_TOKEN` (`contents: write` on that job only). No third-party release action. A rerun replaces the assets of the existing draft.
- **Acceptance**: both scenarios are `@manual`, checked on the draft from `docs/release-checklist.md` before the owner publishes it.
- **Metadata**: a long description for the `.deb`, and the MSI upgrade code pinned to the value Tauri derives from the product name, guarded by a unit test.

## Consequences

- A release needs one manual pass per platform; publishing stays the owner's act.
- Installers are unsigned: SmartScreen warns on Windows. Signing, notarisation, auto-update and an AppImage are out of scope and would each need a `type:decision` issue.
- If the build steps of `ci.yml` change, `release.yml` must follow.
