@issue-31 @P2
Feature: Search and replace text

  Background:
    Given a document containing "cat" three times is open in edit mode

  @ac-31.1 @ui
  Scenario: Find occurrences
    When I search for "cat"
    Then the three occurrences are highlighted
    And I see "1 of 3"

  @ac-31.2 @ui
  Scenario: Replace one occurrence
    When I replace the current occurrence of "cat" with "dog"
    Then the document contains "cat" twice and "dog" once

  @ac-31.3 @ui
  Scenario: Replace all
    When I replace all "cat" with "dog"
    Then the document contains "dog" three times

  @ac-31.4 @ui
  Scenario: No match
    When I search for "bird"
    Then I see "No results"
