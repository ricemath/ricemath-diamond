Feature: Factory progress block in README
  Scenario: README refresh uses ordinary project tasks
    Given README.md with one pair of factory-progress markers
    When the progress block is refreshed
    Then only the block between the markers changes
    And no direct development-branch push occurs
    And the Petri net is unchanged
