@issue-10 @P0 @ui
Feature: Save changes to a file

  Background:
    Given "notes.md" is open in edit mode
    And I have changed its content

  @ac-10.1
  Scenario: Unsaved changes are flagged
    Then the window shows that the document has unsaved changes

  @ac-10.2
  Scenario: Save with the keyboard
    When I press the save shortcut
    Then "notes.md" on disk contains my changes
    And the unsaved changes indicator disappears

  @ac-10.3
  Scenario: The file cannot be written
    Given "notes.md" has become read-only
    When I press the save shortcut
    Then I see an error message saying the file cannot be saved
    And my changes are still in the editor
