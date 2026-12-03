@device @I10 @R46 @R10
Feature: Append-only audit chain and anchoring of its head
  As the Tier 0 customer
  I want every change on my box to be a hash-chained, append-only audit event
  whose PQ-signed head is anchored by growth and by bounded interval (R46)
  So that neither I nor MineDefender can rewrite history, and revocation is itself on the record (R10)

  Background:
    Given a running mailbox service
    And a running localdefender registered with the mailbox and anchoring every 3 events or every 2 seconds
    And a local plain-HTTP echo server at "echo.test:9000"

  @R46
  Scenario: The chain verifies after a sequence of events
    When the customer calls "PUT /v1/switchboard/echo.test" on the management API with body:
      """
      { "egress": true, "capture": true }
      """
    And a client sends "CONNECT echo.test:9000" through the proxy
    And the customer calls "GET /v1/audit/verify" on the management API
    Then the response status is 200
    And the response JSON has "ok" equal to true
    And the response JSON has "length" greater than 0
    And every event in the audit chain has hash equal to sha3-256 of its prev_hash and its canonical JSON
    And the first event in the audit chain has prev_hash of 64 zeros

  @R46
  Scenario: The chain head is signed with the box key
    When the customer calls "GET /v1/audit/head" on the management API
    Then the response status is 200
    And the response JSON has keys "chain_length, head_hash, signed_at, head_signature"
    And the response JSON has "head_signature.alg" equal to "ML-DSA-65"
    And the head_signature verifies with the box signing key over the canonical JSON of "chain_length, head_hash, pseudonym, signed_at"

  @R46
  Scenario: An anchor record is dropped into the mailbox after 3 events
    When 3 audit events are appended on the box
    Then within 5 seconds the mailbox holds 1 envelope of type "anchor.record" from the box
    And the audit chain contains 1 event of type "anchor.sent"

  @R46
  Scenario: An anchor record is dropped into the mailbox after the bounded interval even without growth
    Given the box has just anchored
    When no audit events are appended for 3 seconds
    Then within 5 seconds the mailbox holds 2 envelopes of type "anchor.record" from the box

  @R46
  Scenario: A local anchor is written when the mailbox is unreachable
    Given the mailbox service is stopped
    When 3 audit events are appended on the box
    Then within 5 seconds the local anchor file holds 1 anchor record
    And the audit chain contains 1 event of type "anchor.local"
    And the audit chain contains 0 events of type "anchor.sent"

  @R46
  Scenario: The local anchor is retried once the mailbox is back
    Given the mailbox service is stopped
    And 3 audit events are appended on the box
    And the local anchor file holds 1 anchor record
    When the mailbox service is started again
    Then within 5 seconds the mailbox holds 1 envelope of type "anchor.record" from the box
    And the audit chain contains 1 event of type "anchor.sent"

  @R10 @R46
  Scenario: Turning a class off is itself a chain event and is pushed to the cloud
    Given the class "echo.test" has egress on and capture on
    When the customer calls "PUT /v1/switchboard/echo.test" on the management API with body:
      """
      { "capture": false }
      """
    Then the response status is 200
    And the audit chain contains 1 event of type "switch.changed" with payload field "capture" equal to false
    And within 5 seconds the mailbox holds 2 envelopes of type "consent.update" from the box
    And the audit chain contains 2 events of type "consent.sent"
