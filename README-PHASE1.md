# MineDefender Phase 1 — build of 2026-11-12 (increments 1 and 2)

## What this is

The Phase 1 slice of MineDefender as ruled by **R47**: the Tier 0 hosted proxy (connection
metadata only, never TLS interception, with the Privacy Education surface) plus the
**privacy spine** of Layer-1 — the Anonymous Message Service (I14), the consent projection
(I15) and the audit-anchor sink (I10) — carried by the keyed mailbox exchange (I19), with the
shared inference service (I4, a simulator) and the telemetry sink (I8). Built by the delegate
on 2026-11-12 from `tmp/phase1_build/BRIEF.md`; design authority in order:
`docs/architecture/DECISIONS_LOG.md` (rulings `R<n>`), the stamped architecture document,
`docs/architecture/TOPOLOGY.md` (§3 contract kinds, §4 interfaces, §7 Phase 1 slice), then
the requirements.

**Build increment 2 (R116, `tmp/phase1_build2/BRIEF2.md`)** adds the identified side of the
hosting layer: a public **landing page** with the plans, **sign-up, payment and activation**,
a **logged-in customer UI with its own database** (`md-portal`, port 8000), a
Stripe-Checkout-shaped **payment simulator** (`md-payments-sim`, 8103), the **hosting
controller** that creates **one container per customer** after activation (`md-hosting`,
8104), and the **migration** of everything a hosted container gathered onto a LocalDefender
(export an encrypted bundle, import it into a fresh box whose audit chain continues from a
`restore` entry, then purge the hosted copy with an audited `hosting.purge`). Nothing is
gathered for a customer before login and activation.

**Build increment 3 (2026-11-18)** adds three things on top of increment 2: a **payment stub**
(`MD_PAYMENTS_MODE=stub`, test payments inside the portal, now the compose default; the
simulator service stays for `sim`), a **private site per customer** (a second container
`md-customer-<id>-site` running PocketBase hooks and htmx, reached at `/md/{handle}/` through
the portal and hosting relays; see "Private site per customer" below), and hosting hardening
(a capacity guard, clean-up of a failed provisioning, optional resource limits).

One Rust workspace; every service a container; a cucumber-rs acceptance suite that runs the
services in-process as simulators (R29, R30, R84).

## How to run

```sh
# the whole Phase 1 stack: mailbox, layer1, inference-sim, the staff box localdefender-a,
# a fresh box localdefender-box awaiting a migration bundle, payments-sim (idle unless
# MD_PAYMENTS_MODE=sim), site-image (build-only: builds the customer-site image and exits 0),
# hosting, portal. The default payment mode is `stub`: test payments inside the portal.
docker compose up --build -d
MD_PAYMENTS_MODE=sim docker compose up --build -d   # the payment simulator instead

# the customer journey end to end (sign-up → pay → activate → proxy → migrate → purge)
scripts/demo.sh

# the staff box end to end (default-deny → notice → enable → permitted → projection)
scripts/smoke.sh

# the REAL customer-site image against contracts/site/README.md (needs Docker; builds the
# site, box and mailbox images, runs a throwaway network; cleans up after itself)
scripts/site-test.sh            # or --no-build to use existing images

# the test suite (unit tests per crate + the cucumber acceptance suite in md-acceptance)
cargo test --workspace

# the same stack natively, no Docker (hosting with a FAKE runtime: no real customer containers)
cargo build --release --workspace
scripts/run-native.sh start   # … scripts/smoke.sh; open http://localhost:8000 …
scripts/run-native.sh stop
# native mode: payments `stub` (the simulator binary is optional), no private site
# (MD_SITE_ENABLED=false: the fake runtime cannot run the site image)
```

### Verification gate

`scripts/verify.sh` is the single gate for any change. It runs, stopping at the first failure:
`cargo build --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`
(SKIPPED if clippy is not installed), `cargo test --workspace --locked` (includes the acceptance
suite), `node backend/site/test/run.js` (SKIPPED without node) and `docker compose config --quiet`.
The log goes to `tmp/verify/<UTC timestamp>.log` and the verdict (status PASS|FAIL, failed step,
exit code, per-step status and seconds, start/end, commit or `no-commit`) to
`tmp/verify/latest.json`. It exits non-zero on FAIL. It needs a committed `Cargo.lock`
(`--locked`); no sudo, nothing is written outside the repository.

What the browser can see once the stack is up:

