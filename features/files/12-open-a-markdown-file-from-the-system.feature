@issue-12 @P1
Feature: Open a Markdown file from the system

  @ac-12.1 @e2e
  Scenario: Open from the command line
    When I run "mdflip notes.md"
    Then MdFlip opens "notes.md" and displays its content

  @ac-12.2 @core
  Scenario: Open with "Open with"
    When I open "notes.md" with MdFlip from my file explorer
    Then MdFlip opens "notes.md" and displays its content

  @ac-12.3 @e2e
  Scenario: The file is already open
    Given "notes.md" is already open in MdFlip
    When I open "notes.md" from my file explorer
    Then the MdFlip window comes to the front
    And I see the content of "notes.md"

  @ac-12.4 @ui
  Scenario: Another document is open
    Given "todo.md" is open in MdFlip
    When I open "notes.md" from my file explorer
    Then "notes.md" opens in a new tab of the same window

  @ac-12.5 @ui
  Scenario: The file does not exist
    When I run "mdflip missing.md"
    Then I see an error message saying "missing.md" was not found
