# I6 — Data MarketPlace → Device: catalogue, RFDP Product Cards, tombstones, pricing

**Status:** declared skeleton only (TOPOLOGY §7: not in the Phase 1 slice). Fields TBD (phase 2).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `mailbox-message` + `feed-format` |
| direction | layer1 → device |
| message shape (TOPOLOGY §4) | Product Card, tombstone, grant notice as messages; daily market-price feed (R95) as a signed feed |
| simulator for the far side | static catalogue file; static price feed |
| rulings | R10, R59, R60, R90, R91, R95 |
| first phase needing v1 | 2 |

## What the v1 contract must provide

Message schemas for Product Card, tombstone and grant notice, plus the signed price-feed bundle format.

Artifacts expected here when phase 2 opens:

- `messages/<type>.schema.json` — one closed JSON Schema per message type carried in the I19 envelope (size bound, idempotency key per the envelope)

- `feed/` — signed, versioned bundle format

Fields TBD (phase 2). Nothing in Phase 1 depends on this interface; the id is stable and is never renumbered.
