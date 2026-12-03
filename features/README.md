# MineDefender Phase 1 — acceptance features

PO-style Gherkin, run by `md-acceptance` (cucumber-rs 0.23) with every service started
in-process as a simulator (R29, R30, R84). Every scenario is tagged with the ruling(s) it
proves (`@R<n>`); every security scenario is one half of a `@refuses` / `@permits` pair.
Interface tags (`@I<n>`) name the TOPOLOGY §4 contract the feature exercises. Fifteen
feature files: ten of increment 1, three of increment 2 (R116: the hosting layer) and two of
increment 3 (payment stub, private site per customer).

Steps are written so that one small step library covers every file: the same
"Given a running mailbox service", "When the box drops a valid envelope of type ... into
mailbox ...", "Then within 5 seconds ... on layer1 ..." wording is reused everywhere.

| file | feature tags | rulings proved (scenario tags) | what it proves |
|---|---|---|---|
| `device/proxy_metadata_only.feature` | `@device @I1 @R4 @R21` | R4, R21 | A CONNECT or absolute-form request through the proxy yields one row with host, port, bytes, timing and class only; a secret in the tunnel never lands in any db, log or education view (no TLS interception, metadata only). |
| `device/switchboard_and_consent.feature` | `@device @I15 @R7 @R8 @R40 @R41 @R48 @R1` | R8 (`@refuses`/`@permits`), R41/R48, R40/R41, R1 (`@refuses`), R7 (`@permits`) | Egress for a new class refused until enabled; nothing recorded while capture is off; the notice carries the enable action; undo restores the prior state with an `undo` event; `refine_and_sell` cannot be set at Tier 0. |
| `device/audit_chain_and_anchor.feature` | `@device @I10 @R46 @R10` | R46, R10 | The chain verifies hash by hash; the head is ML-DSA-65-signed; an anchor is sent after 3 events and after the bounded interval; a local anchor is written and later retried when the mailbox is down; revocation is itself a chain event pushed to the cloud. |
| `device/management_api_lan_only.feature` | `@device @I20 @R85` | R85 (`@refuses`/`@permits`) | A management call from a peer outside the configured LAN CIDRs is refused; a LAN peer with the token is permitted; no or wrong token refused; `/healthz` needs no token. |
| `layer1/mailbox_tokens_and_signatures.feature` | `@layer1 @I19 @R67 @R27` | R67 (`@refuses`/`@permits`), R27 (`@refuses`/`@permits`) | Expired, unknown and other-mailbox tokens refused; fresh and rotated tokens permitted with the grace period; an expired token recovered by a PQ re-authentication signed with the box key; envelopes with a foreign or broken ML-DSA-65 signature refused; idempotency, size bound and one-shot setup codes. |
| `layer1/consent_projection.feature` | `@layer1 @I15 @R25` | R25 (`@refuses`/`@permits`), R1 | A newer `consent_seq` is applied, an older or equal one is ignored; the projection never holds a `mailbox_id`. |
| `layer1/anchor_sink.feature` | `@layer1 @I10 @R46` | R46 (`@refuses`/`@permits`), R27 | Anchors with growing or equal `chain_length` are stored; a regressed `chain_length` or an unverifiable `head_signature` is refused. |
| `layer1/anonymous_message_service.feature` | `@layer1 @I14 @R24 @R105 @R106` | R24, R105, R106 (`@refuses`/`@permits`) | `/v2/transactions` never contains `mailbox_id` or `pseudonym`; `customer_id` is never the `mailbox_id`; two messages from one box get two `customer_id`s; a reply by `customer_id` reaches the box's mailbox through the lookup table; token separation between the Layer-2 and internal sides. |
| `layer1/telemetry_privacy_class.feature` | `@layer1 @I8 @R24 @R43` | R43/R24 (`@refuses`/`@permits`) | A feed carrying a `per-device-local-only` metric is refused as a whole; aggregate and per-class-count feeds are accepted; a metric without a privacy class or with a destination-host label fails the closed schema. |
| `cross-tier/box_to_layer1.feature` | `@cross-tier @I15 @I19 @R25 @R7 @R5` | R25, R7, R5, R10 | A switch change on the box shows in `/internal/consent/{pseudonym}` within 5 s; the purge sends all-off and records `hosting.purge`; a queued update is delivered once the mailbox returns. |
| `device/proxy_credentials.feature` (increment 2) | `@device @I1 @R116 @R41 @R4` | R116 (`@refuses`/`@permits`), R41, R4 | The hosted proxy (A-14) answers 407 with a Basic challenge to a CONNECT or absolute-form request without or with wrong credentials and records nothing (no OreCart row, no `egress.refused`, no notice; a stranger cannot make a class appear); the right credentials are permitted and recorded as metadata; neither the password nor its Basic encoding lands in any db or in the log. |
| `device/export_import_bundle.feature` (increment 2) | `@device @I11 @R81 @R26 @R6 @R24` | R26, R6, R24, R81 (`@refuses`/`@permits`), R25 | Export yields a sealed AES-256-GCM bundle whose bytes carry neither the pseudonym, the mailbox id nor a class name; import into a fresh awaiting-import box continues the chain from a `restore` entry (verified, exactly one event longer) with the same switchboard, pseudonym, mailbox id and OreCart rows; a wrong key and a tampered ciphertext are refused and the fresh box stays fresh (no identity, proxy 503); import into an initialised box is 409 `already_initialised`; the restored box's next switch change reaches the same mailbox with a higher `consent_seq`. |
| `hosting/customer_lifecycle.feature` (increment 2) | `@hosting @I19 @R116 @R63 @R5 @R81 @R24` | R63 (`@refuses`/`@permits`), R116, R41, R24, R7/R40 (`@permits`), R81, R5, R26 | Sign-up refused without an invite in invited mode and permitted with (the code is used up), open mode needs none; the landing page lists plans 0/1/2 as placeholders and says sign-up is invite-only; no container exists before activation (not after checkout, not after the paid webhook); checkout + simulated payment + return activate exactly once (a redelivered webhook is `already_active`, one payment row); activation creates exactly one in-process container with its own data directory and shows the proxy password once (never again, never in the portal db); two customers → two containers, directories, proxy ports, pseudonyms and mailbox ids; the dashboard toggle reaches the customer's own box and no other; no portal page, nor the hosting or portal database, carries the box's mailbox id or pseudonym; upgrade → export (key shown once, bundle sealed) → import into a fresh box (`restore` last, same switchboard and identity, rows moved) → confirm → the old container's last event is `hosting.purge`, its directory is gone, hosting shows `purged`, the portal shows `migrated`. |
| `hosting/payment_stub.feature` (increment 3) | `@hosting @R116 @R36 @A-11` | R116 (`@refuses`/`@permits`), R24 (`@refuses`) | `MD_PAYMENTS_MODE=sim`: `/pay/test/*` answers 404 (GET, pay, cancel) and no page carries the test banner; `stub`: the plans page shows "Test payments are on: no money moves.", checkout redirects to the portal's own `/pay/test/{id}` (64 hex), the page says it is a test and has no card field, Pay (test) returns to `/checkout/return` and the subscription becomes active with one payment row, the payments simulator never asked, no container until activation; Cancel leaves no active subscription, no payment and no container; another customer gets 404 for GET, pay and cancel of someone else's test payment, a stranger is sent to log in, and the owner's payment is still open |
| `hosting/private_site.feature` (increment 3) | `@hosting @I19 @R116 @R24 @R41 @R7` | R116, R24 (`@refuses`/`@permits`), R7/R40/R41/R10 (`@permits`), R1/R8 (`@refuses`), R5, R6 | After activation hosting reports a healthy `site` beside the box (a second container `md-customer-<id>-site`), login lands on `/md/{handle}/`; the root page carries the session's CSRF token in the `md-csrf` meta (no placeholder, no inline script), the portal's four security headers and no cookie, and no site or management token appears in any answer or in the portal database; another customer's handle is 404 and a stranger is sent to log in; a write without or with a wrong `X-CSRF-Token` is 403 and nothing reaches the box or the site stand-in; **a switch enabled through `PUT /md/{handle}/api/md/switchboard/{class}` reaches the customer's own box only, lets the class out through the customer's proxy (real CONNECT 403 → 200) and appears as a `switch.changed` event in the box's audit chain, which still verifies**; `refine_and_sell` is 422 `not_available_on_hosted` without touching the box; `/_/`, `/api/collections/…`, a wrong method and the dot-segment spellings (`%2e%2e`, `../`, sent as raw request targets) are 403 and the stand-in records no call; a 70 000-byte body is 413; `/api/md/coverage` returns the nine fixed statements, each found verbatim in `contracts/site/README.md` §5; preferences and devices round-trip and appear in `/account/data/site.json` and in `everything.json`; hosting's purge removes the site container as well as the box; a failed site creation leaves no box, no row, no site and the lowest port free, and a retry succeeds; with `MD_MAX_CUSTOMERS=1` the second customer is refused (409 `at_capacity` from hosting, an error page from the portal) and nothing is created |

