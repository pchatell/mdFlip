@issue-35 @P1 @manual
Feature: Install MdFlip on my system

  @ac-35.1
  Scenario Outline: Install on each platform
    Given I am on <os>
    When I install MdFlip from the <package> package
    Then I can launch MdFlip from the system menu

    Examples:
      | os      | package            |
      | Windows | .msi               |
      | Linux   | .deb               |

  @ac-35.2
  Scenario: Uninstall
    Given MdFlip is installed
    When I uninstall it
    Then it no longer appears in the system menu
