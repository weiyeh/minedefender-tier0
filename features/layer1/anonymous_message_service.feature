@layer1 @I14 @R24 @R105 @R106
Feature: Anonymous Message Service keeps the mailbox mapping inside Layer-1
  As MineDefender
  I want every message from a box to receive a transaction_id and a fresh customer_id
  and the Layer-2 side to see neither mailbox_id nor pseudonym
  So that Layer-2 and buyers can only group, never re-identify (R24, R105),
  and replies still reach the right box through the lookup table (R106)

  Background:
    Given a running mailbox service
    And a running layer1 service connected to the mailbox
    And a registered box with mailbox "A" and pseudonym "P"

  @R24 @R105
  Scenario: The transaction list never contains mailbox_id or pseudonym
    When the box drops a valid envelope of type "agent.message" into mailbox "A" with product_ref "connection-metadata"
    Then within 5 seconds "GET /v2/transactions" on layer1 lists 1 transaction
    And the response body does not contain the key "mailbox_id"
    And the response body does not contain the key "pseudonym"
    And the response body does not contain the value of mailbox "A"
    And the response body does not contain the value of pseudonym "P"
    And every listed transaction has keys "transaction_id, customer_id, product_ref, received_at"

  @R105
  Scenario: The customer_id is never the mailbox_id
    When the box drops a valid envelope of type "agent.message" into mailbox "A" with product_ref "connection-metadata"
    Then within 5 seconds "GET /v2/transactions" on layer1 lists 1 transaction
    And the customer_id of every listed transaction is different from the id of mailbox "A"
    And the customer_id of every listed transaction is different from pseudonym "P"

  @R105
  Scenario: Two messages from one box receive two different customer_ids
    When the box drops a valid envelope of type "agent.message" into mailbox "A" with product_ref "connection-metadata"
    And the box drops a valid envelope of type "agent.message" into mailbox "A" with product_ref "connection-metadata"
    Then within 5 seconds "GET /v2/transactions" on layer1 lists 2 transactions
    And the customer_ids of the listed transactions are all different
    And the transaction_ids of the listed transactions are all different

  @R24 @R105
  Scenario: The single-transaction view carries the body and still no identity
    When the box drops a valid envelope of type "agent.message" into mailbox "A" with product_ref "connection-metadata"
    Then within 5 seconds "GET /v2/transactions" on layer1 lists 1 transaction
    When layer2 calls "GET /v2/transactions/{customer_id}" on layer1 for that transaction
    Then the response status is 200
    And the response JSON has keys "transaction_id, customer_id, product_ref, received_at, body"
    And the response body does not contain the key "mailbox_id"
    And the response body does not contain the key "pseudonym"

  @R106 @permits
  Scenario: A reply addressed by customer_id reaches the box's mailbox
    When the box drops a valid envelope of type "agent.message" into mailbox "A" with product_ref "connection-metadata"
    Then within 5 seconds "GET /v2/transactions" on layer1 lists 1 transaction
    When layer2 calls "POST /v2/transactions/{customer_id}/reply" on layer1 for that transaction with body:
      """
      { "body": { "answer": "hello box" } }
      """
    Then the response status is 202
    And within 5 seconds the box picks up 1 envelope of type "service.reply" from mailbox "A"
    And the picked-up envelope is signed with Layer-1's key
    And the opened payload has "transaction_id" equal to that transaction's transaction_id
    And the opened payload has "body.answer" equal to "hello box"

  @R106 @refuses
  Scenario: A reply to an unknown customer_id is refused
    When layer2 calls "POST /v2/transactions/cust_does_not_exist/reply" on layer1 with body:
      """
      { "body": { "answer": "nobody" } }
      """
    Then the response status is 404
    And the mailbox holds 0 envelopes of type "service.reply" from layer1

  @R24 @refuses
  Scenario: The Layer-2 side needs the layer2 token
    When a caller without a layer2 token calls "GET /v2/transactions" on layer1
    Then the response status is 401

  @R24 @refuses
  Scenario: The Layer-2 token does not open the internal side
    When a caller with the layer2 token calls "GET /internal/consent/P" on layer1
    Then the response status is 401
