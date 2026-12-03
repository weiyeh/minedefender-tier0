@layer1 @I15 @R25
Feature: Consent projection follows the box, which is the source of truth
  As MineDefender
  I want Layer-1 to hold a pseudonymous projection of each box's switches
  and to apply only events newer than what it holds
  So that the box wins any disagreement (R25)

  Background:
    Given a running mailbox service
    And a running layer1 service connected to the mailbox
    And a registered box with mailbox "A" and pseudonym "P"

  @R25 @permits
  Scenario: A newer consent_seq is applied
    When the box drops a valid envelope of type "consent.update" into mailbox "A" with consent_seq 1 and class "echo.test" egress on
    Then within 5 seconds "GET /internal/consent/P" on layer1 shows consent_seq 1
    And the consent projection for "P" shows class "echo.test" with egress on
    When the box drops a valid envelope of type "consent.update" into mailbox "A" with consent_seq 2 and class "echo.test" egress off
    Then within 5 seconds "GET /internal/consent/P" on layer1 shows consent_seq 2
    And the consent projection for "P" shows class "echo.test" with egress off

  @R25 @refuses
  Scenario: An older consent_seq is ignored
    Given the consent projection for "P" holds consent_seq 5 with class "echo.test" egress on
    When the box drops a valid envelope of type "consent.update" into mailbox "A" with consent_seq 3 and class "echo.test" egress off
    Then within 5 seconds the refused list on layer1 contains 1 entry with reason containing "consent_seq"
    And "GET /internal/consent/P" on layer1 shows consent_seq 5
    And the consent projection for "P" shows class "echo.test" with egress on

  @R25 @refuses
  Scenario: A consent_seq equal to the stored one is ignored
    Given the consent projection for "P" holds consent_seq 5 with class "echo.test" egress on
    When the box drops a valid envelope of type "consent.update" into mailbox "A" with consent_seq 5 and class "echo.test" egress off
    Then within 5 seconds the refused list on layer1 contains 1 entry with reason containing "consent_seq"
    And the consent projection for "P" shows class "echo.test" with egress on

  @R25 @R1 @refuses
  Scenario: A consent.update claiming refine_and_sell at Tier 0 fails schema validation
    When the box drops a valid envelope of type "consent.update" into mailbox "A" with consent_seq 1 and class "echo.test" refine_and_sell on
    Then within 5 seconds the refused list on layer1 contains 1 entry with reason containing "schema"
    And "GET /internal/consent/P" on layer1 returns status 404

  @R25
  Scenario: The projection never stores the mailbox_id
    When the box drops a valid envelope of type "consent.update" into mailbox "A" with consent_seq 1 and class "echo.test" egress on
    Then within 5 seconds "GET /internal/consent/P" on layer1 shows consent_seq 1
    And the response body does not contain the key "mailbox_id"
