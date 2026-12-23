@issue-28 @P0 @ui
Feature: Edit text with Markdown syntax highlighting

  @ac-28.1
  Scenario Outline: Markdown syntax is highlighted
    Given I am in edit mode
    When I type "<markdown>"
    Then it is highlighted as <element>

    Examples:
      | markdown      | element     |
      | # Title       | a heading   |
      | **bold**      | bold text   |
      | [a](b)        | a link      |
      | `code`        | inline code |

  @ac-28.2
  Scenario: Undo and redo
    Given I am in edit mode and have typed "hello"
    When I undo
    Then "hello" is removed

  @ac-28.3
  Scenario: Line numbers
    Given "notes.md" is open in edit mode
    When I look at the editor
    Then I see a line number next to each line

  @ac-28.4
  Scenario: Large files stay responsive
    Given a file of 5,000 lines is open in edit mode
    When I type a character
    Then it appears without visible delay
