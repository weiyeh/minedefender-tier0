@hosting @I19 @R116 @R63 @R5 @R81 @R24
Feature: Customer lifecycle — sign-up, payment, activation, one container per customer, migration
  As a MineDefender customer
  I want to sign up, pay, and only then receive my own hosted container with its own data,
  to run it from a dashboard that reaches my box and nobody else's,
  and to migrate everything to my LocalDefender and have the hosted copy purged
  So that nothing is gathered before I am a customer (R116), sign-up stays invite-only until
  counsel's review (R63), the identified side never learns my pseudonym or mailbox (R24),
  the audit chain continues on my box from a restore entry (R81) and the hosted copy ends
  with an audited hosting.purge (R5)

  Background:
    Given the hosted stack is running with sign-up mode "invited" and invite codes "INVITE-A, INVITE-B"

  @R63 @R116 @refuses
  Scenario: Sign-up without an invite code is refused while sign-up is invite-only
    When a visitor signs up as "Alice" with no invite code
    Then the sign-up is refused with status 422
    And the portal has no account for "Alice"
    And the visitor is not logged in

  @R63 @R116 @permits
  Scenario: Sign-up with an unused invite code is permitted and logs the customer in
    When a visitor signs up as "Alice" with invite code "INVITE-A"
    Then the sign-up is accepted and "Alice" is logged in
    And the portal has an account for "Alice"
    And the invite code "INVITE-A" is used up

  @R63 @R116 @permits
  Scenario: In open sign-up mode a visitor signs up without an invite code
    Given the portal runs with sign-up mode "open"
    When a visitor signs up as "Bob" with no invite code
    Then the sign-up is accepted and "Bob" is logged in
    And the portal has an account for "Bob"

  @R116
  Scenario: The landing page lists the three plans with placeholder prices
    When a visitor opens "GET /" on the portal
    Then the response status is 200
    And the page lists plan 0 "Hosted", plan 1 "LocalDefender" and plan 2 "LocalDefender Plus"
    And the page marks every price as a placeholder
    And the page says sign-up is invite-only

  @R116 @R41
  Scenario: No container exists before the subscription is activated
    Given a customer "Alice" signed up with invite code "INVITE-A"
    Then hosting has no customer container
    And the portal shows no container for "Alice"
    When "Alice" opens "GET /app" on the portal
    Then "Alice" is redirected to "/plans"
    When "Alice" starts checkout for plan 0
    Then "Alice" is redirected to the payment simulator's checkout page
    And hosting has no customer container
    When "Alice" pays on the payment simulator
    Then the payment simulator reports the session as paid with its webhook delivered
    And hosting has no customer container
    And the portal shows no container for "Alice"

  @R116
  Scenario: Checkout, simulated payment and return activate the subscription exactly once
    Given a customer "Alice" signed up with invite code "INVITE-A"
    When "Alice" starts checkout for plan 0
    Then "Alice" is redirected to the payment simulator's checkout page
    And "Alice"'s plan 0 subscription is "pending_payment"
    When "Alice" pays on the payment simulator
    Then the payment simulator reports the session as paid with its webhook delivered
    And "Alice"'s plan 0 subscription is "active"
    And the portal holds exactly 1 payment record
    When "Alice" follows the payment simulator's return to the portal
    Then "Alice" is redirected to "/activate"
    And the portal holds exactly 1 payment record
    When the payment simulator's webhook for "Alice"'s last payment is delivered again
    Then the response status is 200
    And the response JSON has "status" equal to "already_active"
    And the portal holds exactly 1 payment record

  @R116 @R24
  Scenario: Activation creates exactly one container with its own data directory and shows the proxy password once
    Given a customer "Alice" with an active plan 0 subscription
    When "Alice" activates the hosted container on the portal
    Then the response status is 200
    And the page shows the proxy host, port, username and a password
    And hosting has exactly 1 customer container
    And the container of "Alice" runs in-process with its own data directory
    And the container of "Alice" has egress default deny and an empty switchboard
    When "Alice" opens "GET /activate" on the portal
    Then the response status is 200
    And the page shows the proxy host, port and username but no password
    And hosting has exactly 1 customer container
    And the portal database does not contain the proxy password of "Alice"

  @R116
  Scenario: Two customers get two containers with two data directories and two proxy ports
    Given a customer "Alice" with an activated hosted container
    And a customer "Bob" with an activated hosted container
    Then hosting has exactly 2 customer containers
    And the containers of "Alice" and "Bob" have different data directories
    And the containers of "Alice" and "Bob" have different proxy ports
    And the containers of "Alice" and "Bob" have different pseudonyms and mailbox ids

  @R116 @R7 @R40 @permits
  Scenario: The dashboard switch toggle reaches the customer's own box and no other
    Given a customer "Alice" with an activated hosted container
    And a customer "Bob" with an activated hosted container
    And a local plain-HTTP echo server at "echo.test:9000"
    When "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    Then the proxy returns status 403 to the CONNECT
    When "Alice" opens the dashboard
    Then the dashboard lists class "echo.test" with egress off and capture off
    When "Alice" turns egress on for class "echo.test" from the dashboard
    Then "Alice" is redirected to "/app"
    When "Alice" opens the dashboard
    Then the dashboard lists class "echo.test" with egress on and capture off
    And the container of "Alice" shows class "echo.test" with egress on and capture off and refine_and_sell off
    And the container of "Bob" does not know class "echo.test"
    When "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    Then the proxy returns status 200 to the CONNECT

  @R24 @R116
  Scenario: Neither the hosting database nor any portal page carries the container's mailbox id or pseudonym
    Given a customer "Alice" with an activated hosted container
    And the container of "Alice" is registered with the mailbox
    When "Alice" opens every portal page
    Then no page opened by "Alice" contains the mailbox id or the pseudonym of their container
    And the hosting database does not contain the mailbox id or the pseudonym of "Alice"'s container
    And the portal database does not contain the mailbox id or the pseudonym of "Alice"'s container

  @R81 @R5 @R116 @R26
  Scenario: Upgrade, export, import into a fresh LocalDefender, confirm — the chain continues and the hosted copy is purged
    Given a customer "Alice" with an activated hosted container
    And the container of "Alice" is registered with the mailbox
    And a local plain-HTTP echo server at "echo.test:9000"
    And "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    And "Alice" turns egress on for class "echo.test" from the dashboard
    And "Alice" turns capture on for class "echo.test" from the dashboard
    And "Alice" sends "CONNECT echo.test:9000" through their hosted proxy with their credentials
    And the proxy returns status 200 to the CONNECT
    And the container of "Alice" holds exactly 1 connection_metadata row for class "echo.test"
    When "Alice" upgrades to plan 1 and pays
    Then "Alice"'s plan 1 subscription is "active"
    And hosting has exactly 1 customer container
    When "Alice" exports their data for migration
    Then the export page shows the migration key once and offers the encrypted bundle
    And the migration key does not appear on "Alice"'s account page
    And the portal database does not contain the migration key
    And the bundle bytes do not contain the pseudonym of the exported box
    Given a fresh localdefender awaiting import
    When the bundle is imported into the fresh box with the migration key
    Then the import is accepted with status 200
    And the fresh box's audit chain verifies and is one event longer than the exported chain
    And the last event of the fresh box's audit chain is "restore"
    And the fresh box's switchboard equals the exported box's switchboard
    And the fresh box reports the same pseudonym and mailbox id as the exported box
    And the fresh box's OreCart holds exactly 1 connection_metadata row for class "echo.test"
    When "Alice" confirms the migration
    Then "Alice" is redirected to "/account?notice=migrated"
    And "Alice"'s account page shows the plan 0 subscription as "migrated"
    And "Alice"'s plan 0 subscription is "migrated"
    And the old container of "Alice" ended with "hosting.purge" as its last audit event
    And the data directory of "Alice"'s old container is gone
    And hosting shows the customer of "Alice" as "purged"
    And hosting has no customer container
