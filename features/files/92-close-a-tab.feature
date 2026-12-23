@issue-92 @P0
Feature: Close a tab

  @ac-92.1 @ui
  Scenario: Close the displayed tab
    Given "notes.md" and "todo.md" are open in tabs
    And the tab "todo.md" is displayed
    When I close the tab "todo.md"
    Then I see the content of "notes.md"

  @ac-92.2 @ui
  Scenario: Close another tab
    Given "notes.md" and "todo.md" are open in tabs
    And the tab "todo.md" is displayed
    When I close the tab "notes.md"
    Then I still see the content of "todo.md"

  @ac-92.3 @ui
  Scenario: Close with the keyboard
    Given "notes.md" and "todo.md" are open in tabs
    And the tab "todo.md" is displayed
    When I press "Ctrl+W"
    Then the tab "todo.md" is closed

  @ac-92.4 @ui
  Scenario: Close the last document
    Given only "notes.md" is open
    When I press "Ctrl+W"
    Then I see "No file is open"
