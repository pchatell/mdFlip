@issue-34 @P2
Feature: Choose the theme manually

  @ui @ac-34.1
  Scenario Outline: Choose a theme
    When I choose the "<choice>" theme
    Then MdFlip uses <result>

    Examples:
      | choice | result              |
      | Light  | the light theme     |
      | Dark   | the dark theme      |
      | System | the system theme    |

  @ui @ac-34.2
  Scenario: The choice is remembered
    Given I have chosen the "Dark" theme
    When I restart MdFlip
    Then MdFlip uses the dark theme
