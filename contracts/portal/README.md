# Portal — the identified side of the hosting layer (R24)

**Status:** Phase 1 reference implementation (`crates/md-portal`, port 8000), ruled by **R116**.
Not an I-number: the ARB numbers interfaces; the portal is the `hosting` layer's customer-facing
surface (TOPOLOGY §1 `hosting`, "accounts, billing, the account→container mapping").

| | |
|---|---|
| what it is | the public landing page with the plans, sign-up, payment and activation; the logged-in customer UI (onboarding, switchboard, notices, activity with undo, tracker view, lessons, ask, account, upgrade, migration); the admin tables |
| stack | Rust (axum) + maud server-rendered HTML + SQLite (`portal.db`); htmx from the CDN as **progressive enhancement only** — every action is a plain form POST answered with a 303 (A-10) |
| talks to | `md-hosting` (bearer `MD_HOSTING_TOKEN`; `contracts/hosting/`; also the relay to the customer's private site, `contracts/site/README.md`) and, only with `MD_PAYMENTS_MODE=sim`, `md-payments-sim` (bearer `MD_PAYMENTS_API_KEY`; `contracts/payments/openapi.yaml`) — the browser never talks to either, nor to a customer's box or site container |
| rulings | R116 (the ruling), R24 (identified side; Layer-1 and Layer-2 stay pseudonymous; the site relay is a PROPOSED amendment to its reading, `docs/architecture/*_proposed_amendment_r24_customer_site_relay.md`, not yet ruled), R1, R2, R4, R5, R8, R41 (what the pages say and do), R63 / R114 (sign-up gated), R36 / A-11 (processor adapter), A-12 / Q118 (placeholder plans), A-13 / Q117 (sign-up mode), A-14 (per-customer proxy credentials), A-15 / R26 (migration key shown once), R81 (restore on the box) |

## What the portal stores (`portal.db`, additive-only migrations through `md_core::migrations`)

| table | columns | note |
|---|---|---|
| `users` | `id` (uuid PK), `email` UNIQUE, `password_hash` (argon2id PHC string), `role` `customer\|admin`, `created_at` | |
| `content_editors` | `user_id` PK, `granted_at`, `granted_by` | migration 3. A row makes that customer a content editor (see "Marketing-controlled content"); `users.role` is CHECK-constrained to `customer\|admin`, so the capability is a table, not a role value |
| `sessions` | `id` PK = **SHA3-256 of the cookie value** (32 random bytes, hex), `user_id`, `csrf_token`, `created_at`, `expires_at` | cookie `md_session`: HttpOnly, SameSite=Lax, Path=/, Max-Age 7 d, Secure when `MD_COOKIE_SECURE=true`; a copy of the database yields no usable cookie |
| `plans` | `code` INTEGER PK (0/1/2), `name`, `tier`, `summary`, `price_cents`, `period` `monthly\|one_time`, `placeholder` (=1) | seeded: 0 Hosted 900/month, 1 LocalDefender 24900 one-time (+0/month), 2 LocalDefender Plus 39900 one-time — all rendered with "placeholder price (Q118)" |
| `subscriptions` | `id`, `user_id`, `plan_code`, `status` `pending_payment\|active\|cancelled\|migrated`, `checkout_session_id` UNIQUE, `payment_ref`, `activated_at`, `cancelled_at`, `created_at` | |
| `payments` | `id`, `subscription_id`, `session_id` UNIQUE, `payment_ref`, `amount_cents`, `currency`, `source` `webhook\|return`, `received_at` | one row per checkout session, whichever path arrives first (idempotent) |
| `containers` | `id`, `user_id`, `subscription_id`, `hosting_customer_id`, `status`, `proxy_host`, `proxy_port`, `proxy_username`, `created_at`, `purged_at` | the account→container mapping |
| `onboarding` | `user_id` PK, `step`, `updated_at` | 1 proxy, 2 verify, 3 switches, 4 done |
| `invites` | `code` PK, `used_by`, `used_at` | seeded from `MD_INVITE_CODES`; one use each |
| `stub_payments` | `id` TEXT PK (32 random bytes, hex), `user_ref` (the user id the session was created for), `plan_code`, `amount_cents`, `currency`, `status` `open\|paid\|cancelled`, `success_url`, `cancel_url`, `created_at`, `completed_at` | migration 5. The sessions of the built-in payment stub (`MD_PAYMENTS_MODE=stub`); empty in `sim` mode. **No card data exists** (there are no card fields); the plan and amount come from this row, never from the form. A paid stub payment is recorded in `payments` with `source = return` (the column only allows `webhook\|return`) and a `payment_ref` that starts with `stub_` |
| `orders` | `id` INTEGER PK, `user_id`, `plan_code` (1\|2), `subscription_id` (nullable; UNIQUE when set), `status` `draft\|placed\|shipped\|delivered\|cancelled`, delivery fields `full_name`, `line1`, `line2`, `city`, `region`, `postal_code`, `country`, `phone`, `tracking_ref` (empty string = not given), `created_at`, `placed_at`, `shipped_at`, `delivered_at` | migration 4. A LocalDefender order. **Delivery addresses are personal data of the identified side: they live here and nowhere else.** They are never sent to hosting, to the customer's container or to the payment processor, and never logged or put in an audit row. `draft` = address given before paying; payment (return page or webhook, whichever first) makes it `placed` and links the subscription, or creates a `placed` order with empty delivery fields when there was no draft; `orders_one_per_subscription` keeps the two paths from making two |
| `portal_audit` | `id`, `user_id`, `event`, `detail`, `at` | `signup`, `login`, `logout`, `checkout.started`, `subscription.activated`, `container.provisioned`, `proxy_password.shown`, `proxy_password.revealed`, `onboarding.completed`, `switch.changed`, `notice.actioned`, `undo`, `migration.exported` (bundle id and size only), `hosting.purge`, `migration.confirmed`, `admin.seeded`, `content.draft_saved`, `content.published`, `content.removed` (detail: slot and variant), `content_editor.granted`, `content_editor.revoked` (detail: the target's email), `data.downloaded` (detail: the part: `connections`, `switchboard`, `audit-chain`, `site`, `account`, `everything`), `password.changed` (detail: how many other sessions were signed out), `order.placed`, `order.address_updated` (detail: the order number; never the address), `order.shipped`, `order.delivered` (written against the customer's account by an administrator; detail: the order number) |

## What the portal never stores, logs or renders (hard rule 4; R24)

* **no proxy password** — hosting generates it; the portal shows it exactly once on `/activate`
  (and again only through the audited "Show the password again" on onboarding step 1 or
  `GET /api/me/container?reveal=true`, each a `proxy_password.revealed` audit row);
* **no management token** — hosting adds it on the passthrough; the portal never sees it;
* **no mailbox id, no pseudonym** — those live in the container and Layer-1 (R24, R105); the
  portal never calls `/v1/identity`, and renders box payloads field by field, never dumped;
* **no migration key, no bundle** — the export answer goes to the page (key shown once, bundle
  as a `data:` download) or, with `Accept: application/json`, straight to the caller; the audit
  row carries the bundle id and size only (A-15);
* **no hosting token in any page**; **no card data** (there is none, A-11);
* session ids only as their SHA3-256; passwords only as argon2id.

A test (`no_secret_string_in_any_rendered_page`) drives the whole journey and scans every
response and the database dump for every management token, mailbox id, pseudonym and
migration key the fake hosting issued, and checks the proxy password appears only where ruled.

## Pages and actions

| route | who | what |
|---|---|---|
| `GET /[?for=family\|privacy\|curious]` | anyone | the start page: a hero worded for the visitor (`?for=` picks the wording; unknown words give the general page; a logged-in user is greeted by the part of their email before the `@`), buttons for the one next step that applies, the "Your next step" panel with the four stages (account, plan, container, first device) for a logged-in user, the "What brings you here?" choices for a visitor, "What your browser just told this page" (a script that reads `navigator`, `screen` and `Intl` and writes into the page: it sends nothing and stores nothing — R116), how it works, what you get, what MineDefender never does (metadata only — R4; nothing collected until you switch it on — R41; the hosted plan never sells — R1; hosted copy purged after migration — R2), then the plans and the gate footer |
| `GET /learn` | anyone | the lessons (the LocalDefender's static `assets/lessons.json`, embedded in the portal so no container is needed), each tagged "counsel review pending" while it is |
| `GET /setup` | logged in, container | the proxy settings (no password) and where to type them: macOS, Windows, iPhone/iPad, Android, Firefox, Chrome/Edge/Safari, Linux; the same block as onboarding step 1, reachable at any time; no container → the same redirect as `/app` |
| `POST /setup/reveal` (CSRF) | logged in, container | the setup page with the proxy password shown once more; audited as `proxy_password.revealed` ("set up a device") |
| `GET /plans` | anyone | the plans (`?notice=` sentence); a logged-in user also sees the "Your next step" panel |
| `GET/POST /signup` | anyone | email, password ≥ 12 chars, invite code when `invited`; errors inline (422); success logs in and 303s to the chosen plan's checkout or `/plans` |
| `GET/POST /login`, `POST /logout` | — | argon2id verify; `next` accepted only as a local path; logout clears the cookie |
| `GET /checkout/{plan}` | logged in | confirmation page: plan name, placeholder price, "Continue to payment" (the CSRF'd POST); nothing created on GET (QA2 F2); anonymous → `/login?next=`; plan already active → `/account?notice=already` |
| `POST /checkout/{plan}` (CSRF) | logged in | pending subscription + processor session → 303 to the processor's page |
| `GET /checkout/return?session_id=` | logged in | retrieve; paid → active (idempotent with the webhook) → 303 `/activate`; cancelled → `/plans?notice=cancelled`; open → 202 "not completed" |
| `POST /webhooks/payments` | processor | `X-MD-Signature` = hex HMAC-SHA3-256(secret, raw body), constant-time, 401 otherwise; `checkout.session.completed` → active + payment row; 200 `{status: activated\|already_active}`, 202 ignored, 409 mismatch |
| `GET /pay/test/{id}` | logged in, the owner of the session; **mode `stub` only** (404 in `sim`) | the test-payment page: heading and intro slots, "This is a test payment. No money moves and no card is needed.", the plan and the amount from the stored session, a "Pay (test)" and a "Cancel" form (CSRF), the banner. A session that is not the viewer's (or does not exist, or is not 64 hex characters) is a 404, the same answer; not logged in → `/login?next=`; a paid session offers "Continue" to the return page, a cancelled one the plans |
| `POST /pay/test/{id}/pay` (CSRF) | the owner; mode `stub` | marks the session `paid` (only from `open`) → 303 `{success_url}?session_id={id}`, i.e. `/checkout/return?session_id={id}` on `MD_PUBLIC_URL`, where `checkout_return` activates the subscription exactly as for a simulator payment; a cancelled session → 409 |
| `POST /pay/test/{id}/cancel` (CSRF) | the owner; mode `stub` | marks the session `cancelled` (only from `open`) → 303 `/plans?notice=cancelled`; a paid session → 409. Nothing is activated |
| `GET /activate` | logged in | confirmation page "Create my hosted LocalDefender" (the CSRF'd POST); nothing created on GET (QA2 F2); no active subscription → `/plans?notice=no_subscription`; plan 1/2 only → `/account?notice=ships`; already activated → the proxy settings without the password |
| `POST /activate` (CSRF) | logged in | plan 0: hosting `POST /v1/customers {customer_ref: user id}` → container row → the proxy settings with the password **once** (same redirects/already page as the GET otherwise) |
| `GET /onboarding`, `POST /onboarding/next`, `POST /onboarding/reveal`, `GET /onboarding/verify` | logged in, container | step 1 proxy settings + per-OS words (+ audited reveal), step 2 verify (mgmt `GET /v1/notices` + `/v1/orecart/summary`; "we saw your first connection"), step 3 the three switches; `next` after 3 → `/app` |
| `GET /app` | logged in, container healthy | switchboard with per-class toggles, notices with "Enable egress"/"Enable capture", last 20 activity rows with "Undo" on `switch.changed`, tracker view, lessons (counsel review pending badge), ask form; not healthy → a waiting page (meta refresh) |
| `POST /app/switch/{class}` (`switch`, `value`) | | hosting mgmt `PUT /v1/switchboard/{class}` `{ "<switch>": bool }` → 303 `/app` |
| `POST /app/notices/{id}/{action}` | | mgmt `POST /v1/notices/{id}/{action}` → 303 `/app` |
| `POST /app/activity/{seq}/undo` | | mgmt `POST /v1/activity/{seq}/undo` → 303 `/app` |
| `POST /app/ask` (`question`) | | mgmt `POST /v1/education/ask` → the answer page |
| `GET /account` | logged in | email, plans, statuses, container status (refreshed from hosting), proxy settings (no password), "Upgrade to LocalDefender" → `/checkout/1`; with an active plan-1/2 subscription and a live container: "Migrate my data to my LocalDefender" |
| `POST /account/password` (CSRF; `current_password`, `new_password`, `repeat_password`) | logged in | verifies the current password (argon2id), stores the new hash, deletes every other session of the user (the current one stays), audits `password.changed` → `/account?notice=password_changed`; a wrong current password, a new one under 12 characters, a mismatch or new = current → the account page with an inline message, 422, hash unchanged; no password is ever echoed back |
| `GET /account/data` | logged in | "My data": every part held for the customer, what it is, where it is held, a download link for each; no container (none yet, or purged) → a plain sentence instead of dead links, the account download stays; a silent container → the page still renders and says so; the connection-record cap and whether it is reached are stated; an explanation of the encrypted migration bundle with a link to `/account` |
| `GET /account/data/connections.csv` | logged in, live container | attachment `minedefender-connections-<UTC date>.csv`, `text/csv`, `Cache-Control: no-store`; RFC 4180, header row `ts_start,ts_end,dst_host,dst_port,protocol,class,bytes_up,bytes_down,schema_version`, cells that start with `=`, `+`, `-`, `@`, tab or CR get a leading `'`; headers `X-MD-Truncated` and `X-MD-Limit` report the cap |
| `GET /account/data/connections.json` | logged in, live container | the same rows as JSON with `limit`, `truncated`, `total_connections`, `returned`, `order` |
| `GET /account/data/switchboard.json` | logged in, live container | `classes` (category, the three switches, first/last seen) and `notices` |
| `GET /account/data/audit-chain.json` | logged in, live container | every audit event of the container in order (paged through `v1/audit/events`), the box's `verification`, `how_to_verify`, `truncated`, `limit` |
| `GET /account/data/site.json` | logged in, live container | what the customer's private site itself stores, rebuilt field by field from the site's `GET /api/md/export` through the hosting relay: `preferences` (`display_name`, `default_device`, `notify_new_class`) and `devices[]` (`name`, `kind`, `added_at`; at most 100; no device id). Hosting without sites → 409 "there is no private site to download from"; a site that does not answer → 502 and nothing is audited |
| `GET /account/data/account.json` | logged in | email, role, creation time, subscriptions, payments, containers (no password, no hosting id), `orders[]` (`plan_code`, `plan`, `status`, the delivery fields, `tracking_ref`, `created_at`, `placed_at`, `shipped_at`, `delivered_at`; not the order or user id; drafts included), the account's own audit trail |
| `GET /account/data/everything.json` | logged in | all of the above under named keys (including `site`, the content of `site.json`) plus `exported_at` and `format_version: 1`; with no live container `container` is `null` and `reason` says why; a site that cannot be read gives `site: null` and `site_reason` (`site_disabled` \| `site_unavailable`) instead of failing the download |
| `POST /account/migrate/export` | | hosting export → the migration key **once** + the bundle download; `Accept: application/json` → the export JSON without its `verification` member. The portal keeps a SHA3-256 hash of the check code (table `migration_checks`, migration 6), never the code |
| `POST /account/migrate/confirm` | | hosting purge (`hosting.purge` on the box, R5) → container `purged`, plan-0 subscription `migrated` → `/account?notice=migrated` |
| `GET /admin` | admin | users, subscriptions, containers (no secrets), an "Orders" table (id, customer, model, status, city and country, placed / shipped / delivered; no street) with "Address", "Mark shipped" and "Mark delivered"; with a "Make content editor" / "Remove content editor" button on each customer row; 403 for customers and for content editors |
| `GET /api/me/container[?reveal=true]` | session cookie | `{ status, proxy: { host, port, username[, password] }, hosting_customer_id }`; 401 JSON when not logged in; the reveal is audited |
| `GET /my` | logged in | 303 to the landing address (see "Where a customer lands"): `/md/<handle>/` when hosting reports a site, else `/c/<handle>`; without a container to their next step (`/plans`, `/activate`, `/account?notice=ships`) |
| `GET /md/{username}` | logged in | 308 to `/md/{username}/` (query kept); not logged in → `/login?next=` |
| `GET\|POST\|PUT\|DELETE /md/{username}/{path…}` | the owner only (`{username}` = the handle of the session user's live container, else 404, the same answer for someone else's handle and for nobody's); not logged in → `/login?next=`; no container → the user's next step | **the relay to the customer's private site** (`contracts/site/README.md` sections 6 and 7): browser → portal → hosting `ANY /v1/customers/{id}/site/{path}` → the site container. Every non-GET needs the header `X-CSRF-Token` equal to the session's token (403 otherwise, nothing forwarded). Forwarded: method, the raw path and query (neither decoded nor normalised here; hosting applies the allowlist, a dot-segment or backslash spelling is answered 403 `not_relayed` without a call), `Content-Type`, the body (≤ 64 KiB, else 413). **Never forwarded:** the cookie, `Authorization`, any other header. Answered: status, `Content-Type` and body of a 2xx; the portal adds `Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store` and never a `Set-Cookie`. An upstream non-2xx body is replaced by a short fixed sentence (a lowercase `error` code is kept). Only the root document (`GET /md/{username}/`, 200 `text/html`) has the literal `__MD_CSRF__` replaced by the session's CSRF token. Hosting without sites (`404 site_disabled`) on the root → 303 `/app`; the site not answering yet (`502 site_unavailable`) on the root → a self-reloading "Your private site is starting" page |
| `GET /c/{handle}[?device=iphone\|android\|windows\|mac]` | the owner only | the customer's private site: `<handle>` is their proxy username; **a login forwards here only when hosting reports no private site** (see "Where a customer lands"); it stays the device guide the private site and the dashboard link to. Four numbered steps: pick the device (pre-selected from the request's `User-Agent`, which is not stored), the four details (server, port, username, password masked), numbered steps for that device with the customer's own details written into them, and "Check it worked" (polls `/check`). Another customer's or an unknown handle → 404; not logged in → `/login?next=`; no container → as `/my`. A notice shows when the proxy host is `localhost` |
| `POST /c/{handle}/reveal` (CSRF; `device`) | the owner only | the same page with the proxy password shown in the details and inside the steps; audited as `proxy_password.revealed` ("private site") |
| `GET /c/{handle}/check` | the owner only | the step-4 fragment: container starting / nothing arrived yet / "It works" with the link to the dashboard (mgmt `GET /v1/notices` + `/v1/orecart/summary`) |
| `GET /about`, `/help`, `/contact`, `/privacy`, `/terms`, `/forgot-password` | anyone | plain content pages: one heading slot and one rich-text body slot each (see "Marketing-controlled content"); `/privacy` and `/terms` carry "Draft. This text has not been reviewed by counsel and is not in force." until a body is published; linked from the footer (and `/forgot-password` from `/login`). Password reset by email does not exist: the page says so |
| `POST /admin/users/{id}/content-editor/grant` (CSRF) | admin only | makes that customer a content editor; 303 `/admin`; audited as `content_editor.granted` with the target's email; 404 unknown user, 409 for an administrator (who needs no grant) |
| `POST /admin/users/{id}/content-editor/revoke` (CSRF) | admin only | takes the capability away; audited as `content_editor.revoked`; effective on the person's next request |
| `GET /admin/content` | admin or content editor | every content slot, grouped by page, with its stored versions and an "Edit" form per slot; 403 for customers |
| `GET /admin/content/edit?slot=&variant=` | admin or content editor | the editor of one version of one slot: the **built-in text** (for the four slots whose built-in text depends on audience or stage, the one the variant selects, else all of them), status, the published text, the draft, "Save draft" / "Publish" / "Remove this version" (the last two are hidden for the legal slots when the viewer is an editor, with the reason); unknown slot 404, unknown variant 400 |
| `POST /admin/content/save` (CSRF; `slot`, `variant`, `body`, `action=draft\|publish\|revert`) | admin or content editor; **publish and revert of `PRIVACY-TITLE`, `PRIVACY-BODY`, `TERMS-TITLE`, `TERMS-BODY` are admin only** (an editor gets 403 and may still save a draft) | saves, publishes or removes that version; a `Line` or `Inline` slot is 1–400 characters on one line, a `Rich` slot 1–40 000; audited as `content.draft_saved` / `content.published` / `content.removed`; 303 back to the editor |
| `GET /localdefender` | anyone | the LocalDefender product page: what the box is, four benefits, the two models from the `plans` table (name, tier, placeholder-tagged price, summary, "Order" to `/order/{code}`), what happens to hosted data, ordering and package text (`BOX-*` slots) |
| `GET /order/{plan}` | logged in (a visitor is sent to `/login?next=/order/{plan}`); plans 1 and 2, else 404 | the model, the delivery form (prefilled from a draft) and what happens next; an active subscription of that plan → 303 `/account/order` |
| `POST /order/{plan}` (CSRF; `full_name`, `line1`, `line2`, `city`, `region`, `postal_code`, `country`, `phone`) | logged in | trims and validates (required 1–120 characters, postal code 2–16, country 2–60, no control characters, phone up to 32 digits, spaces and `+ - ( )`); errors inline with 422 and the input kept; else creates or updates the user's `draft` order for that plan → 303 `/checkout/{plan}` |
| `GET /account/order` | logged in | no order: a sentence and a link to `/localdefender`; else the most recent non-draft order: four-stage strip, the sentence for the current stage, the address (form while `placed`, with a "We need your delivery address" notice when empty), the tracking reference, the transfer link once `shipped` |
| `POST /account/order/address` (CSRF, same fields) | logged in, order `placed` | stores the address, audits `order.address_updated` → 303 `/account/order`; 422 inline on invalid input; 409 once the order is shipped |
| `GET /account/transfer` | logged in | the guided move to the box: four numbered steps with statuses (export done per the audit trail, import and check instructions only, purge done when `migrated`); with no active box plan or no live container it says what is missing and offers no action. The export button posts to `POST /account/migrate/export`. Step 3 takes the check code the LocalDefender shows. Step 4 carries the removal choice (consent tick + button) once an export exists. When the code has matched and the customer has not yet answered, the page shows the **removal prompt** (a dialog with "Remove the hosted copy" and "Not now, keep the hosted copy") and login lands here. The prompt states whether the hosted copy has recorded connections since the export. `?check=nomatch` / `kept` show a sentence |
| `POST /account/transfer/verify` | logged in, CSRF | form `code`. Compared (case, spaces, dashes ignored; `O`→`0`, `I`/`L`→`1`) with the exports of the user's live container. Match → audit `migration.verified`, 303 `/account/transfer?check=matched`; else audit `migration.verify_failed`, 303 `?check=nomatch`. 409 without a live container or an active box plan. Removes nothing |
| `POST /account/transfer/later` | logged in, CSRF | the customer keeps the hosted copy: audit `migration.removal_declined`, the prompt stops (a later successful check asks again), 303 `?check=kept`. Removes nothing |
| `GET /admin/orders/{id}` | admin only | the order with its full delivery address (404 unknown) |
| `POST /admin/orders/{id}/ship` (CSRF; optional `tracking_ref` up to 64 characters, no control characters) | admin only (a content editor who is not an admin gets 403) | `placed` → `shipped`, only with a complete address; audited `order.shipped`; 409 otherwise, 400 for a bad tracking reference; 303 `/admin` |
| `POST /admin/orders/{id}/deliver` (CSRF) | admin only | `shipped` → `delivered`; audited `order.delivered`; 409 otherwise; 303 `/admin` |
| `GET /healthz` | anyone | `{ status, service: md-portal, version }` |

Every state-changing POST carries the session's CSRF token (`csrf` field) and is refused with
403 without it. Every call to hosting carries `MD_HOSTING_TOKEN`.

## What a data download may and may not contain

The six downloads of `/account/data` (module `md_portal::data`) are built from explicitly chosen
fields: nothing serialises an internal struct, and every box answer is rebuilt field by field
(`connection_row`, `fetch_switchboard`, `safe_payload`). They may contain the customer's own
connection records (the nine fields of an OreCart row), switchboard and notices, the box's audit
events (seq, time, type, hashes and the payload keys on an allow-list), the account's email, role,
creation time, subscriptions, payments (amount, currency, date, reference), containers (status,
proxy host, port and username, created, purged), the account's orders with the delivery address the customer gave, and the account's audit trail. They never contain
the proxy password, a management token, the hosting token, a pseudonym, a mailbox id, a password
hash, a session id or cookie value, a CSRF token, an invite code, the migration key or bundle,
another account's data (the detail of `content_editor.*` audit rows, which names another
account's email, is left out), or a payload field that is not on the allow-list (for example
`receipt_id`, `path`, `token_expires_at`; an event with such a field lists it in
`payload_fields_omitted`). A download is audited as `data.downloaded` only once it was produced; a
container that does not answer gives 502 and records nothing. The connection records are one call
of the box, capped at 10 000 (newest first, no paging in the box); the files report `limit`,
`truncated` and `total_connections`.

## Marketing-controlled content (`md_portal::content`)

Named sections ("slots") of the pages whose text lives in `portal.db` (table `content`,
migration 2), so it is changed, previewed and published from `/admin/content` with no
rebuild and no deploy. The list of slots is `content::SLOTS` (159 slots, counted from the registry on 2026-11-18); the information
architecture document, section 13, lists them per page. Pages with slots:

* the start page, `/learn`, `/plans`, `/setup`;
* the plain content pages `/about`, `/help`, `/contact`, `/privacy`, `/terms`, `/forgot-password`;
* `/signup` and `/login` (headings), the checkout confirmation and "Payment not completed",
  `/activate` (both headings), `/onboarding` (step titles, the verify sentences, the Egress
  and Capture explanations), the private site `/c/<handle>` (heading, intro, step headings,
  caveat, the three states of "Check it worked"), `/app` (section headings, notice and
  activity empty states, the Ask help), the dashboard waiting page, `/app/ask`, `/account`
  (headings and the migrate explanation) and the migration export page (heading and the
  three numbered steps);
* the eight system messages (`?notice=`), one slot each, `NOTICE-<WORD>`;
* the test-payment page `/pay/test/{id}`: `PAYSTUB-TITLE` (heading), `PAYSTUB-INTRO` (introduction) and
  `PAYSTUB-NEXT` (what happens next);
* "My data": `DATA-SITE-TITLE` and `DATA-SITE-BODY` (the private-site download).

**Not slots:** the banner "Test payments are on: no money moves." and the sentence "This is a test
payment. No money moves and no card is needed." are fixed text (what must never be reworded away),
and so is every sentence of the private site `/md/{handle}/`: its wording is fixed text in the
site image (`backend/site/`, `contracts/site/README.md` section 5), not a portal slot.

Rules:

* A slot shows its **built-in text** until something is published for it. The built-in text
  is in the registry (`Slot::builtin`), so the editor shows it and the page uses the same
  string. Four slots (`START-HERO-KICKER`, `START-HERO-HEADLINE`, `START-HERO-LEAD`,
  `NEXT-STEP-BODY`) have a built-in text that depends on the audience or journey stage; the
  editor says so and shows the one the variant being edited selects (`for:family`,
  `state:member`, ...), or all of them.
* Each slot holds any number of **variants**, drafted and published independently:
  `user:<email>`, `state:visitor|member|paid|awaiting|onboarding|active`,
  `for:family|privacy|curious`, `default`. The most specific published one wins, in that order.
* Tokens `{first_name}` and `{email}` are filled in per viewer (`PRIVATE-STEP-3-TITLE` also
  has `{device}`, the chosen device's name).
* `?preview=1` on a page shows drafts in place of published text, to an administrator or
  content editor only (the htmx fragments keep it while polling).
* Stored text is never emitted as HTML. `Line` slots are plain text; `Inline` slots are one
  line that may carry `**bold**`, `` `code` `` and links (used where a sentence sits inside a
  paragraph or list item); `Rich` slots accept paragraphs, `## ` headings, `- ` lists,
  `**bold**`, `` `code` `` and `[text](url)` where the url is a site path, `https://` or
  `mailto:`; everything else is escaped.
* **Not slots, on purpose:** the statements fixed by rulings (metadata only R4, off by
  default R41, never sold on the hosted plan R1, the "shown only once" warnings for the proxy
  password and the migration key, the purge warning, the invite-only and placeholder-price
  statements, the browser panel's "not sent or stored" sentence); every button, form label,
  table heading, error message and data value; and any paragraph that mixes marketing text
  with one of those statements (it stays in code as a whole).
* **Who may edit.** Administrators, and **content editors**: a customer an administrator has
  marked with the "Make content editor" button on `/admin` (a row in `content_editors`,
  migration 3; recorded as `content_editor.granted` / `content_editor.revoked`). An editor can
  open `/admin/content`, save drafts, publish and remove every slot **except the legal ones**
  (`PRIVACY-TITLE`, `PRIVACY-BODY`, `TERMS-TITLE`, `TERMS-BODY`): for those an editor can only
  save a draft; publishing or removing is admin-only (403), and the editor page hides the
  buttons and says why. An editor still gets 403 on `/admin`, sees a "Content" link in the
  navigation (as an administrator does) and gets `?preview=1`.

## Environment

`MD_BIND` (0.0.0.0:8000), `MD_DATA_DIR` (/data), `MD_PUBLIC_URL` (http://localhost:8000),
`MD_SIGNUP_MODE` (`invited` default | `open`, dev compose only — Q117), `MD_INVITE_CODES`
(comma-separated seed), `MD_ADMIN_EMAIL` / `MD_ADMIN_PASSWORD` (seed admin),
`MD_HOSTING_URL` (http://hosting:8104), `MD_HOSTING_TOKEN`, `MD_PAYMENTS_URL`
(http://payments-sim:8103), `MD_PAYMENTS_API_KEY`, `MD_PAYMENTS_WEBHOOK_SECRET`,
`MD_COOKIE_SECURE` (false), `MD_PAYMENTS_MODE`.

### `MD_PAYMENTS_MODE`: `sim` (default) or `stub`

* `sim` — checkout goes to the payments simulator (`MD_PAYMENTS_URL`, key, webhook secret); the
  `/pay/test/*` routes answer 404 and no page carries a banner.
* `stub` — the portal's own **test payments** (`md_portal::paystub`): checkout creates a row in
  `stub_payments` and answers 303 to `{MD_PUBLIC_URL}/pay/test/{id}`; **`MD_PUBLIC_URL` must be the
  URL the browser uses**. No payments service is needed (`MD_PAYMENTS_URL` and the key are
  unused; the webhook is not involved). The pages that lead to payment (`/plans`, the checkout
  confirmation, the admin page, which also names the mode) carry the banner "Test payments are on:
  no money moves."; the test-payment page says "This is a test payment. No money moves and no card
  is needed." Subscriptions, payment rows, LocalDefender orders and audit rows are exactly those
  of a simulator payment. Any other value is a start-up error naming `sim` and `stub`. The portal
  logs a warning at start when the mode is `stub`.

### Where a customer lands (`home_for`)

After a login (without a safe `next`), on `GET /my` and wherever the portal sends a customer
"home": with a live container → `/md/<handle>/` when hosting reports a private site (`site.status`
of `GET /v1/customers/{id}` is not `absent`; a hosting that does not answer counts as no site),
else `/c/<handle>`; without a container: an active plan 0 subscription → `/activate`, any other
active subscription → `/account?notice=ships`, else `/plans`. `<handle>` is the proxy username
(`md-…`; falls back to the container id if the username is not a safe path segment).

### What stays on the dashboard

`/app` (the portal dashboard, switchboard, notices, activity, tracker, lessons, ask) is unchanged
and keeps working through the hosting management relay; the private site is a second, richer front
for the same box. Both change the same switches through the box, so both appear in the same audit
chain.

## The two adapters (`md_portal::adapters`)

```rust
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait Hosting: Send + Sync + 'static {
    fn provision<'a>(&'a self, customer_ref: &'a str) -> BoxFuture<'a, Result<CustomerRecord, HostingError>>;
    fn status<'a>(&'a self, customer_id: &'a str, reveal: bool) -> BoxFuture<'a, Result<CustomerRecord, HostingError>>;
    fn mgmt<'a>(&'a self, customer_id: &'a str, method: http::Method, path: &'a str, body: Option<serde_json::Value>)
        -> BoxFuture<'a, Result<MgmtResponse, HostingError>>;
    fn export<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<serde_json::Value, HostingError>>;
    fn purge<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<PurgeOutcome, HostingError>>;
    /// The site relay: one call to `ANY /v1/customers/{id}/site{path}`; only status, content type and body come back.
    fn site<'a>(&'a self, customer_id: &'a str, method: http::Method, path: &'a str, query: Option<&'a str>,
        content_type: Option<&'a str>, body: bytes::Bytes) -> BoxFuture<'a, Result<SiteResponse, HostingError>>;
    /// `starting | healthy | unhealthy | absent` (default: from `status`, the `site.status` field).
    fn site_status<'a>(&'a self, customer_id: &'a str) -> BoxFuture<'a, Result<String, HostingError>>;
}

pub trait Processor: Send + Sync + 'static {
    fn create_checkout_session<'a>(&'a self, req: CheckoutRequest) -> BoxFuture<'a, Result<CheckoutSession, ProcessorError>>;
    fn retrieve<'a>(&'a self, session_id: &'a str) -> BoxFuture<'a, Result<CheckoutSessionState, ProcessorError>>;
}
```

`CustomerRecord { customer_id, status, proxy: ProxySettings { host, port, username, password: Option }, created_at, runtime, purged_at }` (the last three optional; hosting's `201 new / 200 existing` both parse),
`MgmtResponse { status: u16, body: Value }`, `SiteResponse { status: u16, content_type: Option<String>, body: Bytes }`, `PurgeOutcome { status, purged_at }`,
`CheckoutRequest { amount_cents, currency, plan_code, customer_ref, success_url, cancel_url }`,
`CheckoutSession { id, url, status }`, `CheckoutSessionState { id, status, payment_ref?, amount_cents, currency, plan_code, customer_ref }`.

* **`HttpHosting`** (production): `POST {MD_HOSTING_URL}/v1/customers`, `GET /v1/customers/{id}[?reveal=true]`,
  `ANY /v1/customers/{id}/mgmt/{path}` (status and body passed through), `ANY /v1/customers/{id}/site{path}` (no redirect followed, no environment proxy, body capped), `POST …/export`, `POST …/purge`;
  bearer `MD_HOSTING_TOKEN` on every call. **`SimProcessor`**: `POST {MD_PAYMENTS_URL}/v1/checkout/sessions`,
  `GET /v1/checkout/sessions/{id}`; bearer `MD_PAYMENTS_API_KEY`. **`StubProcessor`** (`MD_PAYMENTS_MODE=stub`): the same two calls over `stub_payments` in the portal's own database; no network.
* **`FakeHosting`** / **`FakeProcessor`** (tests, the acceptance suite): in memory. The fake hosting carries a
  tiny box per customer behind `mgmt` (switchboard, notices, activity with undo, tracker view, lessons, ask,
  orecart summary), issues proxy credentials, migration keys and a `hosting.purge` event on purge, and
  exposes the secrets it holds (`secrets()`) so pages can be scanned for them.

`md_portal::in_memory_state(&cfg, hosting, processor)` builds a state on an in-memory store with any
adapters; `md_portal::fake_state(&cfg)` returns the state with both fakes.
