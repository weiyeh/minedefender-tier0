# I3 — Agents ← vault (read-only)

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `rust-trait` + `data-schema` |
| direction | device-internal |
| message shape (TOPOLOGY §4) | read-only query API over the vault; retrieval context block |
| simulator for the far side | seeded vault |
| rulings | Principle 3, R2 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

A read-only query trait an agent may call and the schema of the retrieval context block it returns. Phase 1 has no vault and no agent (A-9).

Artifacts expected here when phase 2 opens:

- `schema/` — storage or record schema (SQL or JSON Schema) with its additive-only migration rule

- `trait.rs` (or the crate's public API) — documented contracts per method, checked against the schemas it carries

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