Increment 2 runs the whole hosting layer in-process too: the payments simulator, the hosting
controller and the portal on ephemeral ports, with an **`InProcessRuntime`** standing in for
Docker — every container hosting asks for is a real `md-localdefender` started in-process
with its own data directory under `$S/tmp/acceptance/<run>/containers/<name>`, its proxy and
management API on `127.0.0.1:0`, against the scenario's real mailbox. Docker's published host
port is replaced by that ephemeral listener (hosting still allocates and shows the customer a
port from its range); the browser is a cookie jar for `md_session` that follows no redirect.

Increment 3 gives the same runtime a second kind of container. With `site_enabled: true` (the
hosting `Config::default()` has it off; the hosted scenarios turn it on) a spec whose name ends in
`-site` starts a **site stand-in** (`crates/md-acceptance/src/site_standin.rs`): a small HTTP
server on `127.0.0.1:0` that implements `contracts/site/README.md` §3 (the site token on every
request but the health check) and §4 (the page with the `__MD_CSRF__` meta, the assets, the JSON
API, minimal `/ui/…` fragments with their root ids) and **calls the customer's real in-process
box** at `MD_BOX_URL` with `MD_MGMT_TOKEN` for every box-backed route, so a switch changed
through the site really lands in the box's switchboard and audit chain. It keeps preferences and
devices in memory and records every request it served, which the "nothing reached the site"
steps read. The real image (PocketBase) is verified separately by `scripts/site-test.sh`; the
stand-in proves the relay chain, not the image. Failure injection: `Given the creation of the
next site container fails` makes the runtime refuse the next `-site` creation once (as a daemon
without the image would); `Given hosting accepts at most <n> customers` restarts hosting (fresh
`hosting.db`) with `MD_MAX_CUSTOMERS=<n>`; `Given the portal runs with test payments "on"`
restarts the portal with `MD_PAYMENTS_MODE=stub`. `hosting has exactly <n> customer
container(s)` still counts box containers only; `hosting has exactly <n> site container(s)`
counts the site containers.

