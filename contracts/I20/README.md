# I20 — Local management API

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `openapi` |
| direction | protected network → device |
| message shape (TOPOLOGY §4) | the box's own settings; every call authenticated; scheme per Q90 before INFOSEC review |
| simulator for the far side | in-memory management service with a WAN-side probe arm that must be refused |
| rulings | R38, R40, R85 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

The full OpenAPI document of the box's management surface. Phase 1 already serves the Tier 0 subset of it on `md-localdefender` port 8080 (switchboard, notices, activity, audit, orecart summary, education, identity, purge) with bearer `MD_MGMT_TOKEN` on LAN CIDRs as a stand-in for Q90 (A-7); the `GET /v1/audit/head` endpoint stands in for the customer-app anchor target of I10. The v1 document is written when Phase 2 opens; the Phase 1 routes are frozen so it can only grow.

Artifacts expected here when phase 2 opens:
- `openapi.yaml` — every operation names its security scheme; schemas closed; negative tests generated

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
