# 3. Every Gherkin scenario is an automated test, enforced by a gate

- Status: accepted
- Date: 2026-12-18

## Context

The owner requires 100 % of the stories' acceptance criteria to be covered. The Gherkin lives in GitHub issues.

## Decision

- Issues stay the source of truth. `cargo xtask features sync` copies their Gherkin to `features/`; `cargo xtask features check` fails CI when the two differ (tags and comments ignored).
- Each scenario carries a layer tag: `@core` (cucumber-rs), `@ui` (playwright-bdd, mocked backend), `@e2e` (tauri-driver) or `@manual` (packaging only, checked at release).
- Runners fail on undefined steps and write Cucumber JSON reports. `cargo xtask acceptance report` fails unless every scenario passed in its runner. The `acceptance-gate` job is required to merge.

## Consequences

- A story cannot be merged with an untested criterion.
- Changing a criterion means changing the issue and the feature file in the same pull request.
- `@manual` is limited to `features/packaging/`.
