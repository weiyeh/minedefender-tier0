@layer1 @I19 @R67 @R27
Feature: Mailbox access needs a current rotated token and every envelope a valid PQ signature
  As MineDefender
  I want the mailbox to refuse expired or unknown tokens (R67) and envelopes whose
  ML-DSA-65 signature does not verify with the registered box key (R27)
  So that neither side can be impersonated and a stolen token stops working

  Background:
    Given a running mailbox service with token TTL 6 seconds and grace 3 seconds
    And a registered box with mailbox "A"

  @R67 @refuses
  Scenario: An expired token is refused
    Given the box's token for mailbox "A" has expired
    When the box drops a valid envelope of type "agent.message" into mailbox "A"
    Then the drop is refused with status 401

  @R67 @permits
  Scenario: A fresh token is permitted
    Given the box's token for mailbox "A" is fresh
    When the box drops a valid envelope of type "agent.message" into mailbox "A"
    Then the drop is accepted with status 202
    And the mailbox holds 1 envelope of type "agent.message" from the box

  @R67 @refuses
  Scenario: An unknown token is refused
    When the box drops a valid envelope of type "agent.message" into mailbox "A" using token "not-a-token"
    Then the drop is refused with status 401

  @R67 @refuses
  Scenario: A token for another mailbox is refused
    Given a registered box with mailbox "B"
    When the box drops a valid envelope of type "agent.message" into mailbox "A" using the token of mailbox "B"
    Then the drop is refused with status 403

  @R67 @permits
  Scenario: A rotated token is permitted and the previous one survives only the grace period
    When the box rotates its token for mailbox "A"
    Then the rotation is accepted with status 200
    And the box drops a valid envelope of type "agent.message" into mailbox "A" using the new token
    And the drop is accepted with status 202
    And the box drops a valid envelope of type "agent.message" into mailbox "A" using the previous token
    And the drop is accepted with status 202
    When 4 seconds pass
    And the box drops a valid envelope of type "agent.message" into mailbox "A" using the previous token
    Then the drop is refused with status 401

  @R67 @permits
  Scenario: An expired token is recovered by a PQ re-authentication signed with the box key
    Given the box's token for mailbox "A" has expired
    When the box drops a valid envelope of type "agent.message" into mailbox "A"
    Then the drop is refused with status 401
    When the box re-authenticates mailbox "A" with a signature made with its box key
    Then the re-authentication is accepted with status 200
    When the box drops a valid envelope of type "agent.message" into mailbox "A"
    Then the drop is accepted with status 202
    And the mailbox holds 1 envelope of type "agent.message" from the box

  @R27 @refuses
  Scenario: An envelope signed with a different key is refused
    When the box drops an envelope of type "agent.message" into mailbox "A" signed with a different key
    Then the drop is refused with status 401
    And the mailbox holds 0 envelopes of type "agent.message" from the box

  @R27 @refuses
  Scenario: An envelope whose body was altered after signing is refused
    When the box drops an envelope of type "agent.message" into mailbox "A" whose sent_at was altered after signing
    Then the drop is refused with status 401

  @R27 @permits
  Scenario: An envelope signed with the registered box key is permitted
    When the box drops a valid envelope of type "agent.message" into mailbox "A"
    Then the drop is accepted with status 202
    And the response JSON has key "receipt_id"

  @R27 @refuses
  Scenario: A reply signed with a key other than Layer-1's is refused
    When layer1 drops an envelope of type "service.reply" into mailbox "A" signed with a different key
    Then the drop is refused with status 401

  @R67 @R27
  Scenario: A duplicate idempotency key returns the original receipt and stores nothing
    When the box drops a valid envelope of type "agent.message" into mailbox "A"
    And the box drops the same envelope into mailbox "A" again
    Then the second drop is answered with status 200 and the same receipt_id
    And the mailbox holds 1 envelope of type "agent.message" from the box

  @R67 @refuses
  Scenario: An envelope over the size bound is refused
    When the box drops an envelope of type "agent.message" into mailbox "A" whose serialised size is 262145 bytes
    Then the drop is refused with status 413

  @R67 @refuses
  Scenario: A setup code is consumed once
    When a box performs mailbox setup with setup code "one-shot"
    Then the setup is accepted with status 201
    When another box performs mailbox setup with setup code "one-shot"
    Then the setup is refused with status 409
