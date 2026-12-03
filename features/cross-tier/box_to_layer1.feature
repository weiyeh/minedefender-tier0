@cross-tier @I15 @I19 @R25 @R7 @R5
Feature: A switch change on the box reaches the Layer-1 consent projection through the mailbox
  As the Tier 0 customer
  I want the switch I flip on my box to be the state Layer-1 holds for my pseudonym
  and a purge to leave nothing opted in on the cloud side
  So that the box is the source of truth end to end (R25) and the cloud copy can be purged (R5)

  Background:
    Given a running mailbox service
    And a running layer1 service connected to the mailbox
    And a running localdefender registered with the mailbox
    And a local plain-HTTP echo server at "echo.test:9000"

  @R25 @R7 @permits
  Scenario: A switch change on the box appears in the consent projection within 5 seconds
    When the customer calls "PUT /v1/switchboard/echo.test" on the management API with body:
      """
      { "egress": true, "capture": true }
      """
    Then the response status is 200
    And the audit chain contains 1 event of type "consent.sent"
    And within 5 seconds "GET /internal/consent/{pseudonym}" on layer1 shows class "echo.test" with egress on and capture on
    And the consent projection for the box's pseudonym shows refine_and_sell off for class "echo.test"

  @R25 @R7 @permits
  Scenario: Turning the switch back off reaches the projection too
    Given the class "echo.test" has egress on and capture on
    And within 5 seconds "GET /internal/consent/{pseudonym}" on layer1 shows class "echo.test" with egress on and capture on
    When the customer calls "PUT /v1/switchboard/echo.test" on the management API with body:
      """
      { "egress": false }
      """
    Then the response status is 200
    And within 5 seconds "GET /internal/consent/{pseudonym}" on layer1 shows class "echo.test" with egress off and capture on

  @R5 @R25 @R10
  Scenario: A purge sends an all-off consent update and records hosting.purge
    Given the class "echo.test" has egress on and capture on
    And a client sends "CONNECT echo.test:9000" through the proxy
    And the OreCart holds exactly 1 connection_metadata row for class "echo.test"
    When the customer calls "POST /v1/account/purge" on the management API
    Then the response status is 200
    And the OreCart holds exactly 0 connection_metadata rows in total
    And the audit chain contains 1 event of type "hosting.purge"
    And within 5 seconds "GET /internal/consent/{pseudonym}" on layer1 shows every class with egress off and capture off
    And the audit chain still contains 1 event of type "hosting.purge"

  @R25 @I19
  Scenario: The consent update is queued and delivered when the mailbox comes back
    Given the mailbox service is stopped
    When the customer calls "PUT /v1/switchboard/echo.test" on the management API with body:
      """
      { "egress": true }
      """
    Then the response status is 200
    And the outbox holds 1 queued message of type "consent.update"
    When the mailbox service is started again
    Then within 5 seconds "GET /internal/consent/{pseudonym}" on layer1 shows class "echo.test" with egress on and capture off
    And the outbox holds 0 queued messages of type "consent.update"
