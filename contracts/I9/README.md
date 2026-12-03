# I9 — Image factory → device (install, update, rollback)

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2 (Tier 1 images); the hosting image is Phase 1 but is built by compose (A-3), not by this contract).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `image-manifest` + signed image |
| direction | factory → device |
| message shape (TOPOLOGY §4) | manifest: class (security/feature), behaviour-change declaration, slot, rollback pointer |
| simulator for the far side | a VM target with a refusing-signature arm |
| rulings | R17, R19, R49 |
| first phase needing v1 | 2 (Tier 1 images); the hosting image is Phase 1 but is built by compose (A-3), not by this contract |

## What the v1 contract must provide

The signed manifest schema and the A/B boot-path verification rule (R49 class rule). In Phase 1 the hosting image is a plain container image built by `docker compose up --build`; no manifest is produced.

Artifacts expected here when phase 2 (Tier 1 images); the hosting image is Phase 1 but is built by compose (A-3), not by this contract opens:

- `manifest.schema.json` — class, behaviour-change declaration, slot, rollback pointer

Fields TBD (phase 2 (Tier 1 images); the hosting image is Phase 1 but is built by compose (A-3), not by this contract). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
