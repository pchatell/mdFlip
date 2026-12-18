# MdFlip: instructions for Claude

MdFlip is a Markdown viewer and editor: Tauri 2, Rust in clean architecture, Svelte 5 UI. Targets: Windows and Linux. Read `docs/architecture.md` before any change, and `docs/harness.md` for how agents work in this repository.

## Language

Everything in the repository is in English: code, comments, docs, issues, commits, pull requests, Gherkin.

## Roles

The harness runs agents with a role given in their prompt. Follow the skill of your role:

| Role | Skill | Writes code |
| --- | --- | --- |
| Analyst | `user-story` (readiness check) | No |
| Developer | `develop-story` | Yes |
| Reviewer | `review-pr` | No |
| Anyone facing a sizing choice | `tech-decision` | No |

## Ask the owner only at three gates

1. **Story unclear**: the analyst asks on the issue and sets `status:needs-clarification`.
2. **Sizing technical decision**: open a `type:decision` issue (skill `tech-decision`) and set `status:needs-decision` on the ticket. Sizing means: a runtime dependency or a major version, a deviation from `docs/architecture.md` or an ADR, a change of layer boundaries or architecture rules, a new or changed IPC command contract, Tauri capabilities, CSP, file system or network access, a performance budget or how it is measured, a persisted data format.
3. **High-risk pull request**: decided by `cargo xtask risk` and the reviewer, never by the developer.

Everything else is decided by the agents and explained in the pull request. Never ask the owner about a CI failure, a review finding or a merge conflict: fix it.

## Traceability

The work item number `#<n>` is everywhere:

- branch `feature/<n>-<slug>`;
- every commit titled `type(scope): #<n> description`, with the trailer `Refs: #<n>`;
- pull request titled the same way, with `Closes #<n>` in its body;
- feature file `features/<epic>/<n>-<slug>.feature`, tag `@issue-<n>`, one `@ac-<n>.<k>` tag per scenario.

Types: `feat`, `fix`, `test`, `refactor`, `perf`, `docs`, `build`, `ci`, `chore`. Scope: the epic (`files`, `preview`, `mermaid`, `editing`, `theme`, `packaging`) or `harness`. `cargo xtask trace check` enforces this in CI.

## Definition of Done

- Every scenario of the story passes in its runner (acceptance gate at 100 %).
- Unit tests cover the new domain and application code.
- `cargo fmt`, `clippy -D warnings`, `cargo xtask arch`, `pnpm lint`, dependency-cruiser pass.
- Performance budgets hold.
- Documentation updated in the same pull request (`docs/doc-map.toml`), or `Docs: unchanged, <reason>` in its body; generated blocks rebuilt with `cargo xtask docs generate`.
- An ADR in `docs/adr/` for every decision taken.

## Never

- Edit the Gherkin of a feature file by hand: the issue is the source; change the issue (analyst) and run `cargo xtask features sync <n> --force`.
- Remove, skip or weaken a test or a scenario to get green (`@skip`, `@ignore`, `@wip`, deleting assertions).
- Change `.github/`, `xtask/`, `CLAUDE.md`, `.claude/` or the quality gate configs unless the ticket is about them: they make the pull request high risk.
- Merge a pull request, approve one, push to `develop` or `main`, or rewrite published history.
- Work on an issue or pull request labelled `agent:paused`.
- Put secrets, tokens or personal data in code, logs, issues or pull requests.

## Commands

See `CONTRIBUTING.md`. Harness: `cargo xtask next | risk | trace check | trace report <n> | docs generate | docs check | digest`.
