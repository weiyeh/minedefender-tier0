@hosting @R116 @R36 @A-11
Feature: Test payments — the portal's own payment stub for running and trying the product
  As an operator running MineDefender before a real payment processor exists
  I want the portal to offer a clearly labelled test-payment page (MD_PAYMENTS_MODE=stub)
  that activates a subscription exactly as a simulated payment does, and that does not exist at all otherwise
  So that nobody can mistake it for a real payment, nobody can pay or see someone else's test
  payment, and activation (R116) behaves the same whichever payment mode runs

  Background:
    Given the hosted stack is running with sign-up mode "invited" and invite codes "INVITE-A, INVITE-B"

  @R116 @refuses
  Scenario: With test payments off the test-payment pages do not exist
    Given a customer "Alice" signed up with invite code "INVITE-A"
    Then "Alice" gets 404 from every test-payment route of a made-up session
    When "Alice" opens "GET /plans" on the portal
    Then the page shows no test-payments banner

  @R116 @permits
  Scenario: With test payments on a customer pays on the test-payment page and the subscription is activated
    Given the portal runs with test payments "on"
    And a customer "Alice" signed up with invite code "INVITE-A"
    When "Alice" opens "GET /plans" on the portal
    Then the page shows the test-payments banner
    When "Alice" starts a test checkout for plan 0
    Then "Alice" is redirected to the test-payment page
    And the page shows the test-payments banner
    And "Alice"'s plan 0 subscription is "pending_payment"
    And hosting has no customer container
    When "Alice" pays on the test-payment page
    And "Alice" follows the test payment's return to the portal
    Then "Alice" is redirected to "/activate"
    And "Alice"'s plan 0 subscription is "active"
    And the portal holds exactly 1 payment record
    And the payments simulator holds no checkout session
    And hosting has no customer container
    When "Alice" activates the hosted container on the portal
    Then the response status is 200
    And hosting has exactly 1 customer container

  @R116 @refuses
  Scenario: Cancelling a test payment leaves no active subscription and no container
    Given the portal runs with test payments "on"
    And a customer "Alice" signed up with invite code "INVITE-A"
    When "Alice" starts a test checkout for plan 0
    And "Alice" is redirected to the test-payment page
    And "Alice" cancels on the test-payment page
    Then "Alice" is redirected to "/plans?notice=cancelled"
    And "Alice" has no active subscription
    And the portal holds exactly 0 payment records
    And hosting has no customer container
    And the test payment of "Alice" shows as cancelled
    When "Alice" opens "GET /app" on the portal
    Then "Alice" is redirected to "/plans"

  @R116 @R24 @refuses
  Scenario: Another customer cannot see or pay someone else's test payment
    Given the portal runs with test payments "on"
    And a customer "Alice" signed up with invite code "INVITE-A"
    And a customer "Bob" signed up with invite code "INVITE-B"
    When "Alice" starts a test checkout for plan 0
    Then "Bob" gets 404 for every request on the test payment of "Alice"
    And a stranger without a session opens the test payment of "Alice"
    And "Alice"'s plan 0 subscription is "pending_payment"
    And the test payment of "Alice" is still open
    And hosting has no customer container
