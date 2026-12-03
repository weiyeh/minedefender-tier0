@device @I20 @R85
Feature: Management API is LAN-only and authenticated
  As the Tier 0 customer
  I want the box's management API to answer only from my protected network and only with my token
  So that nothing on the WAN can change my settings (R85)

  Background:
    Given a running localdefender with management allowed CIDRs "10.0.0.0/8, 192.168.0.0/16"

  @R85 @refuses
  Scenario: A management call from a non-LAN peer is refused
    When a peer at "127.0.0.1" calls "GET /v1/switchboard" on the management API with a valid management token
    Then the response status is 403
    And the response body does not contain a switchboard

  @R85 @permits
  Scenario: A management call from a LAN peer with a valid token is permitted
    Given the management allowed CIDRs are "127.0.0.0/8"
    When a peer at "127.0.0.1" calls "GET /v1/switchboard" on the management API with a valid management token
    Then the response status is 200

  @R85 @refuses
  Scenario: A management call from a LAN peer without a token is refused
    Given the management allowed CIDRs are "127.0.0.0/8"
    When a peer at "127.0.0.1" calls "GET /v1/switchboard" on the management API without a management token
    Then the response status is 401

  @R85 @refuses
  Scenario: A management call from a LAN peer with a wrong token is refused
    Given the management allowed CIDRs are "127.0.0.0/8"
    When a peer at "127.0.0.1" calls "GET /v1/switchboard" on the management API with management token "not-the-token"
    Then the response status is 401

  @R85 @permits
  Scenario: The health check needs no token
    Given the management allowed CIDRs are "127.0.0.0/8"
    When a peer at "127.0.0.1" calls "GET /healthz" on the management API without a management token
    Then the response status is 200
    And the response JSON has "service" equal to "md-localdefender"
