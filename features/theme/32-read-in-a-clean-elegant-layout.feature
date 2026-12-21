@issue-32 @P0
Feature: Read in a clean, elegant layout

  @ac-32.1 @ui
  Scenario: Centred reading column
    When I open "notes.md" in a wide window
    Then the text is in a centred column of comfortable reading width

  @ac-32.2 @ui
  Scenario: Minimal interface
    When I open "notes.md"
    Then the only controls visible are the file name, the mode toggle and the More options button

  @ac-32.3 @ui
  Scenario: File actions are in the More options menu
    Given "notes.md" is open
    When I open the More options menu
    Then it offers "Open…" and "Recent files"

  @ac-32.4 @ui
  Scenario Outline: Careful typography
    Given a document containing <element>
    When I open it
    Then <element> follows the MdFlip typography style

    Examples:
      | element      |
      | headings     |
      | block quotes |
      | code blocks  |
      | tables       |

  @ac-32.5 @ui
  Scenario: Resizing the window
    Given "notes.md" is open
    When I narrow the window to 500 pixels
    Then the text reflows without horizontal scrolling
