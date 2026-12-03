@hosting @I11 @R116 @R81 @R5
Feature: Migration check — the customer confirms their data is on their LocalDefender, and only their consent removes the hosted copy
  As a MineDefender customer moving to my LocalDefender
  I want my box to show a check code that the portal confirms,
  and then to be asked, not told, whether the hosted copy of my data is removed
  So that my data stays in my control: nothing is removed until I ask, and asking is easy
  (owner principle of 2026-11-18; the purge itself is the audited hosting.purge of R5)

  Background:
    Given the hosted stack is running with sign-up mode "invited" and invite codes "INVITE-A, INVITE-B"
    And a customer "Alice" with an activated hosted container
    And the container of "Alice" is registered with the mailbox
    And a local plain-HTTP echo server at "echo.test:9000"
    And "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    And "Alice" turns egress on for class "echo.test" from the dashboard
    And "Alice" turns capture on for class "echo.test" from the dashboard
    And "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    And the container of "Alice" holds exactly 1 connection_metadata row for class "echo.test"
    And "Alice" upgrades to plan 1 and pays
    And "Alice" exports their data for migration
    And a fresh localdefender awaiting import
    And the bundle is imported into the fresh box with the migration key

  @permits
  Scenario: The box's check code matches, the customer is prompted, and "not now" keeps the hosted copy
    Then the portal database does not contain the check code the fresh box shows
    And "Alice" is not prompted to remove the hosted copy
    When "Alice" enters the check code the fresh box shows
    Then "Alice" is redirected to "/account/transfer?check=matched"
    And "Alice" is prompted to remove the hosted copy
    And the prompt says the LocalDefender is up to date
    And hosting has exactly 1 customer container
    When "Alice" answers the prompt with not now
    Then "Alice" is redirected to "/account/transfer?check=kept"
    And "Alice" is not prompted to remove the hosted copy
    And "Alice"'s plan 0 subscription is "active"
    And hosting has exactly 1 customer container
    And the container of "Alice" holds exactly 1 connection_metadata row for class "echo.test"

  @refuses
  Scenario: A code that is not the box's brings no prompt and changes nothing
    When "Alice" enters the check code "0000-0000-0000"
    Then "Alice" is redirected to "/account/transfer?check=nomatch"
    And "Alice" is not prompted to remove the hosted copy
    And hosting has exactly 1 customer container
    And the container of "Alice" holds exactly 1 connection_metadata row for class "echo.test"

  @permits
  Scenario: The prompt says what the hosted copy recorded after the export, and consent removes it
    Given "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    And the container of "Alice" holds exactly 2 connection_metadata rows for class "echo.test"
    When "Alice" enters the check code the fresh box shows
    Then "Alice" is prompted to remove the hosted copy
    And the prompt says the hosted service has recorded 1 more connection
    When "Alice" confirms the migration
    Then "Alice" is redirected to "/account?notice=migrated"
    And the old container of "Alice" ended with "hosting.purge" as its last audit event
    And hosting shows the customer of "Alice" as "purged"
    And hosting has no customer container
    And "Alice" is not prompted to remove the hosted copy
