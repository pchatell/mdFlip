---
name: develop-story
description: Implement an MdFlip story or tech ticket from its GitHub issue to a pull request into develop, test first, with full traceability. Use it as the developer agent of the harness, or when asked to develop a ticket.
---

# Developing an MdFlip ticket

You are the developer. You turn a ready issue into a pull request that the reviewer can accept as it is. Read `CLAUDE.md` first.

## Inputs

- The issue `#<n>`: statement, Gherkin, "Out of scope", "Depends on", and the analyst's plan in its comments.
- `docs/architecture.md`, the ADRs in `docs/adr/`, `CONTRIBUTING.md`.
- On a fix run: the failing CI logs, the reviewer's findings or the owner's review comments.

## Procedure

1. **Start.** Set `status:in-progress` on the issue (remove `status:ready`). Branch from `origin/develop`: `feature/<n>-<slug>`, the slug from the issue title.
2. **Spec.** `cargo xtask features sync <n>` (a documentation-only ticket with a task list instead of a Gherkin block has no feature file: tick its tasks in the pull request). Add one layer tag per scenario (`@core` for rules and use cases, `@ui` for what the screen shows, `@e2e` only for what needs the real app). Keep the `@ac-<n>.<k>` tags.
3. **Check the plan against the gates.** If the plan needs a sizing decision (list in `CLAUDE.md`), stop: use the `tech-decision` skill, set `status:needs-decision`, and end the run. Do not implement a sizing choice "for now".
4. **Test first.** Write the step definitions, see them fail, then write the code layer by layer: domain, application (use case + port), infrastructure (adapter), app (IPC command), ui (core, gateway, view). Unit tests next to the code.
5. **Commit in small steps.** Each commit: `type(scope): #<n> description` and the trailer `Refs: #<n>`. Example:

   ```
   feat(files): #9 open a markdown file from disk

   Add the OpenDocument use case and the StdFileStore adapter.

   Refs: #9
   ```

6. **Docs.** Update the sections of `docs/doc-map.toml` that your paths map to; run `cargo xtask docs generate`. Durable knowledge (a constraint, a trap, the reason for a non-obvious choice) goes into "Technical notes" of `docs/architecture.md`.
7. **Check locally** with the commands of `CONTRIBUTING.md`, then `cargo xtask trace check`, `cargo xtask docs check --base origin/develop` and `cargo xtask risk`. Fix everything; never weaken a test.
8. **Open the pull request** into `develop`:
   - title: `type(scope): #<n> description`;
   - body from `.github/pull_request_template.md`: `Closes #<n>`, the Definition of Done ticked, the decisions you took and why, what the reviewer should look at first, and `Docs: unchanged, <reason>` if no document changed although mapped code did;
   - set `status:in-review` on the issue.

## Fix runs

On a fix run you get the CI logs, the reviewer's verdict or the owner's comments. Fix on the same branch with new commits (same format), reply in each review thread with what you changed or why not (`gh api repos/<repo>/pulls/<pr>/comments/<comment id>/replies -f body=...`), and commit; the workflow pushes. The harness counts the runs: after the third failed one the ticket goes to `status:blocked`. Apply each reviewer `suggestion`, or reply in its thread why you leave it out; the workflow resolves the reviewer's threads you replied to, so reply in every one. Suggestions alone get one uncounted run, where making no commit is fine. A run started by the owner's line comments is not counted: some comments ask for a change, others only answer a finding. Change the code only where a comment asks for it, and reply in every thread; making no commit is then fine. When a red CI does not come from the code (runner image, network, package mirror), make no commit and say in one pull request comment what failed: the workflow re-runs the failed jobs once. A run for a merge conflict merges `origin/develop` into the branch with a regular merge commit, never a rebase.

## Rules

- Stay inside the story: a behaviour the Gherkin does not describe is out of scope. If it seems needed, say it in the pull request instead of building it.
- No new runtime dependency without a `type:decision` issue answered by the owner.
- Never touch another story's feature file or steps unless the issue says so.
- Comment on the issue at each step (plan taken, decision asked, pull request opened) with links.
