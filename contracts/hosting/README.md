# hosting — the hosting-layer internal API (one container per Tier 0 customer)

**Status:** hosting-layer internal API; **not an I-number — the ARB numbers interfaces.** First
version built in the second Phase 1 increment (R116, 2026-11-12). Implemented by `md-hosting`
(port 8104); the only caller is `md-portal`. The browser never reaches it.

| | |
|---|---|
| contract kind (TOPOLOGY §3) | `openapi` (`openapi.yaml`) + `data-schema` (`hosting.db` `customers`, additive-only migrations) |
| direction | portal → hosting (HTTP, bearer `hostingToken` = `MD_HOSTING_TOKEN`); hosting → mailbox admin (`POST /v1/admin/setup-codes`, `MD_MAILBOX_ADMIN_TOKEN`); hosting → container runtime (Docker socket, A-3); hosting → each box's management API (`http://md-customer-<id>:8080`, bearer `MD_MGMT_TOKEN`, R85) |
| simulator for the far side | `md_hosting::FakeRuntime` (in-memory runtime whose status progresses `creating → running → healthy`), `md_hosting::FakeMailboxAdmin`, and an in-process fake box (an axum router) in the crate's tests |
| rulings | R116, R24, R5, R85 (A-7), A-14, A-4, A-15, R115/A-3 |
| layer (TOPOLOGY §1) | `hosting` — "MineDefender-operated host running one container per Tier 0 customer with the device software" |

## What it does

