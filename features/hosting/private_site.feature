@hosting @I19 @R116 @R24 @R41 @R7
Feature: The private site of a hosted customer — reached through the portal, enforced by the box
  As a hosted MineDefender customer
  I want a private page at /md/{handle}/ that shows and changes my own switchboard, notices, devices and preferences
  So that I use my own box and nobody else's (R116), every switch still goes through the box's default deny and
  its hash-chained audit log (R8, R41, R10), the browser never holds a site or management token (R24), and
  only the paths of the contract reach the site container

  Background:
    Given the hosted stack is running with sign-up mode "invited" and invite codes "INVITE-A, INVITE-B"

  @R116
  Scenario: After activation hosting reports a site beside the box and login lands on the private site
    Given a customer "Alice" with an activated hosted container
    Then hosting has exactly 1 customer container
    And hosting has exactly 1 site container
    And the site of "Alice" is a second container beside the box
    And hosting reports a healthy site for "Alice"
    When "Alice" logs in again
    Then "Alice" lands on her private site
    When "Alice" opens "GET /md/{handle}" on the portal without the slash

  @R116 @R24 @permits
  Scenario: The root page carries the session's CSRF token and the portal's security headers
    Given a customer "Alice" with an activated hosted container
    When "Alice" opens her private site
    Then the response status is 200
    And the page carries the session's CSRF token of "Alice" and no placeholder
    And the response carries the portal's four security headers and no cookie
    And no site token and no management token of "Alice" appears in the pages and answers seen so far

  @R116 @R24 @refuses
  Scenario: Another customer's handle is a 404 and a stranger is sent to log in
    Given a customer "Alice" with an activated hosted container
    And a customer "Bob" with an activated hosted container
    And the audit chain length and the site's call count of "Alice" are noted
    When "Bob" opens the private site of "Alice"
    Then the response status is 404
    And nothing reached the box or the site of "Alice"
    And a stranger without a session opens the private site of "Alice"

  @R24 @R116 @refuses
  Scenario: A write without the CSRF header is refused and nothing reaches the box
    Given a customer "Alice" with an activated hosted container
    And the audit chain length and the site's call count of "Alice" are noted
    When "Alice" sends "PUT /api/md/switchboard/echo.test" to her private site without the CSRF token and body:
      """
      {"egress": true}
      """
    Then the response status is 403
    And nothing reached the box or the site of "Alice"
    And the container of "Alice" does not know class "echo.test"
    When "Alice" sends "PUT /api/md/switchboard/echo.test" to her private site with a wrong CSRF token and body:
      """
      {"egress": true}
      """
    Then the response status is 403
    And nothing reached the box or the site of "Alice"
    And the container of "Alice" does not know class "echo.test"

  @R7 @R40 @R41 @R10 @permits
  Scenario: A switch enabled on the private site lets that class out through the customer's proxy and is audited by the box
    Given a customer "Alice" with an activated hosted container
    And a customer "Bob" with an activated hosted container
    And a local plain-HTTP echo server at "echo.test:9000"
    And the audit chain length and the site's call count of "Alice" are noted
    When "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    Then the proxy returns status 403 to the CONNECT
    When "Alice" sends "PUT /api/md/switchboard/echo.test" to her private site with the CSRF token and body:
      """
      {"egress": true}
      """
    Then the response status is 200
    And the container of "Alice" shows class "echo.test" with egress on and capture off and refine_and_sell off
    And the container of "Bob" does not know class "echo.test"
    When "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    Then the proxy returns status 200 to the CONNECT
    And the audit chain of the container of "Alice" holds a new "switch.changed" event for class "echo.test" and still verifies
    And the status route of "Alice"'s private site reports a reachable box with a verified chain

  @R1 @R8 @refuses
  Scenario: refine_and_sell cannot be switched on through the private site
    Given a customer "Alice" with an activated hosted container
    And the audit chain length and the site's call count of "Alice" are noted
    When "Alice" sends "PUT /api/md/switchboard/echo.test" to her private site with the CSRF token and body:
      """
      {"refine_and_sell": true}
      """
    Then the response status is 422
    And the response JSON has the error code "not_available_on_hosted" from the private site
    And nothing changed on the box of "Alice"
    And the container of "Alice" does not know class "echo.test"

  @R24 @R116 @refuses
  Scenario: Paths outside the allowlist are refused and the site container is never called
    Given a customer "Alice" with an activated hosted container
    And the audit chain length and the site's call count of "Alice" are noted
    When "Alice" opens "GET /_/" on her private site
    Then the response status is 403
    When "Alice" opens "GET /api/collections/preferences/records" on her private site
    Then the response status is 403
    When "Alice" sends "POST /api/md/switchboard/echo.test" to her private site with the CSRF token and body:
      """
      {"egress": true}
      """
    Then the response status is 403
    When "Alice" sends the raw request target "/md/{handle}/api/md/%2e%2e/%2e%2e/_/" to the portal with the CSRF token
    Then the response status is 403
    When "Alice" sends the raw request target "/md/{handle}/api/md/../../_/" to the portal with the CSRF token
    Then the response status is 403
    And nothing reached the box or the site of "Alice"

  @R24 @refuses
  Scenario: A request body over 64 KiB is refused before it reaches the site
    Given a customer "Alice" with an activated hosted container
    And the audit chain length and the site's call count of "Alice" are noted
    When "Alice" sends a body of 70000 bytes to her private site with the CSRF token
    Then the response status is 413
    And nothing reached the box or the site of "Alice"

  @R116 @permits
  Scenario: The coverage route returns the fixed statements of the contract
    Given a customer "Alice" with an activated hosted container
    When "Alice" sends "GET /api/md/coverage" to her private site without the CSRF token
    Then the response status is 200
    And the coverage answer lists the fixed statements of the contract verbatim

  @R116 @R6 @permits
  Scenario: Preferences and devices round-trip and appear in the data download
    Given a customer "Alice" with an activated hosted container
    And a customer "Bob" with an activated hosted container
    When "Alice" sends "PUT /api/md/preferences" to her private site with the CSRF token and body:
      """
      {"display_name": "Alice's home", "default_device": "android"}
      """
    Then the response status is 200
    When "Alice" sends "POST /api/md/devices" to her private site with the CSRF token and body:
      """
      {"name": "Kitchen tablet", "kind": "tablet"}
      """
    Then the response status is 201
    When "Alice" sends "GET /api/md/preferences" to her private site without the CSRF token
    Then the response JSON has "display_name" equal to "Alice's home"
    And the response JSON has "default_device" equal to "android"
    When "Alice" sends "GET /api/md/devices" to her private site without the CSRF token
    Then the devices answer lists "Kitchen tablet" of kind "tablet"
    When "Alice" opens "GET /account/data/site.json" on the portal
    Then the data download of the private site shows display name "Alice's home" and device "Kitchen tablet"
    And the everything download shows the site of "Alice" with device "Kitchen tablet"
    When "Bob" sends "GET /api/md/preferences" to her private site without the CSRF token
    Then the response JSON has "display_name" equal to ""

  @R5 @R116
  Scenario: Purging the customer removes the site container as well as the box
    Given a customer "Alice" with an activated hosted container
    And hosting has exactly 1 site container
    When hosting purges the customer of "Alice"
    Then hosting has no customer container
    And hosting has exactly 0 site containers
    And the site container of "Alice" is gone with its volume
    And hosting reports the site of "Alice" as "absent"
    And the old container of "Alice" ended with "hosting.purge" as its last audit event
    And the data directory of "Alice"'s old container is gone

  @R116 @refuses
  Scenario: A failed site creation leaves no box, no row and no reserved port, and a retry succeeds
    Given a customer "Alice" with an active plan 0 subscription
    And the creation of the next site container fails
    When "Alice" tries to activate the hosted container
    Then the activation is refused with a server or conflict error
    And hosting has no customer container
    And hosting has exactly 0 site containers
    And hosting holds no customer row
    And the portal shows no container for "Alice"
    When "Alice" activates the hosted container on the portal
    Then the response status is 200
    And hosting has exactly 1 customer container
    And hosting has exactly 1 site container
    And the customer of "Alice" holds the lowest proxy port of hosting's range
    And hosting reports a healthy site for "Alice"

  @R116 @refuses
  Scenario: With a maximum of 1 customer the second customer is refused with 409 and nothing is created
    Given hosting accepts at most 1 customer
    And a customer "Alice" with an activated hosted container
    And a customer "Bob" with an active plan 0 subscription
    When "Bob" tries to activate the hosted container
    Then the activation is refused with a server or conflict error
    And hosting has exactly 1 customer container
    And hosting has exactly 1 site container
    And the portal shows no container for "Bob"
    When a hosting client asks to provision the customer "bob-direct"
    Then the response status is 409
    And the response JSON has the error code "at_capacity"
    And hosting's capacity answer says 1 of 1 customers, state "full"
    And hosting has exactly 1 customer container
    And hosting has exactly 1 site container
