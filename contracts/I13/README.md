# I13 — Detection reports

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `mailbox-message` |
| direction | device → layer1 (MDSS) |
| message shape (TOPOLOGY §4) | minimised report: destination, protocol, behaviour signature, timing shape, pattern id; nothing from the OreCarts; audited |
| simulator for the far side | fake collector |
| rulings | R19, R20, R61, R66 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

One message type (`detection.report`) carried in the I19 envelope. The Security Service is the first Tier 1 cloud increment (R47), so nothing is sent in Phase 1.

Artifacts expected here when phase 2 opens:

- `messages/<type>.schema.json` — one closed JSON Schema per message type carried in the I19 envelope (size bound, idempotency key per the envelope)

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
