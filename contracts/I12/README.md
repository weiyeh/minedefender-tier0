# I12 — Leakage-pattern and remediation feed

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `feed-format` |
| direction | factory → device |
| message shape (TOPOLOGY §4) | signed, versioned pattern bundle; canary-first; rollback-able like images; curated remediation advice |
| simulator for the far side | static pattern bundle |
| rulings | R9, R19, R33, R34, R42 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

A signed pattern-bundle format with version, canary cohort and rollback pointer. Phase 1 ships a static class catalogue in the image (A-5) and no pattern feed.

Artifacts expected here when phase 2 opens:

- `feed/` — signed, versioned bundle format

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
