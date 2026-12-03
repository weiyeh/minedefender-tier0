@layer1 @I10 @R46
Feature: Audit-anchor sink accepts only a growing chain
  As MineDefender
  I want the pseudonymous anchor sink to keep every signed chain head it receives
  and to refuse a head whose chain_length regressed
  So that a box whose chain was rewound or forked is noticed (R46)

  Background:
    Given a running mailbox service
    And a running layer1 service connected to the mailbox
    And a registered box with mailbox "A" and pseudonym "P"

  @R46 @permits
  Scenario: A first anchor is stored
    When the box drops a valid envelope of type "anchor.record" into mailbox "A" with chain_length 10
    Then within 5 seconds "GET /internal/anchors/P" on layer1 lists 1 anchor
    And the latest anchor for "P" has chain_length 10
    And the latest anchor for "P" has head_signature alg "ML-DSA-65"

  @R46 @permits
  Scenario: A longer chain is stored after a shorter one
    Given the anchor sink holds an anchor for "P" with chain_length 10
    When the box drops a valid envelope of type "anchor.record" into mailbox "A" with chain_length 13
    Then within 5 seconds "GET /internal/anchors/P" on layer1 lists 2 anchors
    And the latest anchor for "P" has chain_length 13

  @R46 @permits
  Scenario: An equal chain_length is stored as a bounded-interval anchor
    Given the anchor sink holds an anchor for "P" with chain_length 10
    When the box drops a valid envelope of type "anchor.record" into mailbox "A" with chain_length 10
    Then within 5 seconds "GET /internal/anchors/P" on layer1 lists 2 anchors

  @R46 @refuses
  Scenario: An anchor with a regressed chain_length is refused
    Given the anchor sink holds an anchor for "P" with chain_length 10
    When the box drops a valid envelope of type "anchor.record" into mailbox "A" with chain_length 7
    Then within 5 seconds the refused list on layer1 contains 1 entry with reason containing "chain_length"
    And "GET /internal/anchors/P" on layer1 lists 1 anchor
    And the latest anchor for "P" has chain_length 10

  @R46 @R27 @refuses
  Scenario: An anchor whose head_signature does not verify is refused
    When the box drops a valid envelope of type "anchor.record" into mailbox "A" with chain_length 10 and a head_signature made with a different key
    Then within 5 seconds the refused list on layer1 contains 1 entry with reason containing "head_signature"
    And "GET /internal/anchors/P" on layer1 lists 0 anchors
