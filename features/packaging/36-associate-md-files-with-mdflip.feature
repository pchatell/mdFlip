@issue-36 @P1
Feature: Associate .md files with MdFlip

  @ac-36.1 @manual
  Scenario Outline: MdFlip handles Markdown extensions
    Given MdFlip is installed
    When I double-click a file with the extension "<ext>"
    Then it opens in MdFlip

    Examples:
      | ext       |
      | .md       |
      | .markdown |

  @ac-36.2 @manual
  Scenario: Markdown files show the MdFlip icon
    Given MdFlip is the default app for ".md" files
    When I look at "notes.md" in my file explorer
    Then it shows the MdFlip document icon
