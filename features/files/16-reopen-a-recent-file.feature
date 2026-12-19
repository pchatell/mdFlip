@issue-16 @P2
Feature: Reopen a recent file

  @ac-16.1 @core
  Scenario: Recent files are listed
    Given I have opened "a.md" then "b.md"
    When I view the recent files
    Then "b.md" is listed before "a.md"

  @ac-16.2 @core
  Scenario: The list is limited
    Given I have opened 12 different files
    When I view the recent files
    Then I see the 10 most recent ones

  @ac-16.3 @ui
  Scenario: A recent file was deleted
    Given "a.md" is in the recent files but no longer exists
    When I open "a.md" from the recent files
    Then I see a message saying "a.md" was not found
    And "a.md" is removed from the recent files