- **`POST /v1/customers` `{ customer_ref }` → 201** (R116: the container is created *now*, when
  the portal activates the subscription — nothing exists and nothing is gathered before). Allocates a
  one-time setup code at the mailbox (A-4), takes the lowest free port of `MD_PROXY_PORT_RANGE`,
  generates a 32-byte management token and the proxy credentials (`md-<8 hex>` / 24 bytes base64url,
  A-14), writes the row as `provisioning`, then creates and starts `md-customer-<id>` with its own
  volume `md-customer-<id>-data` at `/data` and `(proxy_port, 3128)` published. Idempotent: the same
  `customer_ref` returns the existing record with **200**, password included (it is the owner's);
  a purged reference is **409**.
- **`GET /v1/customers/{id}`** — status refreshed from the runtime; `?reveal=true` is the only way
  to read the proxy password again (the portal audits it).
- **`ANY /v1/customers/{id}/mgmt/{*path}`** — reverse proxy to the box's management API with the
  stored token added; method, query, JSON body, status and body pass through. The token is never in
  an answer. **Allowlist only** (R24; QA F1): the path is taken undecoded from the request target,
  percent-decoded once, split into segments (any remaining `%`, `\`, `?`, `#`, non-printable or
  non-ASCII byte, empty segment, `.` or `..` → 403) and matched exactly against `GET healthz`,
  `GET v1/switchboard`, `PUT v1/switchboard/{class}` (`^[a-z0-9._:-]{1,253}$`, no `..`),
  `GET v1/notices`, `POST v1/notices/{uuid}/{enable_egress|enable_capture}`, `GET v1/activity`,
  `POST v1/activity/{digits}/undo`, `GET v1/audit/{head|verify|events}`, `GET v1/orecart/summary`,
  `GET v1/education/{tracker-view|lessons}`, `POST v1/education/ask`; the target URL is rebuilt from
  the validated segments. Everything else — `v1/identity`, `v1/inbox`, `v1/account/*` and every
  dot-segment or encoded spelling (`v1/x/../identity`, `v1/./identity`, `v1/x/..%2Fidentity`,
  `v1/%2e%2e/identity`) — is 403 `not_relayed` and never reaches the box. Query strings only on the
  allowlisted GETs (≤ 512 bytes, no `..`). Every body is capped at 64 KiB (413).
- **Second container: the site** (`MD_SITE_ENABLED`, default `true` from the environment).
  `provision` also creates `md-customer-<id>-site` from `MD_SITE_IMAGE` on the same network, volume
  `md-customer-<id>-site-data` at `/pb_data`, **no published port**, env `MD_BOX_URL`
  (`http://md-customer-<id>:8080`), `MD_MGMT_TOKEN`, `MD_SITE_TOKEN` (32 random bytes, base64url, per
  customer, known to hosting only) and the box's proxy-neutralising variables. The status answer gains
  `"site": { "status": "starting|healthy|unhealthy|absent" }`. With `MD_SITE_ENABLED=false` hosting
  behaves as before (one container, the site relay answers `404 site_disabled`).
- **`ANY /v1/customers/{id}/site` and `…/site/{*path}`** — relay to the site with `X-MD-Site-Token`
  added. The allowlist of (method, path) pairs is `contracts/site/README.md` §4.1-§4.3, with the same
  normalisation as the management relay (`contracts/site/README.md` §6 is normative); anything else is
  403 `not_relayed` and the site is not called. Query only on allowlisted GETs (≤ 512 bytes). Request
  body ≤ 64 KiB (413); only `Content-Type` is forwarded; the answer is status, `Content-Type` and
  body (≤ 2 MiB, else 502 `site_response_too_large`), every other header dropped; 10 s timeout, no
  environment proxy, no redirects; unreachable → 502 `site_unavailable`. A customer without a site gets
  it created on the first relay (one at a time per customer).
- **`GET /v1/capacity`** — `{ customers, max, warn, state: ok|warn|full }`. With `MD_MAX_CUSTOMERS` set,
  a new customer at or above the maximum is **409 `at_capacity`** (nothing created, no setup code
  spent; an existing `customer_ref` is still answered 200); at or above `MD_WARN_CUSTOMERS`
  provisioning logs a warning (also when neither variable is set: the defaults are max = size of the port
  range, warn = 80 % of it). **When each refusal is returned:** `409 at_capacity` exactly when
  `MD_MAX_CUSTOMERS` is set and the number of non-purged customers is at or above it, checked before any
  setup code is allocated and again atomically with the row insert; `503 no_ports` when no proxy port of
  `MD_PROXY_PORT_RANGE` is free, which is the only limit when `MD_MAX_CUSTOMERS` is unset. In that default
  configuration `GET /v1/capacity` reports `state: "full"` at the same moment provisioning answers `503
  no_ports`. If `MD_MAX_CUSTOMERS` is set above the range size, `no_ports` still applies at port exhaustion.
- **Clean-up guarantee.** If `POST /v1/customers` fails after anything was created (box container or
  volume, site container or volume, the port, the store row), everything that call created is removed,
  the row is deleted, the port is free again and the original error is returned; a failing clean-up
  step is logged without secrets and never masks it. (Before this, a failed container creation left the
  row in `error`, holding its port and `customer_ref`, and removed no partial volume.)
- **`POST /v1/customers/{id}/export`** — the box's `POST /v1/account/export` answered unchanged
  (`{ bundle_id, migration_key, bundle: { alg, nonce, ct }, size_bytes }`, I11). Nothing stored,
  only sizes logged (A-15: the key is shown once by the portal and is never kept here).
- **`POST /v1/customers/{id}/purge`** — the box's own `POST /v1/account/purge` first (the audited
  `hosting.purge`, R5), then `stop_and_remove(remove_volume = true)` for the box and for the site,
  then `purged` with the
  password and token blanked and the port released. A failure leaves `purging` for a retry;
  idempotent once purged.
- **`GET /healthz`** — open.

Errors: `{ "error", "message" }`, the message without identifiers. Hard rule 4: no management
token, setup code or proxy password in a log or an error body.

## Store (`hosting.db`)

