# Contributing to MdFlip

See [docs/architecture.md](docs/architecture.md) for the architecture and [docs/backlog.md](docs/backlog.md) for the backlog conventions.

## Setup

- Rust: the toolchain is pinned in `rust-toolchain.toml` (rustup installs it).
- Node 22 (`.nvmrc`) and pnpm 10 (`corepack enable`), then `pnpm install`.
- GitHub CLI authenticated (`gh auth login`) for `cargo xtask features`.
- Linux: the WebKitGTK development files (`libwebkit2gtk-4.1-dev` on Debian and Ubuntu). Windows: WebView2 (preinstalled on Windows 10 and 11) and the MSVC build tools.
- For the `@e2e` scenarios (Linux): `xvfb`, the WebKitGTK WebDriver (`webkitgtk-webdriver`, or `webkit2gtk-driver` up to Ubuntu 24.04) and `cargo install tauri-driver --version 2.2.0 --locked` (the version pinned in CI).

## Run and build the app

```sh
pnpm tauri dev                # app on the Vite dev server, hot reload
pnpm tauri build --no-bundle  # release binary target/release/mdflip, UI embedded
pnpm tauri build              # installers in target/release/bundle (.deb on Linux, .msi on Windows)
```

## Delivering a story

1. Branch from `develop`: `feature/<issue>-<slug>`.
2. `cargo xtask features sync <issue>`, then tag each scenario `@core`, `@ui`, `@e2e` (or `@manual`, packaging only).
3. Write the steps, then the code, test first.
4. Check locally:

   ```sh
   cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings
   cargo xtask arch
   cargo nextest run --workspace --exclude acceptance-core   # or cargo test
   cargo test -p acceptance-core --test acceptance           # @core scenarios
   pnpm lint && pnpm test:unit && pnpm test:acceptance-ui    # UI
   pnpm tauri build --no-bundle && xvfb-run -a dbus-run-session -- pnpm test:e2e   # @e2e scenarios
   cargo xtask features check
   cargo xtask acceptance report                             # the 100 % gate
   ```

5. Commit with the work item first in the title and a trailer: `feat(files): #9 open a markdown file from disk`, then `Refs: #9` in the body.
6. Run `cargo xtask trace check` and `cargo xtask docs check --base origin/develop`; update the documents that `docs/doc-map.toml` maps to your paths, or justify with `Docs: unchanged, <reason>` in the pull request.
7. Open a pull request to `develop` with the same title format and `Closes #<issue>` in its body.

Agents follow the same steps through the harness: see [docs/harness.md](docs/harness.md) and [CLAUDE.md](CLAUDE.md).

## Commands

`cargo xtask help` lists the project tooling.
