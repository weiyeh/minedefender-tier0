# I1 — Tier 0 collection path → OreCart (data-schema)

**Status:** Phase 1 v1 (TOPOLOGY §7: in the Phase 1 slice). Contract files in this directory:

| file | kind (TOPOLOGY §3) | what it fixes |
|---|---|---|
| `schema/orecart_tier0.sql` | `data-schema` | the `connection_metadata` table (C01), `miner_manifest`, additive-only migrations split on `-- migration: <n>` |
| `schema/orecart_tier0.schema.json` | `data-schema` | one row, closed: `ts_start, ts_end, dst_host, dst_port, bytes_up, bytes_down, protocol, class, schema_version` |
| `schema/miner_manifest.schema.json` | `data-schema` | `{ miner_type: "tier0-connection-metadata", miner_version, schema_version: 1, products: ["connection-metadata"] }` |

| | |
|---|---|
| direction | customer devices → Tier 0 box (`md-localdefender`) → OreCart (`$MD_DATA_DIR/orecart.db`) |
| rulings | R4 (never TLS interception), R21 (connection metadata only), R41 / R48 (nothing collected until the class's `capture` switch is on), R8 (default-deny egress), R2 (the rows are the customer's own data), R5 (purge) |
| assumption | **A-8**: the collection path is an explicit proxy (G3 is open); see below |

## The Phase 1 collection path (assumption A-8)

Phase 1 collects through an **explicit HTTP proxy** on the box (`MD_PROXY_BIND`, port 3128), not
through transparent interception, a DNS hook or a router integration (G3, the device-side collection
mechanism, is open). The customer points a device or browser at the proxy; everything else is unchanged.

Two request forms are served, and nothing else:

1. **`CONNECT host:port`** (every HTTPS connection). The box opens a TCP connection to `host:port`
   and splices bytes in both directions. The tunnelled bytes are moved, never read, parsed or stored:
   no TLS interception, no certificate on the customer's device, and — in Phase 1 — no SNI parsing
   (R4). What the box learns is exactly `dst_host`, `dst_port`, the byte counts and the timing.
2. **Absolute-form plain HTTP** (`GET http://host[:port]/path HTTP/1.1`). The request is forwarded to
   the origin and the response bytes relayed. Only `host` and `port` are kept; the path, query,
   headers and body are forwarded and forgotten (R21).

Every connection goes through the same gate, in this order:

| step | ruling | effect |
|---|---|---|
| classify `dst_host` | R7, R70 (A-5 static catalogue) | longest catalogue suffix match, else the registrable domain with category `unknown` |
| first sight of a class | R41, R40 | class created with `egress`, `capture`, `refine_and_sell` all off; `notice.raised` audit event; a notice with `enable_egress` / `enable_capture` actions (never a modal) |
| `egress` off | R8 (`MD_EGRESS_DEFAULT=deny`) | `HTTP 403` to the client, `egress.refused` audit event, **no OreCart row** |
| `egress` on, `capture` off | R41, R48 | the connection is tunnelled; **nothing is recorded** — the switch itself is the only record |
| `egress` on, `capture` on | R21 | one `connection_metadata` row (the fields above, `schema_version: 1`) |
| `refine_and_sell` | R1 | pinned off at Tier 0; `PUT` with `true` → `422`; no refinery reads the OreCart |

The row is validated against `schema/orecart_tier0.schema.json` before insert (closed schema: a
path, header or SNI field cannot be added by accident). `GET /v1/orecart/summary` on the management
API returns counts per class; `?rows=true` returns the customer's own rows (R2);
`POST /v1/account/purge` deletes them all and records `hosting.purge` (R5).

## What is deliberately not in Phase 1

- Transparent interception, DNS-based classification, router/ARP integration (G3 open).
- SNI or certificate inspection of tunnelled TLS (R4; the proxy sees the `CONNECT` target only).
- Any OreCart field beyond the nine of the row schema (a later migration may add a column with a
  default; it may never drop, rename or alter one — `md_core::migrations` refuses such a migration).
- Tier 1 collection on customer-owned hardware (Phase 2; the same OreCart schema is intended to carry
  over, which is why `schema_version` is on every row).

Nothing in this interface carries the pseudonym, the mailbox id or any token; the OreCart is local to
the box and leaves it only as per-class aggregates (I8) or when the customer reads their own rows.