`customers(id PK uuid, customer_ref UNIQUE, status, container_name, volume_name, handle, proxy_port,
proxy_username, proxy_password, mgmt_token, setup_code_used, created_at, purged_at,
site_container_name, site_volume_name, site_token, site_status, site_handle)` — the last five (migration 2,
`ALTER TABLE … ADD COLUMN`, all nullable: `NULL` for a row without a site) — **the only
account→container mapping** (R24). It holds no pseudonym, no mailbox id, no setup code
(`setup_code_used` is a flag), no migration key and no bundle. Status words:
`provisioning | running | healthy | purging | purged | error`. Migrations are additive-only
(`md_core::migrations`).

## Runtime

```rust
trait ContainerRuntime: Send + Sync + 'static {
    fn create_and_start(&self, spec: ContainerSpec) -> BoxFuture<'_, Result<RuntimeHandle, RuntimeError>>;
    fn status(&self, handle: RuntimeHandle) -> BoxFuture<'_, Result<ContainerStatus, RuntimeError>>;
    fn stop_and_remove(&self, handle: RuntimeHandle, remove_volume: bool) -> BoxFuture<'_, Result<(), RuntimeError>>;
}
ContainerSpec { name, image, network, env: Vec<(String, String)>, volume_name, volume_mount: "/data", published: Vec<(host_port, container_port)>,
                memory_bytes: Option<u64>, nano_cpus: Option<u64>, internal_port: Option<u16> /* default 8080 */ }
RuntimeHandle { id, mgmt_base_url }      // Docker: id = container name, mgmt_base_url = http://<name>:<internal_port> (box 8080, site 8090)
ContainerStatus = creating | running | healthy | stopped | missing
```

`DockerRuntime` (bollard 0.21 over `MD_DOCKER_SOCKET`): `create_volume` (named, labelled
`minedefender.container=<name>`) → `create_container` (`HostConfig { binds, port_bindings,
network_mode, restart: unless-stopped }`) → `start_container`; `inspect_container` →
`State.Status` / `State.Health.Status` (the image's `HEALTHCHECK` on `/healthz`); `stop_container`
→ `remove_container` → the labelled volumes removed. It compiles here; the daemon is not reachable
in the build sandbox, so it is unverified at runtime. `FakeRuntime` is the in-memory stand-in
(`MD_RUNTIME=fake`).

## Environment

`MD_BIND` (`0.0.0.0:8104`), `MD_DATA_DIR` (`/data`), `MD_HOSTING_TOKEN`, `MD_MAILBOX_URL`,
`MD_MAILBOX_ADMIN_TOKEN`, `MD_DOCKER_SOCKET` (`/var/run/docker.sock`), `MD_LOCALDEFENDER_IMAGE`
(`minedefender/md-localdefender:phase1`), `MD_NETWORK` (`minedefender-phase1_default`),
`MD_PUBLIC_HOST` (`localhost`), `MD_PROXY_PORT_RANGE` (`20000-20999`), `MD_INFERENCE_URL`,
`MD_CONTAINER_ENV_EXTRA` (`K=V,K=V`), `MD_RUNTIME` (`docker` | `fake`).

Site, capacity and limits (all additive): `MD_SITE_ENABLED` (`true` | `false`, default `true`),
`MD_SITE_IMAGE` (`minedefender/md-site:phase1`), `MD_MAX_CUSTOMERS` (default: size of the port range;
the 409 guard applies when it is set explicitly), `MD_WARN_CUSTOMERS` (default: 80 % of the maximum,
rounded down), `MD_CUSTOMER_MEMORY_MB` / `MD_CUSTOMER_CPUS` (box) and `MD_SITE_MEMORY_MB` /
`MD_SITE_CPUS` (site), each unset = no limit. (In the Rust `Config::default()` `site_enabled` is
`false` so a caller built from defaults keeps the one-container behaviour; the binary reads the
environment, where the default is `true`.)

## Boundary (TOPOLOGY §2, R24)

The identified side of Phase 1 lives here and in the portal: accounts, billing and this mapping.
Layer-1 and the containers stay pseudonymous; the customer's pseudonym and mailbox id never enter
this service — not in the store, not in a log, not in a relayed response.
