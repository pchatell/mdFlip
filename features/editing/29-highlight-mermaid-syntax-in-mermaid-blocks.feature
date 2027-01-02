@issue-29 @P1
Feature: Highlight Mermaid syntax in mermaid blocks

  @ac-29.1 @ui
  Scenario: Mermaid keywords are highlighted
    Given I am in edit mode
    When I type a "mermaid" block containing "graph TD; A-->B"
    Then "graph", "TD" and "-->" are highlighted as Mermaid syntax

  @ac-29.2 @ui
  Scenario: Markdown around the block keeps its highlighting
    Given a "mermaid" block followed by "# Next"
    When I view the source in edit mode
    Then "# Next" is highlighted as a heading

  @ac-29.3 @ui
  Scenario: Other code blocks are not treated as Mermaid
    Given a "python" code block containing "graph = 1"
    When I view the source in edit mode
    Then "graph" is not highlighted as a Mermaid keyword