| URL | what |
|---|---|
| `http://localhost:8000` | the landing page: hero, the three plans with "Choose", Log in / Sign up. Sign-up is `open` in the dev compose (Q117); the invite codes `alpha-invite-1`, `alpha-invite-2` are seeded for trying `invited` mode |
| `http://localhost:8000/signup`, `/login`, `/plans` | sign-up (email, password ≥ 12 chars, invite code when invited), login, the plans |
| `http://localhost:8103/checkout/<id>` | (mode `sim`) the payment **SIMULATOR**'s page the portal sends the browser to ("MineDefender payments SIMULATOR — no money moves": amount, plan, *Pay (simulated)*, *Cancel*) |
| `http://localhost:8000/pay/test/<id>` | (mode `stub`, the compose default) the portal's own **test-payment page**: "This is a test payment. No money moves and no card is needed.", the plan and amount, *Pay (test)*, *Cancel*; the pages that lead to it carry "Test payments are on: no money moves." Only the customer it was made for can open it |
| `http://localhost:8000/md/<handle>/` | the customer's **private site** (after activation; `<handle>` is the proxy username): switchboard, notices, activity with undo, tracker, devices, preferences, and what is and is not recorded. A login lands here when hosting reports a site; the owner only; the dashboard `/app` still works |
| `http://localhost:8000/activate`, `/onboarding`, `/app`, `/account`, `/admin` | activation (the proxy settings, password shown once), the three onboarding steps, the dashboard (switchboard, notices, activity with undo, tracker view, lessons, ask), the account (plan, container, upgrade, migration), the admin tables (seed admin `admin@example.test` / the dev password in the compose file) |
| `http://localhost:8080` (bearer), `http://localhost:8081` (bearer) | the management APIs of `localdefender-a` and `localdefender-box` |

`scripts/smoke.sh` walks `localdefender-a` through default-deny → notice → enable → permitted,
checks the OreCart summary and the audit chain, and waits for the switch change to appear in
Layer-1's consent projection. `scripts/demo.sh` walks the whole customer journey (next
section). `scripts/site-test.sh` checks the real site image on its own. Both print `PASS`/`FAIL` per step and exit non-zero on any failure; hosts, ports and
tokens are environment variables with the compose dev defaults; `TARGET_URL` (default
`http://example.com/`) is the plain-HTTP page fetched through the proxy.

The Docker daemon was not reachable from the build sandbox; the compose file was validated
with `docker compose config` (parses without a daemon) and by review, and the stack was run
natively (`scripts/run-native.sh`, hosting with the fake runtime) to prove the
portal ↔ payments-sim ↔ hosting wiring over real HTTP. See "Troubleshooting" for what the
Docker run on the operator's machine needs.

## The customer journey (`scripts/demo.sh`)

What a new customer does, as the script does it with curl and a cookie jar — each line is
one `PASS`/`FAIL` step and the script prints the pages' key facts as it goes:

1. every service is healthy (`/healthz` of all eight containers);
2. the landing page shows the three plans with their placeholder prices (Q118);
3. **sign-up** (`POST /signup`: email `demo-<epoch>@example.test`, a strong password, the
   invite code — ignored in `open` mode — and plan 0) → 303 to the checkout;
4. **log in** (`POST /login`) and read the per-session CSRF token from `/account` (every
   portal POST carries the `csrf` form field);
5. **checkout plan 0** (`GET /checkout/0` shows the confirmation page; its CSRF'd
   `POST /checkout/0` → 303 to the simulator) → the simulator's page →
   **pay** (`POST /checkout/{id}/pay`: the simulator delivers the HMAC-SHA3-256-signed
   webhook to the portal, then 303s back) → **return** (`GET /checkout/return?session_id=`
   finds the session paid; idempotent with the webhook) → 303 `/activate`;
