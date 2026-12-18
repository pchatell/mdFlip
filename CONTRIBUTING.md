# Contributing to MdFlip

See [docs/architecture.md](docs/architecture.md) for the architecture and [docs/backlog.md](docs/backlog.md) for the backlog conventions.

## Setup

- Rust: the toolchain is pinned in `rust-toolchain.toml` (rustup installs it).
- Node 22 (`.nvmrc`) and pnpm 10 (`corepack enable`), then `pnpm install`.
- GitHub CLI authenticated (`gh auth login`) for `cargo xtask features`.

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
   cargo xtask features check
   cargo xtask acceptance report                             # the 100 % gate
   ```

5. Open a pull request to `develop` titled in Conventional Commits (`feat(files): open a markdown file from disk`), with `Closes #<issue>`.

## Commands

`cargo xtask help` lists the project tooling.
