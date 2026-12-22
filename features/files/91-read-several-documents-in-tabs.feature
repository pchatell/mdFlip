@issue-91 @P0
Feature: Read several documents in tabs

  @ac-91.1 @ui
  Scenario: Open a second document
    Given "notes.md" is open
    When I open "todo.md"
    Then I see the content of "todo.md"
    And I see the tabs "notes.md" and "todo.md"

  @ac-91.2 @ui
  Scenario: A single document shows no tab bar
    When I open "notes.md"
    Then I see no tab bar

  @ac-91.3 @ui
  Scenario: Return to a document where I left it
    Given "notes.md" and "todo.md" are open in tabs
    And I have scrolled "notes.md" to the section "Usage"
    And I have switched to the tab "todo.md"
    When I switch to the tab "notes.md"
    Then the section "Usage" is in view

  @ac-91.4 @ui
  Scenario: Open a file that is already open
    Given "notes.md" and "todo.md" are open in tabs
    And the tab "todo.md" is displayed
    When I open "notes.md"
    Then I see the content of "notes.md"
    And there are still 2 tabs

  @ac-91.5 @core
  Scenario: Follow a link to another document
    Given "notes.md" is open
    When I click a link to "other.md"
    Then "other.md" opens in a new tab

  @ac-91.6 @ui
  Scenario: Switch tabs with the keyboard
    Given "notes.md" and "todo.md" are open in tabs
    And the tab "notes.md" is displayed
    When I press "Ctrl+Tab"
    Then I see the content of "todo.md"
