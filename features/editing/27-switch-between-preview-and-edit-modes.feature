@issue-27 @P0 @ui
Feature: Switch between preview and edit modes

  Background:
    Given a file "notes.md" containing "# Title"

  @ac-27.1
  Scenario: The file opens in preview mode
    When I open "notes.md"
    Then I see "Title" rendered as a level 1 heading
    And the mode toggle is an icon button labelled "Edit (Ctrl+E)"

  @ac-27.2
  Scenario: Switch to edit mode
    Given "notes.md" is open in preview mode
    When I switch to edit mode
    Then I see the source text "# Title"
    And the mode toggle is an icon button labelled "Read (Ctrl+E)"

  @ac-27.3
  Scenario: Return to preview with my changes
    Given "notes.md" is open in edit mode
    And I have added the line "Paragraph" below the title
    When I switch to preview mode
    Then I see the paragraph "Paragraph" below the title

  @ac-27.4
  Scenario: Toggle with the keyboard
    Given "notes.md" is open in preview mode
    When I press "Ctrl+E"
    Then I am in edit mode