6. **activate** (`GET /activate` shows the confirmation page; its CSRF'd `POST /activate`):
   the portal calls hosting `POST /v1/customers` — *now* the
   container `md-customer-<id>` is created with its own volume and the proxy settings are
   shown once, password included (A-14); the script reads them from
   `GET /api/me/container?reveal=true`;
7. the container becomes **healthy** (hosting polls Docker's health);
8. a request through the hosted proxy **without credentials → 407** (A-14);
9. **with credentials → 403**: default deny (R8); the box raises a notice for the class (R41);
10. the dashboard announces the class with its enable actions (R40, R41);
11. **enable egress and capture** from the dashboard (`POST /app/switch/{class}` twice →
    hosting relays `PUT /v1/switchboard/{class}` to the box);
12. the same request → **200**;
13. the dashboard lists the class in the switchboard with both switches on;
14. **upgrade**: checkout plan 1 (LocalDefender) → pay → return;
15. the account now offers "Migrate my data to my LocalDefender";
16. **export** (`POST /account/migrate/export`, `Accept: application/json`): the encrypted
    bundle (AES-256-GCM) and the **migration key shown once** (A-15); the script saves both
    under `tmp/demo/` with mode 0600 (hosting and the portal store neither);
17. `localdefender-box`, the fresh LocalDefender, reports `awaiting_import: true`;
18. **import** (`POST http://localhost:8081/v1/account/import {migration_key, bundle}` with
    the box's management token): the chain continues from a `restore` entry (R81);
19. `GET /v1/audit/verify` ok and the last event is `restore`; the box's switchboard carries
    the same switches;
20. **confirm** (`POST /account/migrate/confirm`): hosting calls the box's
    `POST /v1/account/purge` (audited `hosting.purge`, R5) and removes container and volume;
21. hosting reports the customer `purged`; the portal has no live container any more;
22. the account shows the hosted subscription `migrated` and the container `purged`.

Increment 3 changes the demo in two places. In payment mode `stub` (detected from the banner on
`/plans`, or `PAYMENTS_MODE=stub|sim`) step 5 pays on `/pay/test/{id}` (`POST …/pay` with the
`csrf` scraped from that page) and step 1 does not need `payments-sim`. And after step 13 the
script walks the private site (steps 13b–13h): hosting reports both containers healthy (7b), a
fresh login lands on `/md/{handle}/`, the root page carries the session's token in its
`md-csrf` meta, a PUT without `X-CSRF-Token` is 403, a PUT with it switches egress off (the
proxy then refuses) and on (the proxy permits), a handle that is not the customer's is 404, and
`GET /account/data/site.json` is 200. If hosting reports no site (`MD_SITE_ENABLED=false`, native
mode) those steps print `SKIP`.

To run the demo a second time, reset the fresh box first (its data dir is no longer empty):
`docker compose rm -sfv localdefender-box && docker volume rm minedefender-phase1_localdefender-box-data && docker compose up -d localdefender-box`.

## Service map

| service (container) | crate / binary | ports (host:container) | environment (`MD_*`) |
|---|---|---|---|
| `mailbox` — I19 mailbox exchange | `md-mailbox` | 8100:8100 | `MD_BIND` (`0.0.0.0:8100`), `MD_DATA_DIR` (`/data`), `MD_SETUP_CODES` (`alpha-code-a,alpha-code-b`, hand-issued codes for staff boxes), `MD_LAYER1_TOKEN`, `MD_ADMIN_TOKEN` (bearer of `POST /v1/admin/setup-codes`, used by `hosting` to allocate one setup code per customer container, R116; empty = closed), `MD_TOKEN_TTL_SECS` (3600), `MD_TOKEN_GRACE_SECS` (60) |
| `layer1` — I14 AMS + I15 consent projection + I10 anchor sink + I8 metrics sink | `md-layer1` | 8101:8101 | `MD_BIND` (`0.0.0.0:8101`), `MD_DATA_DIR` (`/data`), `MD_MAILBOX_URL` (`http://mailbox:8100`), `MD_LAYER1_TOKEN`, `MD_LAYER2_TOKEN`, `MD_LAYER1_KEYS_PATH` (`/data/layer1_keys.json`, shared volume with the mailbox), `MD_POLL_INTERVAL_MS` (1000) |
| `inference-sim` — I4 canned OpenAI-compatible completions | `md-inference-sim` | 8102:8102 | `MD_BIND` (`0.0.0.0:8102`) |
| `localdefender-a` — the staff dogfood box (R114); building it also tags `minedefender/md-localdefender:phase1`, the customer-container image | `md-localdefender` | 13128:3128 (proxy), 8080:8080 (management) | `MD_PROXY_BIND` (`0.0.0.0:3128`), `MD_MGMT_BIND` (`0.0.0.0:8080`), `MD_MGMT_TOKEN`, `MD_MGMT_ALLOWED_CIDRS` (`10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8`), `MD_DATA_DIR` (`/data`), `MD_MAILBOX_URL`, `MD_SETUP_CODE` (`alpha-code-a`), `MD_INFERENCE_URL` (`http://inference-sim:8102`), `MD_EGRESS_DEFAULT` (`deny`), `MD_CATALOGUE_PATH` (`/app/assets/catalogue.json`), `MD_LESSONS_PATH` (`/app/assets/lessons.json`, the static lessons; unset = the copy embedded in the crate), `MD_ANCHOR_EVERY_EVENTS` (100), `MD_ANCHOR_MAX_INTERVAL_SECS` (900), `MD_LOCAL_ANCHOR_PATH` (`/data/local-anchors.jsonl`), `MD_TELEMETRY_INTERVAL_SECS` (60), `MD_TOKEN_ROTATE_SECS` (1800), `MD_RETRY_INTERVAL_MS` (1000, cadence of the outbox / anchor / setup retry loops), `MD_SQLITE_SYNCHRONOUS` (`normal`; `off` for test fixtures, `full` to fsync every commit), `MD_PROXY_AUTH` (optional `username:password`; when set every proxy request needs `Proxy-Authorization: Basic`, else 407 and nothing recorded — A-14, R116; unset on the staff box), `MD_AWAIT_IMPORT` (`false`; `true` with no `MD_SETUP_CODE` boots a fresh box without an identity that waits for `POST /v1/account/import` — R81, R116) |
| `localdefender-box` — the customer's new LocalDefender, awaiting the migration bundle (R81) | `md-localdefender` | 13129:3128, 8081:8080 | as A but `MD_AWAIT_IMPORT=true`, **no** `MD_SETUP_CODE`, its own `MD_MGMT_TOKEN` (`dev-mgmt-token-box-change-me`) and volume. Serves `/healthz`, `/v1/identity` (`{pseudonym: null, mailbox_id: null, awaiting_import: true}`) and `POST /v1/account/import`; the proxy answers 503 until imported |
| `site-image` — **build-only**: builds and tags `minedefender/md-site:phase1`, the customer-site image, then exits 0 (no port, no healthcheck, `restart: "no"`); `hosting` waits for `service_completed_successfully` | Dockerfile target `site` (PocketBase + `backend/site/` hooks + htmx) | none | none (entrypoint `/bin/true`) |
| `payments-sim` — Stripe-Checkout-shaped payment **simulator** (A-11); needed only with `MD_PAYMENTS_MODE=sim`, idle otherwise | `md-payments-sim` | 8103:8103 | `MD_BIND` (`0.0.0.0:8103`), `MD_PUBLIC_URL` (`http://localhost:8103`, what the browser uses), `MD_PORTAL_WEBHOOK_URL` (`http://portal:8000/webhooks/payments`), `MD_PAYMENTS_WEBHOOK_SECRET` (HMAC-SHA3-256 key shared with the portal), `MD_API_KEY` (bearer of `/v1/*`; empty = closed). In-memory sessions; no volume |
| `hosting` — the hosting controller: one container per Tier 0 customer (TOPOLOGY §1) | `md-hosting` | 8104:8104 | `MD_BIND` (`0.0.0.0:8104`), `MD_DATA_DIR` (`/data`, `hosting.db`), `MD_HOSTING_TOKEN` (bearer the portal presents; empty = closed), `MD_MAILBOX_URL`, `MD_MAILBOX_ADMIN_TOKEN` (= the mailbox's `MD_ADMIN_TOKEN`), `MD_DOCKER_SOCKET` (`/var/run/docker.sock`), `MD_RUNTIME` (`docker` \| `fake`), `MD_LOCALDEFENDER_IMAGE` (`minedefender/md-localdefender:phase1`), `MD_NETWORK` (`minedefender-phase1_default`), `MD_PUBLIC_HOST` (`localhost`, what customers put in their proxy settings), `MD_PROXY_PORT_RANGE` (`20000-20099` in compose; default `20000-20999`), `MD_INFERENCE_URL`, `MD_CONTAINER_ENV_EXTRA` (optional `K=V,K=V`), `MD_SITE_ENABLED` (`true`: create each customer's site container; `false`: one container, as before), `MD_SITE_IMAGE` (`minedefender/md-site:phase1`), optional `MD_MAX_CUSTOMERS` / `MD_WARN_CUSTOMERS` (409 `at_capacity` at the maximum; warning at 80 % by default; `GET /v1/capacity`), optional `MD_CUSTOMER_MEMORY_MB` / `MD_CUSTOMER_CPUS` (box) and `MD_SITE_MEMORY_MB` / `MD_SITE_CPUS` (site). Runs as `root` for the socket (comment in the compose file) |
| `portal` — landing page, sign-up, payment, activation, customer UI (R116) | `md-portal` | 8000:8000 | `MD_BIND` (`0.0.0.0:8000`), `MD_DATA_DIR` (`/data`, `portal.db`), `MD_PUBLIC_URL` (`http://localhost:8000`), `MD_SIGNUP_MODE` (`invited` by default — A-13; `open` in the dev compose only, Q117), `MD_INVITE_CODES` (`alpha-invite-1,alpha-invite-2`, one-time seed codes), `MD_ADMIN_EMAIL` / `MD_ADMIN_PASSWORD` (seed admin), `MD_HOSTING_URL` (`http://hosting:8104`), `MD_HOSTING_TOKEN`, `MD_PAYMENTS_MODE` (`sim` in the portal itself; **`stub` in the compose file**: test payments inside the portal, `MD_PUBLIC_URL` must then be the browser-facing URL), `MD_PAYMENTS_URL` (`http://payments-sim:8103`), `MD_PAYMENTS_API_KEY`, `MD_PAYMENTS_WEBHOOK_SECRET` (these three only in `sim`), `MD_COOKIE_SECURE` (`false` on plain http) |
| `md-customer-<id>-site` — the customer's **private site**, a second container created by `hosting` with the box (**not** in the compose file; image `minedefender/md-site:phase1`) | PocketBase + hooks + htmx (`backend/site/`) | none published; 8090 on the compose network only | set by hosting: `MD_BOX_URL` (`http://md-customer-<id>:8080`), `MD_MGMT_TOKEN` (the box's), `MD_SITE_TOKEN` (32 random bytes, hosting only); volume `md-customer-<id>-site-data` at `/pb_data`; runs as uid 10001 |
| `md-customer-<id>` — a customer's hosted container, created by `hosting` after activation (**not** in the compose file) | `md-localdefender` | `2000x`:3128 (one host port per customer from `MD_PROXY_PORT_RANGE`); management reachable only inside the network | set by hosting: `MD_SETUP_CODE` (allocated at the mailbox), `MD_MAILBOX_URL`, `MD_INFERENCE_URL`, `MD_MGMT_TOKEN` (32 random bytes), `MD_PROXY_AUTH=md-<8 hex>:<24 random bytes>` (A-14), `MD_EGRESS_DEFAULT=deny`, `MD_CATALOGUE_PATH`, `MD_LESSONS_PATH`, `MD_MGMT_ALLOWED_CIDRS`, `MD_DATA_DIR=/data` on volume `md-customer-<id>-data`, plus `MD_CONTAINER_ENV_EXTRA` |

Deviation from the first brief's `3128:3128` / `3129:3128`: the host side of the proxy ports is
13128 (A) and 13129 (the box) because 3128 is often already taken on a host by a system proxy
(it was on the build host); inside the containers the proxy still listens on 3128, and
`scripts/smoke.sh` / `scripts/run-native.sh` default to 13128. Build increment 2 replaces the
second staff box `localdefender-b` with `localdefender-box` (same host ports, no setup code,
awaiting import): customers' containers are created by `hosting`, not listed by hand.

I19 token recovery (R67, R68): besides `setup` and `rotate`, the mailbox offers
`POST /v1/mailboxes/{mailbox_id}/reauth` (no bearer). A box whose token has expired — a host
reboot or a mailbox outage longer than `MD_TOKEN_TTL_SECS` — signs a fresh nonce with its
registered ML-DSA-65 key; the mailbox checks the signature, the nonce (single use) and the
timestamp (±120 s), supersedes every live token and issues a new one. The box does this on its
own whenever a drop or a rotation answers 401 and records `token.rotated` with
`reason: "reauth"`.

Every service answers `GET /healthz` → `{"status":"ok","service":"<name>","version":"<crate version>"}`.
"One container per Tier 0 customer" (TOPOLOGY §1, hosting) is now literal: `hosting` creates
`md-customer-<id>` with its own volume when a customer activates plan 0, and removes both
after the migration is confirmed. Every secret in `docker-compose.yml` is a dev value
(`${VAR:-dev-…-change-me}`) and is marked as such.

Who talks to whom (R24): the browser talks only to the portal (and to the payment simulator's
page in `sim` mode); for the private site the portal relays `/md/{handle}/…` to hosting's
`/v1/customers/{id}/site/…`, which relays to the customer's site container, which calls that
customer's own box — the browser never holds a site or management token, and hosting never
reads identity, inbox or account paths (**this relay is a proposed amendment to the reading of
R24, awaiting the operator's ruling**: `docs/architecture/*_proposed_amendment_r24_customer_site_relay.md`); the portal talks to hosting (bearer `MD_HOSTING_TOKEN`) and to the payment processor;
hosting talks to the mailbox's admin endpoint, to Docker, and to each box's management API
(`http://md-customer-<id>:8080`, inside the box's LAN CIDRs) with the box's token; the portal
database holds no proxy password, management token, pseudonym or mailbox id; hosting's
database holds the account→container mapping and the box tokens, never a box's data.

Workspace layout: `crates/md-core` (envelope, PQ crypto incl. `pq::seal_symmetric`, canonical
JSON, schema validation, audit chain C02, OreCart C01, consent types), `crates/md-mailbox`,
`crates/md-layer1`, `crates/md-localdefender`, `crates/md-inference-sim`, `crates/md-portal`,
`crates/md-payments-sim`, `crates/md-hosting`, `crates/md-acceptance`; `backend/site/` (the
customer-site image: hooks, migrations, htmx page, node unit tests); `contracts/I<n>/` per
TOPOLOGY §3 kinds plus `contracts/hosting/` (the hosting-layer internal API; not an I-number),
`contracts/portal/` and `contracts/site/` (the customer-site contract, normative, and its
OpenAPI transcription);
`features/{device,layer1,cross-tier,hosting}/*.feature` (see `features/README.md`);
`docker/Dockerfile` (multi-stage, seven runtime targets); `scripts/smoke.sh`,
`scripts/demo.sh`, `scripts/run-native.sh`, `scripts/site-test.sh`.

## Ruling → component map

| ruling | what it rules | where it lives in Phase 1 |
|---|---|---|
| R1 | Tier 0 collects and educates, never sells | `md-localdefender` switchboard: `refine_and_sell` pinned false (PUT true → 422); lesson 5; the portal's dashboard shows it pinned |
| R2 | the customer owns the data and chooses what to collect | `GET /v1/orecart/summary?rows=true` returns the customer's own rows; per-class switches; the migration moves everything onto the customer's own box |
| R4 | no TLS interception; metadata only | `md-localdefender` proxy: CONNECT splice, no SNI parsing, no body/path/header stored; lesson 4; the landing page says so |
| R5 | warrant distinction conveyed by education; `hosting.purge` | `assets/lessons.json` lesson 1 (`counsel_review: pending`); `POST /v1/account/purge` → `hosting.purge` event; `POST /account/migrate/confirm` → hosting `POST /v1/customers/{id}/purge` → box purge first, then container and volume |
| R7 | consent per connection class; three independent switches | `md-localdefender` switchboard `{egress, capture, refine_and_sell}`; `consent.update` carries them (I15); dashboard toggles `POST /app/switch/{class}` |
| R8 | default-deny egress; approve each class once | `MD_EGRESS_DEFAULT=deny`; 403 + `egress.refused` event until `egress` is on |
| R10 | revocation is per stage and reaches the cloud | turning a switch off is a `switch.changed` event and a `consent.update` to Layer-1 |
| R21 | Tier 0 = connection metadata only; education shows what a tracker sees | `ConnectionMetadata` row (host, port, bytes, timing, class); `GET /v1/education/tracker-view`; lessons 2–3 |
| R24 | AMS is the pseudonymisation boundary; Layer-2 never sees the mapping | `md-layer1` `transactions` table; `/v2/transactions` never contains `mailbox_id` or `pseudonym`; telemetry carries a privacy class; the identified side (portal, hosting) never sees a pseudonym or mailbox id |
| R25 | the box is the consent source of truth; Layer-1 holds a projection | `md-layer1` `consent_projection`; applies only a greater `consent_seq`; the import keeps `consent_seq` |
| R26 (stand-in) | the migration bundle's key | A-15: a random 256-bit key shown once on the export page; the fob is Tier 1 |
| R27 | every scheme quantum-resistant | `md-core::pq`: ML-DSA-65 signatures, ML-KEM-768 + AES-256-GCM sealing, SHA3-256; HMAC-SHA3-256 on the payment webhook |
| R29, R30, R84 | contracts, simulators, cucumber-rs acceptance | `contracts/I<n>/`, `contracts/hosting/`, in-process simulators, `md-acceptance` over `features/` |
| R36 | card first, through a processor | A-11: `md-portal` `Processor` adapter with `SimProcessor` → `md-payments-sim` (Stripe-Checkout-shaped: session, hosted page, signed webhook, retrieve); no real keys, no card data |
| R40, R41 | a switch per new connection, easy to find; off by default; notice carries enable; undo | `GET /v1/notices` with actions, `POST /v1/notices/{id}/{action}`, `GET /v1/activity`, `POST /v1/activity/{seq}/undo` (appends `undo`, never deletes); the dashboard renders all of them |
| R43 | only counts per class leave the box | `telemetry.feed` privacy classes; Layer-1 refuses a feed carrying `per-device-local-only` |
| R46 | audit-chain head anchored to the app and to the cloud, by growth and bounded interval | `md-localdefender` audit chain + anchoring task; `anchor.record` to Layer-1 (I10); local anchor file when unreachable; `GET /v1/audit/head` stands in for the app target |
| R47 | Phase 1 = Tier 0 proxy + privacy spine (+ accounts and billing, R116) | this workspace |
| R48 | privacy by design, by default | all defaults off; nothing collected until a switch is set; no container before activation; the spine before any product |
| R63, R114 | customer sign-up stays disabled until counsel's review | A-13: `MD_SIGNUP_MODE=invited` by default (invite codes, one-time); `open` only in the dev compose (Q117); the landing page's footer says so |
| R67, R68 | keyed mailboxes, PQ tokens rotated; keys provisioned at manufacture | `md-mailbox` setup/rotate/drop/pickup/ack with TTL + grace; one-time setup codes stand in for pressed keys; `hosting` allocates one per customer container via `POST /v1/admin/setup-codes` |
| R70 | MDSS maintains the class catalogue | `assets/catalogue.json` static stand-in |
| R81 | a restored box continues the same audit chain from a `restore` entry | `POST /v1/account/export` → `bundle.exported` + the encrypted I11 bundle (`contracts/I11/`); `POST /v1/account/import` on a fresh box (`MD_AWAIT_IMPORT=true`) verifies the chain and appends `restore`; `GET /v1/identity` reports `awaiting_import`; `scripts/demo.sh` steps 16–19 |
| R85 | management API OpenAPI-defined, LAN-only, authenticated | `md-localdefender` management API on `MD_MGMT_BIND`, bearer `MD_MGMT_TOKEN`, `MD_MGMT_ALLOWED_CIDRS` → 403 outside; hosting relays from inside the network |
| R116 | landing page, sign-up, payment, activation; a customer UI with its own database; nothing gathered before activation; one container per customer, migratable; the hosted proxy needs per-customer credentials | `md-portal` (`/`, `/signup`, `/login`, `/checkout/{plan}`, `/checkout/return`, `POST /webhooks/payments`, `/activate`, `/onboarding`, `/app`, `/account`, `/account/migrate/{export,confirm}`, `/admin`, `GET /api/me/container`; `portal.db`); `md-payments-sim`; `md-hosting` (`POST /v1/customers` creates `md-customer-<id>` + volume, `GET /v1/customers/{id}[?reveal=true]`, `ANY …/mgmt/{*path}`, `POST …/export`, `POST …/purge`; `hosting.db`); `md-mailbox` `POST /v1/admin/setup-codes` (`MD_ADMIN_TOKEN`); `md-localdefender` `MD_PROXY_AUTH` → 407 `Proxy-Authenticate: Basic realm="MineDefender"` (A-14), export/import (A-15) |
| R105 | `mailbox_id` only ever in Layer-1; per-transaction lookup, fresh `customer_id` per sale | `md-layer1` `transactions(transaction_id, customer_id UNIQUE, mailbox_id, …)` |
| R106 | Layer-1 routes replies through the lookup tables | `POST /v2/transactions/{customer_id}/reply` → sealed, signed `service.reply` into the box's mailbox |

## Private site per customer

**What it is.** Every activated customer gets, beside their box, a second container
`md-customer-<id>-site` (PocketBase v0.40.6 pinned with checksums, JavaScript hooks, one htmx
page, vendored htmx). It stores only the customer's preferences and device names; every switch
change, notice action and undo is passed to the box, which still enforces default deny and
writes the audit chain. The customer opens it at `http://localhost:8000/md/<handle>/` — the
portal's relay checks that they own the handle, requires `X-CSRF-Token` on every write and adds
the CSP and three more security headers; hosting's relay applies a strict allowlist and the site
token. Contract: `contracts/site/README.md` (normative) and its transcription
`contracts/site/openapi.yaml`. The wording of the site is fixed text in the image, not portal
content slots. What stays on the portal: sign-up, payment, activation, account, data downloads
(`/account/data/site.json`), the dashboard `/app`, the order and transfer pages.

**What has been verified.**
- Rust: `md-portal` and `md-hosting` unit tests; the acceptance suite (`features/hosting/
  private_site.feature`, `payment_stub.feature`) with an **in-process stand-in** for the site
  container that implements contract sections 3 and 4 and calls the customer's real in-process
  box. That proves the relay chain (login lands on the site, owner-only, CSRF, allowlist, a
  switch changed through the site reaches the box, opens the proxy and appears in the box's
  verifying audit chain; purge removes the site; a failed site creation leaves nothing; the
  capacity guard refuses with 409).
- The site's hooks: 57 node unit tests with a fake box and store (`node backend/site/test/run.js`).

**What has NOT been verified.**
- **The real image has never been built or run** by the people who wrote it: the pinned
  PocketBase download and checksum, the hooks under PocketBase's JavaScript engine (goja), the
  routes, `routerUse` auth, the migration, the Docker HEALTHCHECK. `scripts/site-test.sh`
  turns the manual section of `backend/site/README.md` into a script for the operator; it has
  not been run either.
- The compose changes (`site-image`, `depends_on`, `required: false`) parse
  (`docker compose config --quiet`) but no stack was started.
- No real browser has loaded the page: htmx behaviour, the CSP in practice, `site.js`.
- The proposed amendment to R24 is not a ruling.

## Assumptions recorded for the operator (from the briefs; do not re-decide them)

A-1 Scope follows R47 (hosted Tier 0 + spine) because it is the ruled scope; the ARB's RQ1 (box-first) is unruled. A-2 Rust is the stack (R84 cucumber-rs, rde is Rust); G11 is open. A-3 Docker/compose stands in for the LXC host (C24) at the operator's instruction of 2026-11-12. A-4 one-time setup codes stand in for factory-pressed keys (R68) and the setup protocol (Q105). A-5 a static catalogue stands in for MDSS (R70). A-6 ML-DSA-65/ML-KEM-768/SHA3-256 stand in for the Q88 study. A-7 bearer tokens on LAN CIDRs stand in for Q90. A-8 the collection path is an explicit CONNECT proxy (G3 open). A-9 no LLM agent; I4 is a simulator (Q112 open).

Stand-ins recorded in R116 (build increment 2), verbatim from `tmp/phase1_build2/BRIEF2.md`:
A-10 the portal is Rust + htmx + SQLite (the operator's "e.g. htmx + pocketbase" is an example of shape); A-11 payments go through a processor adapter with a simulated, Stripe-Checkout-shaped processor (R36 card first; no real keys here); A-12 plans and prices are placeholders marked as such (Q118); A-13 sign-up mode `invited` by default (R63, R114), `open` only in the dev compose file (Q117); A-14 the hosted proxy needs per-customer credentials (Proxy-Authorization Basic) because it is reachable from the internet; A-15 the migration bundle is encrypted with a random 256-bit key shown once to the customer (R26 stand-in; the fob is Tier 1).

Open questions raised by R116 (both **OPEN** in `DECISIONS_LOG.md`): **Q117** — sign-up
before counsel's review: R116 orders a public landing page with sign-up, payment and
activation while R63, R114, REQ-PRD-08 and REQ-PRD-19 keep customer sign-up disabled until
counsel's full review; the reference build gates the flow with a sign-up mode (`invited` by
default, `open` only in the development compose file); is a built-but-gated public sign-up
acceptable, and what must counsel see before the mode is opened. **Q118** — plans and
prices: R116 names plan 0 (hosted) and plan 1 (LocalDefender) "etc."; prices, billing period,
trial, the one-time price of the box, taxes, refunds and the processor are not stated; the
build seeds placeholder plans (0 Hosted 9.00 USD/month, 1 LocalDefender 249.00 USD once,
2 LocalDefender Plus 399.00 USD once), every one rendered with "placeholder price (Q118)".

Further build-level stand-ins named in the briefs: Layer-1's keypair is generated at first
start into `$MD_DATA_DIR/layer1_keys.json` on the volume the mailbox and layer1 share (key
custody, R68); the customer-app anchor target of I10 (Phase 2, I20) is served as
`GET /v1/audit/head`; the management API gains `GET /v1/identity` (`{ pseudonym, mailbox_id,
awaiting_import }`) because it is the customer's own box; no SNI parsing in Phase 1 (the
destination is the CONNECT target); a `per-device-local-only` metric never leaves the box;
the hosting controller's `GET /api/me/container` on the portal exists for the demo script
and htmx polling (session cookie; the password only with `?reveal=true`, audited).

## Troubleshooting the Docker run

- **Base images.** The builder is `rust:1-bookworm` and the runtime `debian:bookworm-slim`:
  the Docker daemon must reach Docker Hub. Behind a corporate proxy set it in Docker Desktop
  → Settings → Resources → Proxies (the daemon does not read the shell's `http_proxy`), or
  make sure the daemon has IPv4 connectivity (an IPv6-only path to `registry-1.docker.io`
  fails with a timeout at `FROM`). `docker compose build` then takes several minutes the first
  time (the dependency-cache layer); later builds reuse it.
- **A service is "unhealthy" right after a successful build** (`dependency failed to
  start: container minedefender-phase1-mailbox-1 is unhealthy`). Two known causes. (1) A
  proxy configured for Docker (Desktop → Resources → Proxies, or `proxies` in
  `~/.docker/config.json`) is injected into every container's environment; the healthcheck's
  `curl http://127.0.0.1:…` then dials a proxy that does not exist inside the container and
  fails every time. The compose file now sets `HTTP_PROXY`/`HTTPS_PROXY` empty and
  `NO_PROXY=*` in every service (explicit values win over the injection), the healthchecks
  pass `--noproxy "*"`, and every in-cluster client is built with `no_proxy()`; `hosting`
  gives the same variables to each customer container. (2) A slow disk: the healthcheck now
  allows 30 s before counting failures and 24 attempts at 5 s. To see what happened:
  `docker compose logs --tail 30 mailbox` and
  `docker inspect --format '{{json .State.Health.Log}}' minedefender-phase1-mailbox-1`.
- **The socket mount.** `hosting` needs `/var/run/docker.sock` (compose mounts it and runs
  the service as `root` because the socket is `root:docker`). On Docker Desktop the socket
  exists in the VM at that path; on a rootless or remote daemon set `MD_DOCKER_SOCKET` and
  the mount to the real socket. Without it `hosting` starts but every provision fails
  (`/activate` shows an error page; `docker compose logs hosting`).
- **Customer containers publish 20000–20099.** Each activation takes the lowest free host
  port in `MD_PROXY_PORT_RANGE`; the firewall must allow them where customers' devices are.
  They join `minedefender-phase1_default` and are not stopped by `docker compose down` —
  remove them (box, site container and both volumes per customer) with the two commands at the
  top of `docker-compose.yml`. The image they run
  is built by `localdefender-a`, so `hosting` waits for that service to be healthy.
- **The site image.** `site-image` builds `minedefender/md-site:phase1` from Dockerfile target
  `site`, which downloads PocketBase from github.com during the build (checksum-verified; a
  mismatch fails the build; the build needs BuildKit for `TARGETARCH`). `docker compose up`
  shows `site-image` as `Exited (0)`: that is its normal state. `hosting` does not start until
  it has completed. If a customer's site stays `starting` or the page says "Your private site is
  starting", run `scripts/site-test.sh` and `docker logs md-customer-<id>-site`; to run without
  sites set `MD_SITE_ENABLED=false` on `hosting` (logins then land on `/c/<handle>`).
- **Test payments.** In the default `stub` mode the payment simulator is idle; use
  `MD_PAYMENTS_MODE=sim` to exercise it. A redirect to `http://localhost:8000/pay/test/…` that
  does not open means `MD_PORTAL_PUBLIC_URL` is not the URL your browser uses.
- **Host ports.** 3128 is avoided on purpose (13128/13129); 8000, 8080, 8081, 8100–8104
  must be free. If `localhost` resolves to `::1` on the host, use `127.0.0.1` in `PORTAL_URL`
  and friends (the containers publish on all addresses).
- **`no_proxy` and proxied curls.** Testing a customer's proxy by hand needs the shell's
  `no_proxy`/`NO_PROXY` cleared, or curl bypasses `-x` for localhost:
  `env -u no_proxy -u NO_PROXY curl -x http://<user>:<pass>@localhost:<port> http://example.com/`.
- **Second demo run.** `localdefender-box` can be imported into once (409
  `already_initialised` afterwards): reset it as shown under "The customer journey".
- **Second sign-up with the same email** is refused (422 "already registered"); the demo
  uses `demo-<epoch>@example.test`. In `invited` mode each invite code is one-time.

## What is NOT in Phase 1

No marketplace, no refinery, no vaults, no PII, no Security Service (MDSS, detection,
pattern feeds), no Tier 1 device images, no Layer-2 business services, no LLM agent (I4 is a
canned simulator), no TLS termination of customer traffic at any tier, no remote management,
no household mode, no real payment processor (the processor is simulated, A-11; no card data
exists anywhere), no backups other than the I11 migration bundle. Interfaces I2, I3, I5, I6,
I7, I9, I12, I13, I16, I17, I18, I20, I21 and I22 exist only as declared skeletons
(`contracts/I<n>/README.md`: kind, direction, message shape, simulator, rulings, fields TBD);
I11 (the migration bundle) has its v1 since build increment 2 (R116). Tier 0 does not sell
(R1).

## Transport TLS vs. message security

Transport TLS between containers is a **deployment concern** (the compose network is the
stand-in for the host-internal network and is not encrypted here). It is not what the
privacy spine relies on: **every message** that crosses the mailbox is signed with
ML-DSA-65 and its payload sealed with ML-KEM-768 + AES-256-GCM at the application layer, so
no key exchange or signature anywhere in the system is classical (R27, REQ-SEC-04). The
algorithm choice is a Phase 1 stand-in pending the Q40/Q88 study (A-6); `md-core::pq` keeps
the scheme behind one module so it can be swapped. The portal's session cookie is `HttpOnly`,
`SameSite=Lax`, and `Secure` once `MD_COOKIE_SECURE=true` behind TLS; the hosted proxy's
per-customer credentials (A-14) travel as `Proxy-Authorization: Basic` and therefore also
want TLS or a trusted path in a deployment.