## Step vocabulary (the library the runner implements)

Given
- `a running mailbox service` / `... with token TTL <n> seconds and grace <n> second(s)`
- `a running layer1 service connected to the mailbox`
- `a running localdefender with egress default "deny"` / `... with management allowed CIDRs "..."` / `... registered with the mailbox [and anchoring every 3 events or every 2 seconds]`
- `a running inference simulator`
- `a local plain-HTTP echo server at "<host>:<port>"`
- `a registered box with mailbox "<id>" [and pseudonym "<p>"]`
- `the class "<class>" has egress on|off and capture on|off` / `has never been seen`
- `the mailbox service is stopped` / `is started again`

When
- `a client sends "CONNECT <host>:<port>" through the proxy [and exchanges <n> bytes containing the secret "<s>"]`
- `a client sends "GET http://..." through the proxy with header "<h>"`
- `the customer calls "<METHOD> <path>" on the management API [with body: """..."""]`
- `a peer at "<ip>" calls "<METHOD> <path>" on the management API with a valid management token | without a management token | with management token "<t>"`
- `the box drops a valid envelope of type "<type>" into mailbox "<id>" [with ...]` / `drops an envelope ... signed with a different key` / `... whose sent_at was altered after signing` / `... whose serialised size is <n> bytes` / `... using token "<t>"` / `using the token of mailbox "<id>"`
- `layer1 drops an envelope of type "<type>" into mailbox "<id>" signed with a different key`
- `layer2 calls "<METHOD> <path>" on layer1 [for that transaction] [with body: ...]`
- `the box rotates its token for mailbox "<id>"`
- `the box re-authenticates mailbox "<id>" with a signature made with its box key`
- `<n> seconds pass` / `<n> audit events are appended on the box`

