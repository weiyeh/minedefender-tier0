# I22 — PII relay

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 3).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `mailbox-message` + `openapi` + `data-schema` |
| direction | device → layer1 (MD proxy) → buyer |
| message shape (TOPOLOGY §4) | box side: encrypted package submission; buyer side: package retrieval; encrypted-package envelope carrying the per-person salt and identity hashes (pass-through or onion relay per Q103) |
| simulator for the far side | a buyer simulator that decrypts with a test key and verifies hashes |
| rulings | R96, R97, R99, R100, R101, R109 |
| first phase needing v1 | 3 |

## What the v1 contract must provide

The submission message type, the buyer retrieval API and the encrypted-package envelope schema. No PII exists at Tier 0 (R1, R21).

Artifacts expected here when phase 3 opens:
- `openapi.yaml` — every operation names its security scheme; schemas closed; negative tests generated
- `messages/<type>.schema.json` — one closed JSON Schema per message type carried in the I19 envelope (size bound, idempotency key per the envelope)
- `schema/` — storage or record schema (SQL or JSON Schema) with its additive-only migration rule

Fields TBD (phase 3). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
