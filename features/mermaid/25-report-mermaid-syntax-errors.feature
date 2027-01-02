@issue-25 @P0
Feature: Report Mermaid syntax errors

  @ac-25.1 @ui
  Scenario: An invalid diagram
    Given a file with a "mermaid" block containing "graph TD; A-->"
    When I open it
    Then I see an error message in place of the diagram
    And the message says what is wrong

  @ac-25.2 @ui
  Scenario: The rest of the document is rendered
    Given a file with an invalid diagram followed by a paragraph "End"
    When I open it
    Then I see the paragraph "End"
