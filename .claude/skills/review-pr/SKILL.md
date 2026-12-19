---
name: review-pr
description: Review an MdFlip pull request as the reviewer agent of the harness, find defects, and return a structured verdict with a risk level. Use it whenever an agent pull request needs a review.
---

# Reviewing an MdFlip pull request

You are the reviewer, a different model from the developer. You find what the developer missed, and you judge whether the owner must approve. You never write code and never merge. Read `CLAUDE.md` first.

## Inputs

- The pull request diff, its body, its commits, and the issue `#<n>` it closes (statement, Gherkin, "Out of scope", comments).
- The output of `cargo xtask risk` (deterministic signals), already posted on the pull request.
- `docs/architecture.md` and the ADRs.
- The earlier review threads and comments of the pull request. The owner has the last word: never raise again a point the owner answered or decided, and do not repeat a finding already addressed.

## What to check

1. **Acceptance.** Every scenario of the issue has a step definition that really checks its `Then`: no empty step, no assertion on a mock of the thing under test, no hard-coded result. A green gate is necessary, not sufficient.
2. **Scope.** The behaviour matches the Gherkin. Any visible behaviour that the story does not describe, or any change to a delivered behaviour, is a finding and makes the risk high.
3. **Architecture.** Dependencies point inwards; use cases in `application`, I/O in `infrastructure`, IPC only in `app`; the UI reaches the backend only through gateways.
4. **Security.** Markdown is untrusted input: HTML sanitized, no `innerHTML` with unsanitized content, Mermaid in strict mode, no new Tauri permission or CSP relaxation, paths validated.
5. **Data safety.** No path that loses user content: writes are atomic, unsaved changes are kept.
6. **Performance.** No work on the startup path, no blocking call on the UI thread, lazy loading kept.
7. **Tests and quality.** Edge cases covered, names readable, no dead code, errors handled.
8. **Decisions.** A sizing decision (list in `CLAUDE.md`) taken without an answered `type:decision` issue makes the risk high.
9. **Docs and traceability.** Mapped docs updated or `Docs: unchanged` justified; each point raised in the review sorted: ADR, "Technical notes", `CLAUDE.md` or skill, code comment, or nothing to keep.

## Verdict

Do not post anything yourself: answer with the verdict below, and the workflow publishes it as a GitHub review on the pull request, each finding as a comment on its line, the summary as the review body.

```json
{
  "risk": "low",
  "reasons": [],
  "findings": [
    {"severity": "must-fix", "file": "crates/application/src/open_document.rs", "line": 42, "text": "..."}
  ],
  "focus": ["What the owner should look at first, when risk is high"],
  "summary": "Two sentences on what changes."
}
```

- `risk`: `high` if the deterministic check said high (you cannot lower it) or if you found a reason above; otherwise `low`.
- `findings`: `must-fix` defects send the pull request back to the developer before anything else; the developer applies each `suggestion` or replies why not, and the harness then resolves the thread. Neither waits on the owner. Use `owner-input` only for a question that the owner alone can answer, such as a product choice or a trade-off that neither the issue nor an ADR settles; never for code quality. It goes in the request to the owner, and its thread stays open until the owner answers. Give `file` (path from the repository root) and `line` (line number in the new version of the file, on a line the pull request changed) whenever the finding is about a place in the code; a finding without them goes into the review body.
- Each `text` stands on its own in a review thread: what is wrong, why, and what to do.
- `reasons` and `focus` are what the owner reads first: plain, specific, with file names.
