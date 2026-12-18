@issue-39 @P0 @core
Feature: Set up the automated development harness

  @ac-39.1
  Scenario: The dispatcher picks the highest priority ready ticket
    Given the ready ticket #20 in P1 and the ready ticket #21 in P0
    When the dispatcher picks the next ticket
    Then it picks #21

  @ac-39.2
  Scenario: A ticket whose dependency is open is not picked
    Given the ready ticket #21 in P0 that depends on the open issue #19
    And the ready ticket #20 in P1
    When the dispatcher picks the next ticket
    Then it picks #20

  @ac-39.3
  Scenario: A pull request that changes a sensitive path is high risk
    Given a pull request for #9 that changes "app/capabilities/default.json"
    When the risk check runs
    Then the risk is high because of "Tauri permissions"

  @ac-39.4
  Scenario: A pull request that changes another story's acceptance criteria is high risk
    Given a pull request for #9 that changes "features/files/12-save-a-file.feature"
    When the risk check runs
    Then the risk is high because of "acceptance criteria of #12"

  @ac-39.5
  Scenario: A pull request limited to its story is low risk
    Given a pull request for #9 that changes "crates/application/src/open_document.rs"
    When the risk check runs
    Then the risk is low

  @ac-39.6
  Scenario: A commit without the work item id blocks the pull request
    Given a pull request for #9 on the branch "feature/9-open-a-markdown-file-from-disk"
    And a commit titled "feat(files): open a markdown file from disk"
    When the traceability check runs
    Then the check fails and names the commit "feat(files): open a markdown file from disk"

  @ac-39.7
  Scenario: Code changed without its documentation needs a justification
    Given the documentation map links "crates/infrastructure/**" to "docs/architecture.md"
    And a pull request that changes "crates/infrastructure/src/fs.rs"
    When the documentation check runs
    Then the check fails and asks for "Docs: unchanged, <reason>"
