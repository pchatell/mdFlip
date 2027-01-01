@issue-26 @P1
Feature: Match diagrams to the light or dark theme

  @ac-26.1 @ui
  Scenario Outline: Diagrams follow the theme
    Given the app uses the <theme> theme
    When I open a file with a flowchart
    Then the flowchart uses <theme> colours

    Examples:
      | theme |
      | light |
      | dark  |

  @ac-26.2 @ui
  Scenario: Changing theme while reading
    Given a file with a flowchart is open in the light theme
    When the app switches to the dark theme
    Then the flowchart is redrawn in dark colours
