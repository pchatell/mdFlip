@issue-33 @P1
Feature: Follow the system light or dark theme

  @ui @ac-33.1
  Scenario Outline: Theme at launch
    Given my system uses the <theme> appearance
    When I launch MdFlip
    Then MdFlip uses the <theme> theme

    Examples:
      | theme |
      | light |
      | dark  |

  @ui @ac-33.2
  Scenario: The system theme changes
    Given MdFlip is open in the light theme
    When my system switches to the dark appearance
    Then MdFlip switches to the dark theme
