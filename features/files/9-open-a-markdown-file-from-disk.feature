@issue-9 @P0
Feature: Open a Markdown file from disk

  @ac-9.1 @core
  Scenario: Open a file through the dialog
    Given a file "notes.md" exists on disk
    When I open "notes.md" through the open dialog
    Then its content is displayed

  @ac-9.2 @core
  Scenario: The dialog shows Markdown files
    When I start opening a file
    Then the dialog lists files with the extensions ".md" and ".markdown"

  @ac-9.3 @core
  Scenario: The window shows the file name
    When I open "notes.md"
    Then the window title contains "notes.md"

  @ac-9.4 @ui
  Scenario: The file cannot be read
    Given a file "locked.md" that I am not allowed to read
    When I open "locked.md"
    Then I see an error message saying the file cannot be read
    And the previously displayed document is unchanged
