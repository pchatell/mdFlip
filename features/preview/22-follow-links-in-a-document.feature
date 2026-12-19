@issue-22 @P1
Feature: Follow links in a document

  @ac-22.1 @core
  Scenario: An external link
    When I click a link to "https://example.com"
    Then it opens in my default browser

  @ac-22.2 @ui
  Scenario: An anchor link
    Given the document has a heading "Install"
    When I click a link to "#install"
    Then the view scrolls to the heading "Install"

  @ac-22.3 @ui
  Scenario: A link to another Markdown file
    When I click a link to "other.md"
    Then "other.md" opens in MdFlip

  @ac-22.4 @ui
  Scenario: A broken link
    When I click a link to "missing.md"
    Then I see a message saying "missing.md" was not found
