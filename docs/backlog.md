# MdFlip backlog

Overview of the backlog. Each item is a GitHub issue written with the `user-story` skill (`.claude/skills/user-story/SKILL.md`); the issue holds the full Gherkin acceptance criteria and is the source of truth. This file is the map: keep it in sync when items are added or re-prioritised.

Priority: **P0** MVP must-have · **P1** important · **P2** nice to have. Size: **S** ≤ half a day · **M** ≤ 2 days.

## GitHub organisation

- **Labels**: `type:epic`, `type:story`, `type:tech` · `epic:files`, `epic:preview`, `epic:mermaid`, `epic:editing`, `epic:theme`, `epic:packaging` · `priority:P0/P1/P2` · `size:S/M/L` · `status:ready`.
- **Milestone**: `MVP` holds every P0 item.
- **Project board**: "MdFlip" with Backlog, Ready, In progress, In review and Done columns.
- Each story is a sub-issue of its epic.

## Open and save files (`epic:files`, [#2](https://github.com/pchatell/mdFlip/issues/2))

Readers and writers can open Markdown files from anywhere on their system and save their work safely.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| [1.1](https://github.com/pchatell/mdFlip/issues/9) | Open a Markdown file from disk | reader | story | P0 | S |
| [1.2](https://github.com/pchatell/mdFlip/issues/10) | Save changes to a file | writer | story | P0 | S |
| [1.3](https://github.com/pchatell/mdFlip/issues/11) | Warn before losing unsaved changes | writer | story | P0 | S |
| [1.4](https://github.com/pchatell/mdFlip/issues/12) | Open a Markdown file from the system | reader | story | P1 | M |
| [1.5](https://github.com/pchatell/mdFlip/issues/13) | Create a new document | writer | story | P1 | S |
| [1.6](https://github.com/pchatell/mdFlip/issues/14) | Save a document under a new name | writer | story | P1 | S |
| [1.7](https://github.com/pchatell/mdFlip/issues/15) | Open a file by drag and drop | reader | story | P2 | S |
| [1.8](https://github.com/pchatell/mdFlip/issues/16) | Reopen a recent file | reader | story | P2 | S |
| [1.9](https://github.com/pchatell/mdFlip/issues/17) | Reload a file changed by another program | reader | story | P2 | M |
| [1.10](https://github.com/pchatell/mdFlip/issues/91) | Read several documents in tabs | reader | story | P0 | M |
| [1.11](https://github.com/pchatell/mdFlip/issues/92) | Close a tab | reader | story | P0 | S |

## Read in preview mode (`epic:preview`, [#3](https://github.com/pchatell/mdFlip/issues/3))

Readers see a faithful, well-rendered view of any Markdown document as soon as they open it.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| [2.1](https://github.com/pchatell/mdFlip/issues/18) | Render a Markdown file on open | reader | story | P0 | M |
| [2.2](https://github.com/pchatell/mdFlip/issues/19) | Render GitHub Flavored Markdown extensions | reader | story | P0 | S |
| [2.3](https://github.com/pchatell/mdFlip/issues/20) | Highlight code blocks in preview | reader | story | P1 | M |
| [2.4](https://github.com/pchatell/mdFlip/issues/21) | Display images with relative paths | reader | story | P1 | S |
| [2.5](https://github.com/pchatell/mdFlip/issues/22) | Follow links in a document | reader | story | P1 | S |
| [2.6](https://github.com/pchatell/mdFlip/issues/23) | Keep my reading position when switching modes | writer | story | P2 | M |

## Render Mermaid diagrams (`epic:mermaid`, [#4](https://github.com/pchatell/mdFlip/issues/4))

Readers see Mermaid diagrams drawn inline, and writers get clear feedback when a diagram is broken.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| [3.1](https://github.com/pchatell/mdFlip/issues/24) | Render Mermaid diagrams in preview | reader | story | P0 | M |
| [3.2](https://github.com/pchatell/mdFlip/issues/25) | Report Mermaid syntax errors | writer | story | P0 | S |
| [3.3](https://github.com/pchatell/mdFlip/issues/26) | Match diagrams to the light or dark theme | reader | story | P1 | S |

## Edit the source text (`epic:editing`, [#5](https://github.com/pchatell/mdFlip/issues/5))

Writers edit the Markdown source comfortably, with syntax highlighting for Markdown and Mermaid, and switch to preview in one click.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| [4.1](https://github.com/pchatell/mdFlip/issues/27) | Switch between preview and edit modes | writer | story | P0 | S |
| [4.2](https://github.com/pchatell/mdFlip/issues/28) | Edit text with Markdown syntax highlighting | writer | story | P0 | M |
| [4.3](https://github.com/pchatell/mdFlip/issues/29) | Highlight Mermaid syntax in mermaid blocks | writer | story | P1 | M |
| [4.4](https://github.com/pchatell/mdFlip/issues/30) | Use standard keyboard shortcuts | writer | story | P1 | S |
| [4.5](https://github.com/pchatell/mdFlip/issues/31) | Search and replace text | writer | story | P2 | M |

## Elegant, minimal appearance (`epic:theme`, [#6](https://github.com/pchatell/mdFlip/issues/6))

The app feels calm and elegant, with a minimal Typora-like reading layout in light and dark themes.

The look is specified in [`docs/style-guide.md`](style-guide.md) and shown in the clickable mockup [`docs/mockup/index.html`](mockup/index.html), which stories of every epic can point to.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| [5.1](https://github.com/pchatell/mdFlip/issues/32) | Read in a clean, elegant layout | reader | story | P0 | M |
| [5.2](https://github.com/pchatell/mdFlip/issues/33) | Follow the system light or dark theme | reader | story | P1 | S |
| [5.3](https://github.com/pchatell/mdFlip/issues/34) | Choose the theme manually | reader | story | P2 | S |

## Install and distribute the app (`epic:packaging`, [#7](https://github.com/pchatell/mdFlip/issues/7))

Users install MdFlip on their system and open their Markdown files with it like any other document.

| Ref | Item | Persona | Type | Priority | Size |
|---|---|---|---|---|---|
| [0.1](https://github.com/pchatell/mdFlip/issues/8) | Bootstrap the desktop app with an empty window | – | tech | P0 | S |
| [6.1](https://github.com/pchatell/mdFlip/issues/35) | Install MdFlip on my system | user | story | P1 | M |
| [6.2](https://github.com/pchatell/mdFlip/issues/36) | Associate .md files with MdFlip | user | story | P1 | S |

## Summary

- 6 epics, 31 items (1 technical task, 30 stories).
- MVP (P0): 13 items, 8 of size S and 5 of size M: 0.1, 1.1, 1.2, 1.3, 1.10, 1.11, 2.1, 2.2, 3.1, 3.2, 4.1, 4.2, 5.1.
- Not in the backlog: CI, commit and PR conventions, review process. Those belong to the development harness.
