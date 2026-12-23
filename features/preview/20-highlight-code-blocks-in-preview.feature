@issue-20 @P1
Feature: Highlight code blocks in preview

  @ac-20.1 @core
  Scenario: A known language is highlighted
    Given a file with a fenced code block tagged "rust"
    When I open it
    Then the code is syntax highlighted

  @ac-20.2 @ui
  Scenario: An unknown language
    Given a file with a fenced code block tagged "foobar"
    When I open it
    Then the code is shown in a monospace font without highlighting
    And no error is shown

  @ac-20.3 @ui
  Scenario: A block without a language
    Given a file with a fenced code block without a language
    When I open it
    Then the code is shown in a monospace font
