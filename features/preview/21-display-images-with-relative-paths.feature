@issue-21 @P1
Feature: Display images with relative paths

  @ac-21.1 @core
  Scenario: A relative image is displayed
    Given "docs/guide.md" references "img/logo.png"
    And "docs/img/logo.png" exists
    When I open "docs/guide.md"
    Then the image is displayed

  @ac-21.2 @core
  Scenario: A missing image
    Given "guide.md" references "missing.png" which does not exist
    When I open "guide.md"
    Then a placeholder shows the alt text of the image
    And the rest of the document is rendered

  @ac-21.3 @core
  Scenario: A remote image
    Given "guide.md" references "https://example.com/logo.png"
    When I open "guide.md"
    Then the image is displayed