Given (increment 2)
- `the hosted stack is running with sign-up mode "invited|open" and invite codes "<a, b>"` / `the portal runs with sign-up mode "<mode>"`
- `a running localdefender with proxy credentials "<user:pass>" and egress default "deny"`
- `a customer "<Alias>" signed up with invite code "<code>"` / `with an active plan <n> subscription` / `with an activated hosted container`
- `the container of "<Alias>" is registered with the mailbox`
- `the box has exported a bundle` / `a fresh localdefender awaiting import`

When (increment 2)
- `a visitor signs up as "<Alias>" with no invite code | with invite code "<code>"` / `a visitor opens "<GET /path>" on the portal`
- `"<Alias>" opens "<METHOD /path>" on the portal` / `opens the dashboard` / `opens every portal page`
- `"<Alias>" starts checkout for plan <n>` / `pays on the payment simulator` / `follows the payment simulator's return to the portal` / `upgrades to plan <n> and pays`
- `the payment simulator's webhook for "<Alias>"'s last payment is delivered again`
- `"<Alias>" turns egress|capture on|off for class "<class>" from the dashboard`
- `"<Alias>" sends "CONNECT <host:port>" through their hosted proxy with their credentials`
- `"<Alias>" exports their data for migration` / `confirms the migration`
- `a client sends "CONNECT <host:port>" through the proxy with proxy credentials "<user:pass>"` / `a client sends "GET <url>" through the proxy with proxy credentials "<user:pass>"`
- `the bundle is imported into the fresh box with the migration key [after one ciphertext byte was altered]` / `with a wrong migration key` / `into the running box with the migration key`
- `the customer calls "<METHOD /path>" on the fresh box's management API with body: """…"""`

Then (increment 2)
- `the sign-up is refused with status <n>` / `is accepted and "<Alias>" is logged in` / `the visitor is not logged in` / `the portal has no|an account for "<Alias>"` / `the invite code "<code>" is used up`
- `"<Alias>" is redirected to "<path>"` / `to the payment simulator's checkout page`
- `the page lists plan 0 "…", plan 1 "…" and plan 2 "…"` / `marks every price as a placeholder` / `says sign-up is invite-only`
- `the page shows the proxy host, port, username and a password` / `shows the proxy host, port and username but no password`
- `the payment simulator reports the session as paid with its webhook delivered` / `"<Alias>"'s plan <n> subscription is "<status>"` / `the portal holds exactly <n> payment record(s)`
- `hosting has no customer container` / `has exactly <n> customer container(s)` / `shows the customer of "<Alias>" as "<status>"` / `the portal shows no container for "<Alias>"`
- `the container of "<Alias>" runs in-process with its own data directory` / `has egress default deny and an empty switchboard` / `shows class "<c>" with egress on|off and capture on|off and refine_and_sell off` / `does not know class "<c>"` / `holds exactly <n> connection_metadata row(s) for class "<c>"`
- `the containers of "<A>" and "<B>" have different data directories | proxy ports | pseudonyms and mailbox ids`
- `the dashboard lists class "<c>" with egress on|off and capture on|off`
- `no page opened by "<Alias>" contains the mailbox id or the pseudonym of their container` / `the hosting|portal database does not contain the mailbox id or the pseudonym of "<Alias>"'s container` / `the portal database does not contain the proxy password of "<Alias>"` / `the migration key`
- `the export page shows the migration key once and offers the encrypted bundle` / `the migration key does not appear on "<Alias>"'s account page`
- `the bundle bytes do not contain the pseudonym|mailbox id of the exported box` / `the string "<s>"`
- `the import is accepted|refused with status <n>` / `the import response reports chain_length_before equal to the exported chain length`
- `the fresh box's audit chain verifies and is one event longer than the exported chain` / `the last event of the fresh box's audit chain is "<type>"` / `the fresh box's switchboard equals the exported box's switchboard` / `the fresh box reports the same pseudonym and mailbox id as the exported box` / `the fresh box's OreCart holds exactly <n> connection_metadata row(s) for class "<c>"` / `the fresh box is still awaiting import`
- `within <n> seconds the mailbox holds a consent update from the fresh box with a consent_seq greater than the exported one`
- `"<Alias>"'s account page shows the plan <n> subscription as "<status>"` / `the old container of "<Alias>" ended with "<type>" as its last audit event` / `the data directory of "<Alias>"'s old container is gone`
- `the proxy response carries a Basic challenge for realm "<realm>"` / `no notice is pending on the box` / `the Basic credential for "<user:pass>" does not appear in "<db>" | in the captured localdefender log`

