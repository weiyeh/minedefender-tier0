@device @I11 @R81 @R26 @R6 @R24
Feature: The migration bundle — sealed on export, verified on import, the chain continued
  As the Tier 0 customer moving to a LocalDefender
  I want everything my hosted box gathered exported as one sealed bundle that only my key opens,
  and imported into my fresh box so that the same audit chain continues from a restore entry
  So that the data is mine to move (R6), nobody but me can read it in transit (R26, A-15),
  the record of what happened is never broken (R81) and the manifest names no pseudonym (R24)

  Background:
    Given a running mailbox service
    And a running localdefender registered with the mailbox
    And a local plain-HTTP echo server at "echo.test:9000"
    And the class "echo.test" has egress on and capture on
    And a client sends "CONNECT echo.test:9000" through the proxy
    And the OreCart holds exactly 1 connection_metadata row for class "echo.test"

  @R26 @R6 @R24
  Scenario: Export produces a sealed bundle whose bytes carry neither the pseudonym nor the data
    When the customer calls "POST /v1/account/export" on the management API
    Then the response status is 200
    And the response JSON has keys "bundle_id, migration_key, bundle, size_bytes"
    And the response JSON has "bundle.alg" equal to "AES-256-GCM"
    And the box has exported a bundle
    And the bundle bytes do not contain the pseudonym of the exported box
    And the bundle bytes do not contain the mailbox id of the exported box
    And the bundle bytes do not contain the string "echo.test"
    And the audit chain contains 1 event of type "bundle.exported"

  @R81 @R6 @permits
  Scenario: Import into a fresh box continues the audit chain from a restore entry with the same switchboard
    Given the box has exported a bundle
    And a fresh localdefender awaiting import
    When the bundle is imported into the fresh box with the migration key
    Then the import is accepted with status 200
    And the import response reports chain_length_before equal to the exported chain length
    And the fresh box's audit chain verifies and is one event longer than the exported chain
    And the last event of the fresh box's audit chain is "restore"
    And the fresh box's switchboard equals the exported box's switchboard
    And the fresh box reports the same pseudonym and mailbox id as the exported box
    And the fresh box's OreCart holds exactly 1 connection_metadata row for class "echo.test"

  @R26 @refuses
  Scenario: A wrong migration key is refused and the fresh box stays fresh
    Given the box has exported a bundle
    And a fresh localdefender awaiting import
    When the bundle is imported into the fresh box with a wrong migration key
    Then the import is refused with status 400
    And the response JSON has "code" equal to "bundle_does_not_open"
    And the fresh box is still awaiting import

  @R6 @R26 @refuses
  Scenario: A tampered bundle is refused and the fresh box stays fresh
    Given the box has exported a bundle
    And a fresh localdefender awaiting import
    When the bundle is imported into the fresh box with the migration key after one ciphertext byte was altered
    Then the import is refused with status 400
    And the response JSON has "code" equal to "bundle_does_not_open"
    And the fresh box is still awaiting import

  @R81 @refuses
  Scenario: Import into a box that already has an identity is refused
    Given the box has exported a bundle
    When the bundle is imported into the running box with the migration key
    Then the import is refused with status 409
    And the response JSON has "code" equal to "already_initialised"
    And the audit chain contains 0 events of type "restore"

  @R81 @R25 @permits
  Scenario: The restored box continues the consent sequence through the same mailbox
    Given the box has exported a bundle
    And a fresh localdefender awaiting import
    And the bundle is imported into the fresh box with the migration key
    When the customer calls "PUT /v1/switchboard/echo.test" on the fresh box's management API with body:
      """
      { "egress": false }
      """
    Then the response status is 200
    And within 5 seconds the mailbox holds a consent update from the fresh box with a consent_seq greater than the exported one
