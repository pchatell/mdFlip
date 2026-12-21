# Automated development harness

Claude agents take a `status:ready` ticket from analysis to a merge into `develop`. The owner is asked at three gates only: an unclear story, a sizing technical decision, a high-risk pull request. Developer and reviewer are two different models. Decided with the owner on 2026-12-18 (#39, [ADR 0005](adr/0005-automated-development-harness.md)).

## Life of a ticket

```mermaid
flowchart LR
    ready[status:ready] --> next[xtask next]
    next --> analyst[Analyst<br/>Sonnet 5.5]
    analyst -- unclear --> clarify{{Owner clarifies<br/>status:needs-clarification}}
    clarify --> ready
    analyst --> dev[Developer<br/>Opus 5.5]
    dev -- sizing choice --> decide{{Owner decides<br/>status:needs-decision}}
    decide --> ready
    dev --> ci[CI]
    ci -- red --> fix[Fix run<br/>max 3]
    fix --> ci
    ci -- green --> review[xtask risk + Reviewer<br/>Sonnet 5.5]
    review -- must-fix, suggestions --> fix
    review -- high --> approve{{Owner approves<br/>status:needs-approval}}
    approve -- changes requested --> fix
    approve --> merge[merge-gate<br/>squash into develop]
    review -- low --> merge
    merge --> next
```

While a ticket waits for the owner, the dispatcher starts the next one. `xtask next` keeps at most `AGENTS_WIP` (default 1) tickets in progress or in review.

## Roles

| Role | Does | Engine | Instructions |
| --- | --- | --- | --- |
| Dispatcher | Picks the highest priority ready ticket whose dependencies are closed | `cargo xtask next`, `harness.yml` | — |
| Analyst | Readiness check, implementation plan, or a question to the owner | Claude Sonnet 5.5, `agent-develop.yml` | `user-story` skill |
| Developer | Branch, feature file, tests first, code, docs, pull request; fix runs | Claude Opus 5.5, `agent-develop.yml`, `agent-fix.yml` | `develop-story` skill |
| Reviewer | Review and structured verdict with a risk level, published as a GitHub review with one comment per finding on its line | Claude Sonnet 5.5, `agent-review.yml` | `review-pr` skill |
| Merge gate | Required checks, risk or approval, squash merge, traceability matrix | `merge-gate.yml` | — |

All agents read [CLAUDE.md](../CLAUDE.md). Models are set in `claude_args` of each workflow.

## The three gates

| Gate | Trigger | The owner gets | The owner answers |
| --- | --- | --- | --- |
| Clarification | A scenario that cannot be tested as written, a missing or contradicting rule | A comment on the issue with the readings and a recommendation, `status:needs-clarification` | Edits the issue or comments; the ticket goes back to `status:ready` |
| Decision | A sizing choice, as listed in `CLAUDE.md` | A `type:decision` issue with options, recommendation and draft ADR, `status:needs-decision` on the ticket | Comments `/decide <option>` |
| Approval | `risk:high` from `xtask risk` or the reviewer | A review request with the summary, the reasons and where to look | Approves (an approving review, or a `/approve` comment on the pull request), requests changes, or comments on lines; changes and comments go to the developer, who answers in each thread |

Everything that waits on the owner is assigned to them, with one mention that says what to answer: [github.com/issues/assigned](https://github.com/issues/assigned) is the owner's inbox. The hourly router run assigns clarification tickets and decision issues and unassigns them once answered; `/decide` closes the decision issue; the reviewer assigns the pull requests it asks the owner to approve. The daily digest mentions the owner only when something waits.

CI failures, review findings and merge conflicts never reach the owner: the developer fixes them, at most 3 runs, then the ticket goes to `status:blocked` and shows in the digest. A CI failure that does not come from the code (runner image, network, package mirror) gets no commit: the failed jobs run again once, and that fix run is not counted. The developer's comment is the only signal that the failure is not in the code, so a real failure the developer missed costs one more CI cycle before the next, counted fix run. The developer also applies each reviewer suggestion or replies why not, and the harness resolves every reviewer thread the developer answered; the merge gate resolves the rest before merging, since GitHub requires resolved conversations. Only an `owner-input` finding, a question the owner alone can answer, waits on the owner: it is listed in the request for approval, and its thread stays open until the owner replies in it. The reviewer reads the earlier threads first and does not raise again a point the owner answered. Approve the pull request rather than merging it by hand (GitHub refuses an approving review on a pull request opened under your own name, so comment `/approve` there): the merge gate squashes it, posts the traceability matrix and starts the next ticket. `develop` requires a branch up to date before a merge: when an approved, green pull request is behind, the merge gate merges `develop` into its branch, and merges once CI is green again. The owner's approval and the reviewer's verdict carry over only when every commit since is a merge of `develop` that git made on its own (its tree is git's automatic merge of its parents); a conflict goes to a fix run.

## Risk

`cargo xtask risk` applies `.github/risk-rules.toml` to the diff against `develop`; one signal makes the pull request high risk:

- a sensitive path (Tauri permissions, sanitizing and rendering, CSP, user files, harness and CI, quality gates, release, ADRs and manifests);
- another story's feature file changed;
- a scenario removed, or tagged `@skip`, `@ignore`, `@wip` or `@manual`; a test file deleted;
- a new package in `Cargo.lock` or `pnpm-lock.yaml`;
- a measured timing more than 10 % slower than on `develop`;
- more than 800 lines changed outside tests, lockfiles and docs.

The reviewer may raise a low risk to high (behaviour outside the story, security, a sizing decision taken alone, a test that does not check its scenario), never lower it. A story delivered exactly as specified is low risk: its behaviour was approved with the story.

## Traceability

The work item `#<n>` appears in the branch (`feature/<n>-<slug>`), every commit title (`type(scope): #<n> description`) and its `Refs: #<n>` trailer, the pull request title and its `Closes #<n>`, the squash commit (`... (#<pr>)`), the feature file (`@issue-<n>`) and each scenario (`@ac-<n>.<k>`). The `traceability` CI job enforces it. At merge, the gate comments on the issue the matrix of `cargo xtask trace report <n>`: criteria, scenarios, results, commits.

## Documentation

- Generated blocks of `docs/*.md` are rebuilt by `cargo xtask docs generate`; the `docs` CI job fails when they are stale.
- `docs/doc-map.toml` maps code paths to documents. A pull request that changes mapped code changes the document too, or says `Docs: unchanged, <reason>`.
- Points raised in development or review are sorted: decision → `type:decision` issue and ADR; durable knowledge → "Technical notes" of `architecture.md`; agent convention → `CLAUDE.md` or a skill (high risk); local detail → code comment.
- Every Monday, `docs-audit.yml` compares the documents with the code and opens a ticket for the gaps.

## Workflows

| Workflow | Triggered by | Does |
| --- | --- | --- |
| `harness.yml` | Hourly, `status:ready` label, owner comments and reviews, end of CI, push to `develop` | Routes events to the agent workflows, and sends agent pull requests that conflict with `develop` to a fix run; no LLM |
| `agent-develop.yml` | `harness.yml` | Analyst, then developer; pushes the branch with `AGENTS_PUSH_TOKEN` |
| `agent-open-pr.yml` | `agent-develop.yml` | Opens the pull request with a fresh Claude app token, since claude-code-action revokes its own when it ends |
| `agent-review.yml` | Green CI | `xtask risk`, reviewer, labels `risk:*`, asks the owner or sends to the merge gate; skips the reviewer for a change it already cleared |
| `agent-fix.yml` | Red CI, review findings, merge conflict, owner's changes request or line comments | Developer fix run, counted except on the owner's line comments and the suggestions-only run; resolves the reviewer threads the developer answered; re-runs the failed CI jobs once, uncounted, when the code needs no fix |
| `merge-gate.yml` | Low risk, owner's approval | Checks, brings the branch up to date with `develop`, resolves the reviewer's threads, squash merge, traceability matrix, next ticket; says why in a comment when it does not merge |
| `digest.yml` | Daily | Updates the "Harness digest" issue |
| `docs-audit.yml` | Weekly | Documentation audit |

Workflows chain through `repository_dispatch` because events made with `GITHUB_TOKEN` start no workflow.

## Setup and switches

The owner sets, in the repository settings:

| Name | Kind | Value |
| --- | --- | --- |
| `CLAUDE_CODE_OAUTH_TOKEN` | Secret | Output of `claude setup-token` |
| `AGENTS_PUSH_TOKEN` | Secret | Fine-grained personal access token on this repository only, with *Contents* and *Workflows* read and write. Required. It pushes the agents' branches, because the Claude GitHub App may not change files under `.github/workflows/`. Pull requests are still opened by the Claude app, so the owner can approve them. The push resets the `extraheader` that `actions/checkout` keeps, otherwise git sends the `GITHUB_TOKEN` instead. |
| `AGENTS_ENABLED` | Variable | `true` to run the harness, anything else stops it |
| `AGENTS_AUTOMERGE` | Variable | `true` to merge low-risk pull requests alone; otherwise every pull request waits for the owner (pilot) |
| `AGENTS_WIP` | Variable | Tickets in progress at once, default `1` |

The label `agent:paused` keeps the agents away from one issue or pull request. The Claude GitHub App must be installed on the repository.

## Labels

- Status: `status:ready`, `status:in-progress`, `status:needs-clarification`, `status:needs-decision`, `status:in-review`, `status:needs-approval`, `status:blocked`.
- Risk: `risk:low`, `risk:high`.
- Type: `type:decision`; switch: `agent:paused`.
