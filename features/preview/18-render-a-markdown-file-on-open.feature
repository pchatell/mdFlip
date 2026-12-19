@issue-18 @P0
Feature: Render a Markdown file on open

  @ac-18.1 @ui
  Scenario: Files open in preview mode
    When I open "notes.md"
    Then I see the rendered document, not the source text

  @ac-18.2 @core
  Scenario Outline: Standard Markdown elements are rendered
    Given a file containing "<markdown>"
    When I open it
    Then I see <rendered>

    Examples:
      | markdown          | rendered                       |
      | # Title           | a level 1 heading "Title"      |
      | *word*            | "word" in italics              |
      | **word**          | "word" in bold                 |
      | - item            | a bulleted list with "item"    |
      | > quote           | a block quote "quote"          |
      | [site](https://a.b) | a link "site"                |

  @ac-18.3 @core
  Scenario: An empty file
    When I open an empty file
    Then I see an empty page without an error

  @ac-18.4 @core
  Scenario: Scripts are not executed
    Given a file containing "<script>alert(1)</script>"
    When I open it
    Then no script runs
