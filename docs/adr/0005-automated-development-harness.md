# 5. Automated development harness

- Status: accepted
- Date: 2026-12-18
- Story: #39

## Context

The owner wants the backlog developed by agents and to be asked only to clarify a story, to take a sizing technical decision, or to approve a pull request whose review finds a functional or sensitive impact. The repository is private on GitHub Free: rulesets and branch protection are not enforced.

## Decision

- Agents run in GitHub Actions with `anthropics/claude-code-action@v1`, authenticated by the owner's Claude subscription token (`CLAUDE_CODE_OAUTH_TOKEN`).
- Developer: Claude Opus 5.5. Analyst and reviewer: Claude Sonnet 5.5, a different model from the developer.
- Deterministic parts are `xtask` commands with unit and acceptance tests: `next` (dispatcher), `risk` (rules in `.github/risk-rules.toml`, cannot be lowered by the reviewer), `trace` (work item in branch, commits, pull request, feature files), `docs` (generated blocks, `docs/doc-map.toml`).
- `merge-gate.yml` is the only path from an agent pull request to `develop`; it enforces the merge rules that GitHub does not enforce here.
- A pilot runs with `AGENTS_AUTOMERGE` unset: every pull request waits for the owner until the risk rules are calibrated.

## Consequences

- Agent runs use the private repository's 2,000 Actions minutes a month, with CI. The digest tracks it; making the repository public or buying minutes are the ways out.
- Changing the harness (`.github/`, `xtask/`, `CLAUDE.md`, `.claude/`) is always high risk, so the owner approves every change to the rules.
- A sizing decision blocks only its ticket: the dispatcher moves on.
