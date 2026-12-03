# I11 — Tier 0 → Tier 1 migration bundle

**Status:** v1 built in Phase 1 build increment 2 (R116: "all data gathered will be held in a
separate container which can be easily migrated to the LocalDefender should the customer opt
to upgrade"). The export is built now, not format only (G13).

| | |
|---|---|
| contract kind(s) (TOPOLOGY §3) | `bundle-format` |
| direction | hosting → device: exported by the customer's Tier 0 container (`md-localdefender`), imported by the customer's fresh LocalDefender |
| message shape (TOPOLOGY §4) | same layout as I16's backup bundle; state and overrides preserved — the whole data directory, the audit chain included |
| simulator for the far side | the acceptance suite starts a real `md-localdefender` in awaiting-import mode (`md_localdefender::testing`) |
| rulings | R6 (Tier 0 data migrates into the box), R26 (zero-knowledge: the key is the customer's), R81 (the restored box continues the same audit chain from a `restore` entry), R116; stand-in A-15 |
| first phase needing v1 | 1 (increment 2) |

## Layout

The bundle is one JSON object, the output of `md_core::pq::seal_symmetric`:

```json
{ "alg": "AES-256-GCM", "nonce": "<base64, 12 bytes>", "ct": "<base64, ciphertext + 16-byte tag>" }
```

Under the seal is the plaintext **manifest**, `bundle/migration_bundle.schema.json` (closed):

```json
{
  "bundle_version": 1,
  "bundle_id": "<uuid v4>",
  "created_at": "<RFC 3339 UTC>",
  "pseudonym_hash": "<sha3-256 hex of the pseudonym — never the pseudonym>",
  "files": {
    "identity.json": "<base64>",
    "mailbox_session.json": "<base64> | null",
    "switchboard.json": "<base64>",
    "orecart.db": "<base64>",
    "audit.db": "<base64>",
    "outbox.db": "<base64>"
  },
  "audit_head": { "chain_length": 42, "head_hash": "<64 hex>" }
}
```

The SQLite files are snapshots taken with the SQLite backup API (`rusqlite::backup`) while the
box holds each store's lock, so WAL content is included and every snapshot is consistent.

## Key (R26, A-15)

`POST /v1/account/export` on the box's management API generates a fresh random 32-byte
**migration key** (OS RNG), seals the manifest under it and returns
`{ "bundle_id", "migration_key": "<base64>", "bundle": { alg, nonce, ct }, "size_bytes", "verification" }`
(`verification` is the migration check below).
The key is returned once; the box does not keep it, the hosting layer passes the response
through without storing it (it logs sizes only), the portal shows it once to the customer. Nobody
but the customer can open the bundle (R26 zero-knowledge; A-15 stands in for the fob, which is
Tier 1). R27 allows 256-bit symmetric constructions; nothing classical is used.

## Audit chain continuity (R81)

Before the snapshot the exporting box appends `bundle.exported { bundle_id, chain_length }`, so
the bundle's chain ends with the record of its own export and `audit_head` names that event.
`POST /v1/account/import` (body `{ "migration_key", "bundle" }`) on a fresh box (no identity yet;
`MD_AWAIT_IMPORT=true`, no setup code) opens the bundle, validates the manifest against the
schema, writes the files into `MD_DATA_DIR`, opens the audit chain and **verifies every hash
and link** (400 if broken or if `audit_head` does not match), then appends
`restore { restored_from_head: <head_hash>, chain_length_before: <chain_length>, bundle_id }`
and continues normally: same identity, same mailbox session (Layer-1's pseudonym binding
holds), same switchboard and `consent_seq` — the restored chain is exactly one event longer than
the imported one, and the next switch change carries the next `consent_seq` (R25: Layer-1's
projection is unchanged by a migration). An initialised box answers 409 `already_initialised`; a
wrong key 400.

## Migration check (added 2026-11-18)

So that a customer can confirm their data arrived before deciding about the hosted copy, export
and import each compute the same short check, each from what it really holds:

`verification = { "code": "XXXX-XXXX-XXXX", "connections": int, "classes": int, "chain_length": int }`

- `code` is the first 60 bits of
  `sha3-256("md-migration-verification-v1\n" + bundle_id + "\n" + audit_head.head_hash + "\n" + audit_head.chain_length + "\n" + connections + "\n" + classes)`
  in Crockford base32 (alphabet `0123456789ABCDEFGHJKMNPQRSTVWXYZ`), three groups of four.
- **Export** counts the OreCart rows under the same lock as the snapshot, and the classes of
  the switchboard it packs; `audit_head` is the manifest's.
- **Import** counts the rows and classes of the stores now live on the box (not the bundle's
  claims) and uses the imported head. It returns `verification` in its answer and keeps
  `{ bundle_id, imported_at, verification }` in `migration_verification.json`.
- `GET /v1/account/verification` on the box returns that object; `404 no_import` on a box that
  was never restored from a bundle (every hosted box); 503 while awaiting import.
- Equal codes mean: this box holds that export, whole. The code is not a credential, derives
  from no secret, and carries no host name, pseudonym or key. The hosting relay never reaches
  `/v1/account/*`; the portal receives the exporting side's `verification` only inside the
  export answer, keeps a hash of the code, and never shows or returns it
  (`contracts/portal/README.md`).

After the customer confirms the import, the hosted copy is purged with an audited
`hosting.purge` (R5), the last event of the old container's chain.

## Artifacts

- `bundle/migration_bundle.schema.json` — the closed manifest schema (embedded in
  `md_core::schemas` as `Schema::MigrationBundle`).
- Implementation: `crates/md-localdefender/src/migration.rs`; primitives
  `md_core::pq::{seal_symmetric, open_symmetric, SymmetricSealed}`.
