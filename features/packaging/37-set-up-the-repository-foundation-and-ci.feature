@issue-37 @P0 @core
Feature: Set up the repository foundation and CI

  @ac-37.1
  Scenario: A pull request whose scenarios all pass goes through the gate
    Given a feature file with the scenarios "Open a file" and "Save a file"
    And both scenarios passed in their test runner
    When the acceptance gate runs
    Then the gate passes with 2 of 2 scenarios covered

  @ac-37.2
  Scenario: A scenario without a passing test blocks the pull request
    Given a feature file with the scenarios "Open a file" and "Save a file"
    And only "Open a file" passed in its test runner
    When the acceptance gate runs
    Then the gate fails and lists "Save a file" as uncovered

  @ac-37.3
  Scenario: A feature file that drifts from its issue blocks the pull request
    Given an issue whose Gherkin has a scenario named "Open a file"
    And its feature file names that scenario "Open a document"
    When the features check runs
    Then the check fails and names the feature file
