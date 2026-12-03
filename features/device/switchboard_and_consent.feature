@device @I15 @R7 @R8 @R40 @R41 @R48 @R1
Feature: Switchboard, default-deny egress and consent per class
  As the Tier 0 customer
  I want every class of connection to default off, to be told when a new class appears,
  to enable it once and to undo that later
  So that nothing moves or is collected without my choice (R7, R8, R40, R41, R48)
  and nothing is ever refined or sold at Tier 0 (R1)

  Background:
    Given a running localdefender with egress default "deny"
    And a local plain-HTTP echo server at "echo.test:9000"
    And the class "echo.test" has never been seen

  @R8 @R41 @refuses
  Scenario: Egress for a class seen for the first time is refused
    When a client sends "CONNECT echo.test:9000" through the proxy
    Then the proxy returns status 403 to the CONNECT
    And the audit chain contains 1 event of type "egress.refused"
    And the OreCart holds exactly 0 connection_metadata rows for class "echo.test"
    And the switchboard shows class "echo.test" with egress off and capture off and refine_and_sell off

  @R8 @R40 @permits
  Scenario: Egress is permitted once the customer turns the switch on
    Given the class "echo.test" has egress on and capture on
    When a client sends "CONNECT echo.test:9000" through the proxy
    Then the proxy returns status 200 to the CONNECT
    And the audit chain contains 0 events of type "egress.refused"
    And the OreCart holds exactly 1 connection_metadata row for class "echo.test"

  @R41 @R48
  Scenario: Nothing is recorded while capture is off
    Given the class "echo.test" has egress on and capture off
    When a client sends "CONNECT echo.test:9000" through the proxy and exchanges 1024 bytes containing the secret "SECRET-7f3a9c"
    Then the proxy returns status 200 to the CONNECT
    And the OreCart holds exactly 0 connection_metadata rows for class "echo.test"
    And the audit chain contains 0 events of type "egress.refused"

  @R40 @R41
  Scenario: A new class raises a notice that carries the enable action
    When a client sends "CONNECT echo.test:9000" through the proxy
    And the customer calls "GET /v1/notices" on the management API
    Then the response status is 200
    And the response JSON lists a notice for class "echo.test" with actions "enable_egress, enable_capture"
    And the audit chain contains 1 event of type "notice.raised"

  @R40 @R41
  Scenario: Acting on the notice turns the switch on and appends a switch.changed event
    Given a pending notice exists for class "echo.test"
    When the customer calls "POST /v1/notices/{id}/enable_egress" for that notice on the management API
    Then the response status is 200
    And the switchboard shows class "echo.test" with egress on and capture off and refine_and_sell off
    And the audit chain contains 1 event of type "switch.changed"

  @R40 @R41
  Scenario: Undo restores the previous switch state and appends an undo event without deleting anything
    Given the class "echo.test" has egress on and capture off
    And the latest audit event is a "switch.changed" for class "echo.test"
    When the customer calls "POST /v1/activity/{seq}/undo" for that event on the management API
    Then the response status is 200
    And the switchboard shows class "echo.test" with egress off and capture off and refine_and_sell off
    And the audit chain contains 1 event of type "undo"
    And the audit chain still contains 1 event of type "switch.changed"

  @R1 @R48 @refuses
  Scenario: refine_and_sell cannot be switched on at Tier 0
    Given the class "echo.test" has egress on and capture on
    When the customer calls "PUT /v1/switchboard/echo.test" on the management API with body:
      """
      { "refine_and_sell": true }
      """
    Then the response status is 422
    And the switchboard shows class "echo.test" with egress on and capture on and refine_and_sell off
    And the audit chain contains 0 events of type "switch.changed" with payload field "refine_and_sell" equal to true

  @R7 @R40 @permits
  Scenario: Each of the other two switches is set independently through the switchboard
    When the customer calls "PUT /v1/switchboard/echo.test" on the management API with body:
      """
      { "capture": true }
      """
    Then the response status is 200
    And the switchboard shows class "echo.test" with egress off and capture on and refine_and_sell off
