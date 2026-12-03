@device @I1 @R116 @R41 @R4
Feature: The hosted proxy needs the customer's own credentials
  As the Tier 0 customer
  I want my hosted proxy, which is reachable from the internet, to serve only me
  So that a stranger can neither use it nor pollute my switchboard with classes I never saw (R116, A-14; R41)
  and my credentials never land in any store or log (R4)

  Background:
    Given a running localdefender with proxy credentials "md-alice:Pa55word-Secret-7f3a9c" and egress default "deny"
    And a local plain-HTTP echo server at "echo.test:9000"
    And the class "echo.test" has egress on and capture on

  @R116 @refuses
  Scenario: A CONNECT without credentials is refused with 407 and nothing is recorded
    When a client sends "CONNECT echo.test:9000" through the proxy
    Then the proxy returns status 407 to the CONNECT
    And the proxy response carries a Basic challenge for realm "MineDefender"
    And the OreCart holds exactly 0 connection_metadata rows in total
    And the audit chain contains 0 events of type "egress.refused"
    And no notice is pending on the box

  @R116 @refuses
  Scenario: A CONNECT with wrong credentials is refused with 407 and nothing is recorded
    When a client sends "CONNECT echo.test:9000" through the proxy with proxy credentials "md-alice:not-the-password"
    Then the proxy returns status 407 to the CONNECT
    And the OreCart holds exactly 0 connection_metadata rows in total
    And the audit chain contains 0 events of type "egress.refused"
    And no notice is pending on the box

  @R116 @R41 @refuses
  Scenario: A stranger cannot make a new class appear on the switchboard
    Given the class "stranger.test" has never been seen
    When a client sends "CONNECT stranger.test:9000" through the proxy
    Then the proxy returns status 407 to the CONNECT
    And the class "stranger.test" has never been seen
    And the audit chain contains 0 events of type "notice.raised"

  @R116 @refuses
  Scenario: An absolute-form request without credentials is refused with 407
    When a client sends "GET http://echo.test:9000/" through the proxy with header "X-Probe: 1"
    Then the proxy returns status 407
    And the OreCart holds exactly 0 connection_metadata rows in total

  @R116 @permits
  Scenario: A CONNECT with the right credentials is permitted and recorded as metadata
    When a client sends "CONNECT echo.test:9000" through the proxy with proxy credentials "md-alice:Pa55word-Secret-7f3a9c"
    Then the proxy returns status 200 to the CONNECT
    And the OreCart holds exactly 1 connection_metadata row for class "echo.test"
    And that row has dst_host "echo.test" and dst_port 9000 and protocol "connect"

  @R116 @permits
  Scenario: An absolute-form request with the right credentials is permitted
    When a client sends "GET http://echo.test:9000/" through the proxy with proxy credentials "md-alice:Pa55word-Secret-7f3a9c"
    Then the proxy returns status 200
    And the OreCart holds exactly 1 connection_metadata row for class "echo.test"

  @R116 @R4
  Scenario: The credentials never appear in the OreCart, the audit chain, the outbox or the log
    When a client sends "CONNECT echo.test:9000" through the proxy with proxy credentials "md-alice:Pa55word-Secret-7f3a9c"
    Then the proxy returns status 200 to the CONNECT
    And the OreCart holds exactly 1 connection_metadata row for class "echo.test"
    And the string "Pa55word-Secret-7f3a9c" does not appear in "orecart.db"
    And the string "Pa55word-Secret-7f3a9c" does not appear in "audit.db"
    And the string "Pa55word-Secret-7f3a9c" does not appear in "outbox.db"
    And the string "Pa55word-Secret-7f3a9c" does not appear in the captured localdefender log
    And the Basic credential for "md-alice:Pa55word-Secret-7f3a9c" does not appear in "orecart.db"
    And the Basic credential for "md-alice:Pa55word-Secret-7f3a9c" does not appear in the captured localdefender log
