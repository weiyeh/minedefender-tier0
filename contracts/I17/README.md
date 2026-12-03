# I17 — Payment co-signature

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 3).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `mailbox-message` |
| direction | device → layer1 → device |
| message shape (TOPOLOGY §4) | co-sign request: pseudonym, merchant, amount, period counters, box signature; response: share or refusal reason |
| simulator for the far side | co-signer simulator with a fixed limit set and a refusing arm |
| rulings | R35, R36, R37, R87 |
| first phase needing v1 | 3 |

## What the v1 contract must provide

Two message types (request and response) carried in the I19 envelope. No payments in Phase 1.

Artifacts expected here when phase 3 opens:

- `messages/<type>.schema.json` — one closed JSON Schema per message type carried in the I19 envelope (size bound, idempotency key per the envelope)

Fields TBD (phase 3). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
