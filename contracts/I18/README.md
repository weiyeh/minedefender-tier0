# I18 — Refined-data handler (format-agnostic)

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `rust-trait` + `rdf-schema` |
| direction | device-internal and layer1 |
| message shape (TOPOLOGY §4) | the stubbed calls callers use; one handler per format; first format is RDF |
| simulator for the far side | in-memory handler implementing the stubs |
| rulings | R56, R58 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

The handler trait and the first format's shapes. Tier 0 refines nothing (R1).

Artifacts expected here when phase 2 opens:

- `rdf/` — vocabulary and shapes (SHACL or equivalent)
- `trait.rs` (or the crate's public API) — documented contracts per method, checked against the schemas it carries

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
