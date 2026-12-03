# I16 — Encrypted backup and restore

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `bundle-format` + `mailbox-message` |
| direction | device → layer1 (ciphertext) and layer1 → replacement box |
| message shape (TOPOLOGY §4) | client-side encrypted bundle (disk key wrapped in; unlocked by the fob or the 2-of-3 recovery; restore continues the audit chain); control messages: upload offer, restore request; the bulk ciphertext channel is a to-do under Q78 |
| simulator for the far side | a dumb blob store |
| rulings | R26, R75, R78, R80, R81 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

The bundle layout, key wrapping and the two control message types. The audit event `restore` is declared in the Phase 1 event registry but unused.

Artifacts expected here when phase 2 opens:

- `messages/<type>.schema.json` — one closed JSON Schema per message type carried in the I19 envelope (size bound, idempotency key per the envelope)

- `bundle/` — client-side-encrypted bundle layout and key wrapping

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
