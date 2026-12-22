@issue-19 @P0
Feature: Render GitHub Flavored Markdown extensions

  @ac-19.1 @core
  Scenario Outline: GFM elements are rendered
    Given a file containing "<markdown>"
    When I open it
    Then I see <rendered>

    Examples:
      | markdown                  | rendered                         |
      | - [x] done                | a checked task "done"            |
      | ~~old~~                   | "old" struck through             |
      | https://example.com       | a link to "https://example.com"  |

  @ac-19.2 @core
  Scenario: A table is rendered
    Given a file containing a pipe table with the columns "Name" and "Age"
    When I open it
    Then I see a table with the headers "Name" and "Age"

  @ac-19.3 @ui
  Scenario: Task lists are read-only in preview
    Given a file with the task "- [ ] todo"
    When I click the task checkbox in preview
    Then the file content is unchanged
