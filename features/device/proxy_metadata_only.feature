@device @I1 @R4 @R21
Feature: Tier 0 proxy records connection metadata only
  As the Tier 0 customer
  I want the hosted proxy to record only host, port, byte counts and timing of my connections
  So that nothing inside my traffic is ever read, parsed or stored (R4) and the education
  surface can still show me what a tracker would see (R21)

  Background:
    Given a running localdefender with egress default "deny"
    And a local plain-HTTP echo server at "echo.test:9000"
    And the class "echo.test" has egress on and capture on

  @R4 @R21
  Scenario: A CONNECT tunnel yields one metadata row with host, port, bytes and timing only
    When a client sends "CONNECT echo.test:9000" through the proxy and exchanges 1024 bytes containing the secret "SECRET-7f3a9c"
    Then the proxy returns status 200 to the CONNECT
    And the OreCart holds exactly 1 connection_metadata row for class "echo.test"
    And that row has dst_host "echo.test" and dst_port 9000 and protocol "connect"
    And that row has bytes_up greater than 0 and bytes_down greater than 0
    And that row has ts_start earlier than or equal to ts_end
    And the connection_metadata table has exactly the columns "schema_version, ts_start, ts_end, dst_host, dst_port, bytes_up, bytes_down, protocol, class"

  @R4 @R21
  Scenario: The secret carried through the tunnel never appears in any database or log
    When a client sends "CONNECT echo.test:9000" through the proxy and exchanges 1024 bytes containing the secret "SECRET-7f3a9c"
    Then the string "SECRET-7f3a9c" does not appear in "orecart.db"
    And the string "SECRET-7f3a9c" does not appear in "audit.db"
    And the string "SECRET-7f3a9c" does not appear in "outbox.db"
    And the string "SECRET-7f3a9c" does not appear in the captured localdefender log

  @R4 @R21
  Scenario: An absolute-form HTTP request records host and port, never path, query or headers
    When a client sends "GET http://echo.test:9000/private/SECRET-7f3a9c?token=SECRET-7f3a9c" through the proxy with header "X-Secret: SECRET-7f3a9c"
    Then the proxy returns status 200
    And the OreCart holds exactly 1 connection_metadata row for class "echo.test"
    And that row has dst_host "echo.test" and dst_port 9000 and protocol "http"
    And the string "SECRET-7f3a9c" does not appear in "orecart.db"
    And the string "SECRET-7f3a9c" does not appear in the captured localdefender log

  @R21
  Scenario: The tracker view is built from metadata alone
    When a client sends "CONNECT echo.test:9000" through the proxy and exchanges 1024 bytes containing the secret "SECRET-7f3a9c"
    And the customer calls "GET /v1/education/tracker-view" on the management API
    Then the response status is 200
    And the response JSON for class "echo.test" has "connection_count" equal to 1
    And the response JSON for class "echo.test" has keys "destinations, connection_count, bytes, first_seen, last_seen, hours_of_day"
    And the string "SECRET-7f3a9c" does not appear in the response body
