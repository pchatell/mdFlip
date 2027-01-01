@issue-24 @P0
Feature: Render Mermaid diagrams in preview

  @ac-24.1 @ui
  Scenario Outline: Diagram types are rendered
    Given a file with a "mermaid" code block containing a <type> diagram
    When I open it
    Then I see the <type> diagram drawn

    Examples:
      | type      |
      | flowchart |
      | sequence  |
      | class     |
      | gantt     |
      | state     |

  @ac-24.2 @ui
  Scenario: Several diagrams in one document
    Given a file with three "mermaid" code blocks
    When I open it
    Then I see three diagrams in document order
