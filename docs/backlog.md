# MdFlip backlog

Overview of the backlog. Each item is a GitHub issue written with the `user-story` skill (`.claude/skills/user-story/SKILL.md`); the issue holds the full Gherkin acceptance criteria and is the source of truth. This file is the map: keep it in sync when items are added or re-prioritised.

Priority: **P0** MVP must-have · **P1** important · **P2** nice to have. Size: **S** ≤ half a day · **M** ≤ 2 days.

## GitHub organisation

- **Labels**: `type:epic`, `type:story`, `type:tech` · `epic:files`, `epic:preview`, `epic:mermaid`, `epic:editing`, `epic:theme`, `epic:packaging` · `priority:P0/P1/P2` · `size:S/M/L` · `status:ready`.
- **Milestone**: `MVP` holds every P0 item.
- **Project board**: "MdFlip" with Backlog, Ready, In progress, In review and Done columns.
- Each story is a sub-issue of its epic.

## Open and save files (`epic:files`)

Readers and writers can open Markdown files from anywhere on their system and save their work safely.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| 1.1 | Open a Markdown file from disk | reader | story | P0 | S |
| 1.2 | Save changes to a file | writer | story | P0 | S |
| 1.3 | Warn before losing unsaved changes | writer | story | P0 | S |
| 1.4 | Open a Markdown file from the system | reader | story | P1 | M |
| 1.5 | Create a new document | writer | story | P1 | S |
| 1.6 | Save a document under a new name | writer | story | P1 | S |
| 1.7 | Open a file by drag and drop | reader | story | P2 | S |
| 1.8 | Reopen a recent file | reader | story | P2 | S |
| 1.9 | Reload a file changed by another program | reader | story | P2 | M |

## Read in preview mode (`epic:preview`)

Readers see a faithful, well-rendered view of any Markdown document as soon as they open it.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| 2.1 | Render a Markdown file on open | reader | story | P0 | M |
| 2.2 | Render GitHub Flavored Markdown extensions | reader | story | P0 | S |
| 2.3 | Highlight code blocks in preview | reader | story | P1 | M |
| 2.4 | Display images with relative paths | reader | story | P1 | S |
| 2.5 | Follow links in a document | reader | story | P1 | S |
| 2.6 | Keep my reading position when switching modes | writer | story | P2 | M |

## Render Mermaid diagrams (`epic:mermaid`)

Readers see Mermaid diagrams drawn inline, and writers get clear feedback when a diagram is broken.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| 3.1 | Render Mermaid diagrams in preview | reader | story | P0 | M |
| 3.2 | Report Mermaid syntax errors | writer | story | P0 | S |
| 3.3 | Match diagrams to the light or dark theme | reader | story | P1 | S |

## Edit the source text (`epic:editing`)

Writers edit the Markdown source comfortably, with syntax highlighting for Markdown and Mermaid, and switch to preview in one click.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| 4.1 | Switch between preview and edit modes | writer | story | P0 | S |
| 4.2 | Edit text with Markdown syntax highlighting | writer | story | P0 | M |
| 4.3 | Highlight Mermaid syntax in mermaid blocks | writer | story | P1 | M |
| 4.4 | Use standard keyboard shortcuts | writer | story | P1 | S |
| 4.5 | Search and replace text | writer | story | P2 | M |

## Elegant, minimal appearance (`epic:theme`)

The app feels calm and elegant, with a minimal Typora-like reading layout in light and dark themes.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| 5.1 | Read in a clean, elegant layout | reader | story | P0 | M |
| 5.2 | Follow the system light or dark theme | reader | story | P1 | S |
| 5.3 | Choose the theme manually | reader | story | P2 | S |

## Install and distribute the app (`epic:packaging`)

Users install MdFlip on their system and open their Markdown files with it like any other document.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| 0.1 | Bootstrap the desktop app with an empty window | – | tech | P0 | S |
| 6.1 | Install MdFlip on my system | user | story | P1 | M |
| 6.2 | Associate .md files with MdFlip | user | story | P1 | S |

## Summary

- 6 epics, 29 items (1 technical task, 28 stories).
- MVP (P0): 11 items, 7 of size S and 4 of size M: 0.1, 1.1, 1.2, 1.3, 2.1, 2.2, 3.1, 3.2, 4.1, 4.2, 5.1.
- Not in the backlog: CI, commit and PR conventions, review process. Those belong to the development harness.
