# I5 — Device → Data MarketPlace: consented line items for an RFDP

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `mailbox-message` |
| direction | device → layer1 |
| message shape (TOPOLOGY §4) | line item: transaction id, product reference, grant term; a consent audit event precedes transmit |
| simulator for the far side | fake marketplace intake that validates the envelope |
| rulings | R13, R53, R55, R77 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

One `mailbox-message` type (`marketplace.line_item`) carried in the I19 envelope. Tier 0 does not sell (R1), so no line item exists in Phase 1.

Artifacts expected here when phase 2 opens:

- `messages/<type>.schema.json` — one closed JSON Schema per message type carried in the I19 envelope (size bound, idempotency key per the envelope)

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
