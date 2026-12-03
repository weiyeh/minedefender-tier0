# I2 — OreCart → Refinery → vault

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `rust-trait` + `rdf-schema` |
| direction | device-internal |
| message shape (TOPOLOGY §4) | refiner interface: fetch, aggregate, anonymise, refine, run; refined product as RDF (provisional behind the Q67 benchmark) |
| simulator for the far side | seeded OreCart rows; a fixed-output refiner |
| rulings | R52, R54, R56, R94 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

A refiner trait with the five documented calls and the first refined-product RDF shape. Tier 0 has no refinery (R1): `refine_and_sell` is pinned false, so nothing here runs in Phase 1.

Artifacts expected here when phase 2 opens:

- `rdf/` — vocabulary and shapes (SHACL or equivalent)
- `trait.rs` (or the crate's public API) — documented contracts per method, checked against the schemas it carries

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
