@issue-81 @P1 @ui
Feature: Format text with keyboard shortcuts

  @ac-81.1
  Scenario Outline: Wrap the selection in markup
    Given "notes.md" is open in edit mode with the line "Say hello"
    And "hello" is selected
    When I press "<shortcut>"
    Then the line reads "<result>"

    Examples:
      | shortcut | result          |
      | Ctrl+B   | Say **hello**   |
      | Ctrl+I   | Say *hello*     |

  @ac-81.2
  Scenario: Remove the markup when the selection is already formatted
    Given "notes.md" is open in edit mode with the line "Say **hello**"
    And "hello" is selected
    When I press "Ctrl+B"
    Then the line reads "Say hello"

  @ac-81.3
  Scenario: Insert empty markup without a selection
    Given "notes.md" is open in edit mode with an empty line
    When I press "Ctrl+B"
    Then the line reads "****"
    And the caret is between the two pairs of asterisks

  @ac-81.4
  Scenario: Turn the selection into a link
    Given "notes.md" is open in edit mode with the line "Read the docs"
    And "docs" is selected
    When I press "Ctrl+K"
    Then the line reads "Read the [docs]()"
    And the caret is between the parentheses

  @ac-81.5
  Scenario: No formatting in preview mode
    Given "notes.md" is open in preview mode
    When I press "Ctrl+B"
    Then the document is unchanged
