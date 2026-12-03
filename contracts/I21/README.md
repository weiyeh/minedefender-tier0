# I21 — Privacy requests to third parties and buyers

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 3).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `data-schema` |
| direction | layer1 → external |
| message shape (TOPOLOGY §4) | request record: legal basis, subject reference, recipient, sent-at; tracked response record |
| simulator for the far side | a recipient simulator that acknowledges, ignores and refuses |
| rulings | R62, R97, R98 |
| first phase needing v1 | 3 |

## What the v1 contract must provide

The request and response record schemas; counsel review R62 precedes any send.

Artifacts expected here when phase 3 opens:

- `schema/` — storage or record schema (SQL or JSON Schema) with its additive-only migration rule

Fields TBD (phase 3). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
