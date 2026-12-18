---
name: user-story
description: Write, review or split an MdFlip user story (US) or epic in Gherkin format, ready to become a GitHub issue. Use it whenever a backlog item is created or changed.
---

# Writing MdFlip user stories

This skill defines how user stories and epics are written for the MdFlip backlog (a Markdown viewer and editor built with Rust and a webview). Each user story becomes a GitHub issue that follows the `.github/ISSUE_TEMPLATE/user-story.yml` template. Its Gherkin scenarios are the basis for the acceptance tests, so write them to be testable as they are.

## Language

- Everything is written in English, including Gherkin keywords.
- Keywords: `Feature`, `Background`, `Scenario`, `Scenario Outline`, `Examples`, `Given`, `When`, `Then`, `And`, `But`.

## Story structure

~~~markdown
## Story
**As a** <persona>
**I want** <capability>
**So that** <benefit>

## Acceptance criteria
```gherkin
Feature: <story title>

  Background:
    Given <state shared by every scenario>

  Scenario: <happy path>
    Given <initial state>
    When <a single user action>
    Then <observable outcome>
```

## Out of scope
- <what the story does not cover, and the story that covers it if any>

## Notes
<technical constraints, dependencies, mockups, links>
~~~

### Title

- Imperative verb + object, from the user's point of view. Example: "Open a Markdown file from disk".
- No technical prefix and no number: the parent epic is carried by the sub-issue link and the label.

### Personas

Use only these personas, to keep the backlog consistent:

- **reader**: opens Markdown files to read them.
- **writer**: writes and edits Markdown files.
- **user**: anyone using the app, when the distinction adds nothing.

### Story statement

- "So that" states real user value, never a rephrasing of "I want".
- One capability per story. An "and" in "I want" usually means two stories.

## Gherkin rules

1. **One behaviour per scenario.** A single `When` per scenario (`And` steps after `When` are fine only if they describe the same action).
2. **Declarative, not imperative.** Describe intent, not clicks: "When I switch to edit mode", not "When I click the button 20 px from the top right".
3. **Observable outcome.** `Then` describes what the user sees or gets, never internal state ("the Rust state is…").
4. **Concrete data.** Use real examples (file names, Markdown content) rather than vague values. Use a `Scenario Outline` with `Examples` when only one parameter varies.
5. **Cover the happy path, edge cases and errors.** At least one happy-path scenario, and one error or edge-case scenario when one exists (missing file, invalid syntax, empty file…).
6. **3 to 7 scenarios per story.** Beyond that, split the story.
7. **`Background`** only for `Given` steps shared by every scenario.
8. **No implementation details** (crate, component or Tauri API names) in scenarios. They go in "Notes".

## INVEST checklist

Before proposing a story, check that it is:

- **Independent**: deliverable without waiting for another story, or the dependency is stated in "Notes".
- **Negotiable**: describes the need, not the solution.
- **Valuable**: a user sees a difference once it ships.
- **Estimable** and **Small**: size S or M. A size L story must be split.
- **Testable**: each scenario can become an automated test or a clear manual check.

## Definition of Ready

A story gets the `status:ready` label only when:

- the statement is complete (persona, capability, benefit);
- the scenarios follow the Gherkin rules above;
- "Out of scope" is filled in;
- it has a parent epic, a priority and a size;
- its dependencies are delivered or listed.

## Readiness check (analyst agent)

Before development starts, the analyst agent of the harness (`docs/harness.md`) checks the story against the Definition of Ready and this skill, then reads it as the developer will:

- Can each scenario be automated as written, with an observable `Then`?
- Is any business rule missing, ambiguous or contradicted by another story or a delivered feature?
- Are the "Depends on" issues closed?

If the story can be read two ways, the analyst does not guess. It comments on the issue with the question, the two or three possible readings and the one it recommends, mentions the owner, and swaps `status:ready` for `status:needs-clarification`. Otherwise it posts the implementation plan as a comment and hands over to the developer.

A wording fix that does not change the behaviour (typo, a step reworded to be testable with the same meaning) is not a question: the analyst edits the issue and says so in its comment.

## Epics

An epic groups stories around one user goal. It uses the `epic.yml` template:

- **Goal**: one sentence on the value for the user.
- **Scope**: the stories, linked as GitHub sub-issues.
- **Out of scope**.
- No Gherkin scenarios at epic level.

Each story is a sub-issue of its epic and carries the matching `epic:<name>` label.

## Labels

| Family | Values | Rule |
|---|---|---|
| Type | `type:epic`, `type:story`, `type:tech` | Exactly one. `type:tech` is for work with no direct user value (tooling, setup): statement optional, scenarios recommended. |
| Epic | `epic:files`, `epic:preview`, `epic:mermaid`, `epic:editing`, `epic:theme`, `epic:packaging` | Exactly one on a story. |
| Priority | `priority:P0` (MVP must-have), `priority:P1` (important), `priority:P2` (nice to have) | Exactly one. |
| Size | `size:S` (≤ half a day), `size:M` (≤ 2 days), `size:L` (must be split) | Exactly one on a story. |
| Status | `status:ready`, then the harness states `status:in-progress`, `status:needs-clarification`, `status:needs-decision`, `status:in-review`, `status:needs-approval`, `status:blocked` | `status:ready` is added once the Definition of Ready is met; the agents manage the others (`docs/harness.md`). |

The `MVP` milestone holds every `priority:P0` story.

## Procedure

1. Find the epic and check the backlog for an existing story that already covers the need.
2. Write the statement, then the scenarios, starting with the happy path.
3. Review with the checklist below.
4. Create the issue with the `user-story.yml` template, labels and milestone, and add it as a sub-issue of its epic.

## Review checklist

- [ ] Imperative title, understandable on its own.
- [ ] Persona from the list, "So that" carries value.
- [ ] A single `When` per scenario, observable `Then`.
- [ ] At least one error or edge case when relevant.
- [ ] 3 to 7 scenarios, size S or M.
- [ ] No implementation details in scenarios.
- [ ] Out of scope filled in, labels and epic set.
- [ ] Each scenario of the feature file carries its `@ac-<issue>.<n>` tag (added by `cargo xtask features sync`).

## Full example

**Title**: Switch between preview and edit modes

~~~markdown
## Story
**As a** writer
**I want** to switch between the rendered view and the source text in one click
**So that** I can fix a document as soon as I spot a mistake while reading

## Acceptance criteria
```gherkin
Feature: Switch between preview and edit modes

  Background:
    Given a file "notes.md" containing "# Title"

  Scenario: The file opens in preview mode
    When I open "notes.md"
    Then I see "Title" rendered as a level 1 heading
    And the mode toggle reads "Edit"

  Scenario: Switch to edit mode
    Given "notes.md" is open in preview mode
    When I switch to edit mode
    Then I see the source text "# Title"
    And the mode toggle reads "Preview"

  Scenario: Return to preview with my changes
    Given "notes.md" is open in edit mode
    And I have added the line "Paragraph" below the title
    When I switch to preview mode
    Then I see the paragraph "Paragraph" below the title

  Scenario: Toggle with the keyboard
    Given "notes.md" is open in preview mode
    When I press the mode toggle shortcut
    Then I am in edit mode
```

## Out of scope
- Choosing the shortcut itself (story "Use standard keyboard shortcuts").
- Side-by-side mode (not planned for the MVP).

## Notes
The current mode is kept per window.
~~~
