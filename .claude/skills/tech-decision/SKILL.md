---
name: tech-decision
description: Ask the MdFlip owner for a sizing technical decision through a type:decision issue with options, costs, a recommendation and a draft ADR. Use it whenever an agent meets a choice that CLAUDE.md lists as sizing.
---

# Asking for a technical decision

A sizing decision is costly to undo or leaves the validated architecture: the list is in `CLAUDE.md`. The owner decides it; you prepare the decision so that it takes them two minutes.

## The decision issue

Create it with the `decision.yml` template, labels `type:decision` and the ticket's `epic:*`, title `Decide: <question>`:

- **Context**: the ticket `#<n>`, what it needs, and why the current architecture does not settle it. Three sentences at most.
- **Options**: two to four, each with what it changes, its cost (size, startup time, maintenance, security) and how hard it is to undo. Facts from documentation are linked.
- **Recommendation**: the option you would pick and why, in one paragraph.
- **Draft ADR**: the ADR as it would be written if the recommendation is accepted (format of `docs/adr/`).
- **How to answer**: "Comment `/decide <option>` or propose something else."

Then:

1. Comment on the ticket with a link to the decision issue, set `status:needs-decision` on it, and mention the owner.
2. Stop working on the ticket. The dispatcher moves on to the next one.

## When the owner answers

The dispatcher restarts the ticket. The developer:

1. adds the ADR, completed with the owner's choice, in the ticket's pull request, citing `Decision: #<m>` and `Story: #<n>`;
2. closes the decision issue with a link to the pull request.

## What is not sizing

Internal structure, names, private algorithms, test organisation, a dev-only tool already in the workspace: decide, and explain it in the pull request.
