@layer1 @I8 @R24 @R43
Feature: Telemetry carries a privacy class and per-device metrics never leave the box
  As MineDefender
  I want every metric in a telemetry feed to declare its privacy class
  and Layer-1 to refuse a whole feed that carries a per-device-local-only metric
  So that only aggregates cross the pseudonymisation boundary (R24, R43)

  Background:
    Given a running mailbox service
    And a running layer1 service connected to the mailbox
    And a registered box with mailbox "A" and pseudonym "P"

  @R43 @R24 @refuses
  Scenario: A feed with a per-device-local-only metric is refused as a whole
    When the box drops a valid envelope of type "telemetry.feed" into mailbox "A" with metrics:
      | name                 | value | privacy_class          | class     |
      | connections_total    | 12    | per-class-count        | echo.test |
      | device_uptime_secs   | 3600  | per-device-local-only  |           |
    Then within 5 seconds the refused list on layer1 contains 1 entry with reason containing "per-device-local-only"
    And "GET /internal/metrics?name=connections_total" on layer1 lists 0 metrics
    And "GET /internal/metrics?name=device_uptime_secs" on layer1 lists 0 metrics

  @R43 @R24 @permits
  Scenario: A feed of aggregate and per-class-count metrics is accepted
    When the box drops a valid envelope of type "telemetry.feed" into mailbox "A" with metrics:
      | name                 | value | privacy_class    | class     |
      | connections_total    | 12    | per-class-count  | echo.test |
      | bytes_total          | 4096  | aggregate-k      |           |
      | egress_refused_total | 3     | per-class-count  | echo.test |
    Then within 5 seconds "GET /internal/metrics?name=connections_total" on layer1 lists 1 metric
    And "GET /internal/metrics?name=bytes_total" on layer1 lists 1 metric
    And "GET /internal/metrics?name=egress_refused_total" on layer1 lists 1 metric
    And the refused list on layer1 contains 0 entries

  @R43 @refuses
  Scenario: A metric without a privacy class fails schema validation
    When the box drops a valid envelope of type "telemetry.feed" into mailbox "A" with metrics:
      | name              | value | privacy_class | class     |
      | connections_total | 12    |               | echo.test |
    Then within 5 seconds the refused list on layer1 contains 1 entry with reason containing "schema"

  @R24 @refuses
  Scenario: A metric label that names a destination host fails schema validation
    When the box drops a valid envelope of type "telemetry.feed" into mailbox "A" with a metric labelled "dst_host" equal to "echo.test"
    Then within 5 seconds the refused list on layer1 contains 1 entry with reason containing "schema"