Given (increment 3)
- `the portal runs with test payments "on|off"` / `hosting accepts at most <n> customer(s)` / `the creation of the next site container fails`
- `the audit chain length and the site's call count of "<Alias>" are noted`

When (increment 3)
- `"<Alias>" starts a test checkout for plan <n>` / `pays on the test-payment page` / `cancels on the test-payment page` / `follows the test payment's return to the portal`
- `"<Alias>" logs in again` / `opens her private site` / `opens "GET <path>" on her private site` / `opens the private site of "<Alias>"` / `opens "GET /md/{handle}" on the portal without the slash`
- `a stranger without a session opens the private site of "<Alias>"`
- `"<Alias>" sends "<METHOD> <path>" to her private site with the CSRF token | without the CSRF token | with a wrong CSRF token [and body: """…"""]` / `sends a body of <n> bytes to her private site with the CSRF token` / `sends the raw request target "<target with {handle}>" to the portal with the CSRF token`
- `"<Alias>" tries to activate the hosted container` / `hosting purges the customer of "<Alias>"` / `a hosting client asks to provision the customer "<ref>"`

Then (increment 3)
- `the page shows the test-payments banner` / `shows no test-payments banner` / `"<Alias>" gets 404 from every test-payment route of a made-up session` / `gets 404 for every request on the test payment of "<Alias>"` / `"<Alias>" has no active subscription` / `the payments simulator holds no checkout session` / `the test payment of "<Alias>" is still open | shows as cancelled`
- `hosting reports a healthy site for "<Alias>"` / `reports the site of "<Alias>" as "<word>"` / `the site of "<Alias>" is a second container beside the box` / `hosting has exactly <n> site container(s)` / `hosting holds no customer row` / `the customer of "<Alias>" holds the lowest proxy port of hosting's range` / `the site container of "<Alias>" is gone with its volume` / `hosting's capacity answer says <n> of <max> customers, state "<word>"`
- `"<Alias>" lands on her private site` / `the page carries the session's CSRF token of "<Alias>" and no placeholder` / `the response carries the portal's four security headers and no cookie` / `no site token and no management token of "<Alias>" appears in the pages and answers seen so far`
- `nothing reached the box or the site of "<Alias>"` / `nothing changed on the box of "<Alias>"` / `the audit chain of the container of "<Alias>" holds a new "<type>" event for class "<c>" and still verifies` / `the status route of "<Alias>"'s private site reports a reachable box with a verified chain`
- `the response JSON has the error code "<code>" [from the private site]` / `the activation is refused with a server or conflict error`
- `the coverage answer lists the fixed statements of the contract verbatim` / `the devices answer lists "<name>" of kind "<kind>"` / `the data download of the private site shows display name "<n>" and device "<d>"` / `the everything download shows the site of "<Alias>" with device "<d>"`

Then
- `the proxy returns status <n> [to the CONNECT]` / `the response status is <n>`
- `the drop is refused with status <n>` / `the drop is accepted with status 202` / `the rotation is accepted with status 200` / `the re-authentication is accepted with status 200`
- `the OreCart holds exactly <n> connection_metadata row(s) for class "<class>"` / `in total`
- `that row has ...` / `the connection_metadata table has exactly the columns "..."`
- `the string "<s>" does not appear in "<db>"` / `in the captured localdefender log` / `in the response body`
- `the audit chain contains <n> event(s) of type "<type>" [with payload field "<f>" equal to <v>]` / `still contains ...`
- `the switchboard shows class "<class>" with egress on|off and capture on|off and refine_and_sell off`
- `the response JSON has "<key>" equal to <v>` / `has keys "..."` / `has key "<k>"` / `lists a notice for class ...`
- `the response body does not contain the key "<k>"` / `the value of mailbox "<id>"` / `the value of pseudonym "<p>"`
- `within 5 seconds the mailbox holds <n> envelope(s) of type "<type>" from the box|layer1`
- `within 5 seconds "<GET path>" on layer1 shows consent_seq <n>` / `shows class "<c>" with egress on|off and capture on|off` / `lists <n> anchor(s)|metric(s)|transaction(s)`
- `within 5 seconds the refused list on layer1 contains <n> entry|entries [with reason containing "<s>"]`
- `the local anchor file holds <n> anchor record(s)` / `the outbox holds <n> queued message(s) of type "<type>"`
