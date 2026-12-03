# I7 — Productization → Layer-2 services → buyers

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 3).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `openapi` |
| direction | layer1 → layer2 → buyer |
| message shape (TOPOLOGY §4) | buyer-facing delivery and RFDP APIs; `customer_id`s only; latency tiers as delivery cadence |
| simulator for the far side | a fake buyer per delivery cadence |
| rulings | R24, R52, R53, R92, R99, R105 |
| first phase needing v1 | 3 |

## What the v1 contract must provide

A buyer-facing OpenAPI document keyed by per-sale `customer_id` only (R105); never a `mailbox_id` or pseudonym. Phase 1's I14 `/v2/transactions` already enforces that rule on the Layer-2 side.

Artifacts expected here when phase 3 opens:
- `openapi.yaml` — every operation names its security scheme; schemas closed; negative tests generated

Fields TBD (phase 3). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
