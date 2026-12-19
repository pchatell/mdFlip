@issue-8 @P0 @e2e
Feature: Bootstrap the desktop app with an empty window

  @ac-8.1
  Scenario: The app opens a window
    When I launch MdFlip
    Then a window titled "MdFlip" opens

  @ac-8.2
  Scenario: The app closes cleanly
    Given MdFlip is running
    When I close the window
    Then the app exits without an error
