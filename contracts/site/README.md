# Customer site — the private htmx + PocketBase backend of one hosted customer

**Status:** contract v1, 2026-11-18. Normative for four components: the site image
(`backend/site/`), the hosting relay (`md-hosting`), the portal relay (`md-portal`) and the
acceptance stand-in (`md-acceptance`). Where an implementation and this file differ, this file
wins until it is changed here first.

## 1. What it is

Each activated customer gets a second container, `md-customer-<id>-site`, beside their box
`md-customer-<id>`. It runs PocketBase with JavaScript hooks and static htmx pages.

- **PocketBase is in front; the box stays the enforcer.** The site stores only the customer's
  preferences and device names. Every switch change, notice action and undo is passed to the
  box's management API, which enforces default deny (R8, R41) and writes the hash-chained
  audit log. The site never writes box state itself and never caches it.
- The customer reaches it at `http://<portal>/md/{username}/…` where `{username}` is their
  handle (their proxy username). The path is relayed: browser → portal → hosting → site.
  The browser never talks to the container and never holds a site or management token.
  (This relays customer-site traffic to the customer's container; it is recorded as a proposed
  amendment to the reading of R24, pending the operator's ruling.)

## 2. Container

| Item | Value |
|---|---|
| Name | `md-customer-<id>-site` |
| Listens | `0.0.0.0:8090`, on the customer network only; **no published host port** |
| Volume | `md-customer-<id>-site-data` mounted at `/pb_data` |
| Health | `GET /api/health` → 200 (PocketBase built-in; no token) |
| `MD_BOX_URL` | `http://md-customer-<id>:8080` — the box's management API |
| `MD_MGMT_TOKEN` | the box's management bearer token |
| `MD_SITE_TOKEN` | 32 random bytes, base64url; per customer; known to hosting only |

No secret is logged, rendered in a page, or returned in a response body.

## 3. Authentication of every request

Every request except `GET /api/health` must carry `X-MD-Site-Token: <MD_SITE_TOKEN>`,
compared in constant time. Missing or wrong → `401 {"error":"unauthorized","message":…}` and
nothing else happens. The PocketBase admin UI (`/_/…`) and the raw collections API
(`/api/collections/…`, `/api/admins/…`, `/api/superusers/…`, `/api/files/…`, `/api/realtime`,
`/api/batch`, `/api/backups/…`, `/api/logs/…`, `/api/settings/…`) are never relayed (§6), and
collection API rules are locked (superuser only) so they answer nothing useful even if reached.

## 4. Routes the site serves

Errors are JSON `{ "error": <stable code>, "message": <text> }`. When the box does not
answer or answers 5xx: `502 box_unavailable`. A box 4xx is passed through with the box's own
`error` code.

Clarifications added 2026-11-18 after the first implementation (they bind every implementation,
including the acceptance stand-in):

- A malformed path parameter answers `422` with `invalid_class`, `invalid_notice_id`,
  `invalid_action`, `invalid_seq`, `invalid_device_id` or `invalid_asset`; a bad `limit` answers
  `422 invalid_limit`. (The hosting relay refuses most of these earlier with `403 not_relayed`.)
- A request body over 64 KiB answers `413 body_too_large`.
- A box answer of 401, 403 or any status the route does not expect is reported as
  `502 box_unavailable`; the box's own text is never shown.
- `PUT /api/md/preferences` accepts a partial object (only the keys given change).
- `/ui/…` fragments report a problem as a sentence inside the fragment with status 200, so
  htmx swaps it in; only the JSON API uses error status codes.
- Any other `GET` path answers `404 not_found`; PocketBase's built-in static file route is not
  used, so `pb_public` is reachable only through `GET /assets/{file}` and only for the three
  named files.

### 4.1 Page and assets

| Method and path | Answer |
|---|---|
| `GET /` | `text/html` — the one page. All URLs in it are **relative** (`ui/…`, `assets/…`) so it works under `/md/{username}/`. Contains `<meta name="md-csrf" content="__MD_CSRF__">`; the portal replaces the literal `__MD_CSRF__` (§7). |
| `GET /assets/{file}` | static files: `htmx.min.js` (vendored, no CDN), `site.css`, `site.js`. `{file}` matches `^[a-z0-9._-]{1,64}$`. |

### 4.2 JSON API (`/api/md/…`)

| Method and path | Request | 200 answer |
|---|---|---|
| `GET /api/md/status` | — | `{ "box_reachable": bool, "audit": { "ok": bool, "length": int } \| null, "classes": int, "pending_notices": int }`. Always 200; a down box gives `box_reachable:false, audit:null, classes:0, pending_notices:0`. |
| `GET /api/md/switchboard` | — | the box's `GET /v1/switchboard` body, unchanged |
| `PUT /api/md/switchboard/{class}` | JSON `{ "egress"?: bool, "capture"?: bool }`, at least one key. Any other key, including `refine_and_sell`, → `422 not_available_on_hosted` without calling the box (R1). `{class}` matches `^[a-z0-9._:-]{1,253}$` and contains no `..`. | the box's `PUT /v1/switchboard/{class}` body |
| `GET /api/md/notices` | — | the box's `GET /v1/notices` body |
| `POST /api/md/notices/{id}/{action}` | `{id}` a UUID; `{action}` ∈ `enable_egress`, `enable_capture` | the box's answer |
| `GET /api/md/activity?limit=` | `limit` 1–100, default 20 | the box's `GET /v1/activity?limit=` body |
| `POST /api/md/activity/{seq}/undo` | `{seq}` digits | the box's answer |
| `GET /api/md/tracker` | — | the box's `GET /v1/education/tracker-view` body |
| `GET /api/md/coverage` | — | `{ "recorded": [string…], "not_recorded": [string…], "not_covered": [string…] }` — the fixed statements of §5 |
| `GET /api/md/preferences` | — | `{ "display_name": string, "default_device": "iphone"\|"android"\|"windows"\|"mac"\|"", "notify_new_class": bool }` (defaults `"", "", true`) |
| `PUT /api/md/preferences` | the same object; `display_name` ≤ 64 chars, no control characters; unknown key or bad value → `422 invalid_preferences` | the stored object |
| `GET /api/md/devices` | — | `{ "devices": [ { "id": string, "name": string, "kind": "phone"\|"tablet"\|"computer"\|"tv"\|"other", "added_at": RFC 3339 } ] }` ordered by `added_at` |
| `POST /api/md/devices` | `{ "name": 1–64 chars no control characters, "kind": one of the five }`; else `422 invalid_device`; more than 50 devices → `409 too_many_devices` | `201` the created device |
| `DELETE /api/md/devices/{id}` | `{id}` matches `^[a-z0-9]{1,32}$` | `204`; unknown id → `404 not_found` |
| `GET /api/md/export` | — | `{ "preferences": {…}, "devices": […] }` — everything the site itself stores, for the portal's "My data" download |

### 4.3 HTML fragments for htmx (`/ui/…`)

Each returns `text/html`, a fragment with a stable root id, rendered from the same data as the
JSON route. Writes return the refreshed fragment. Form bodies are
`application/x-www-form-urlencoded`.

| Method and path | Root id | Body |
|---|---|---|
| `GET /ui/status` | `md-status` | — |
| `GET /ui/notices` | `md-notices` | — |
| `POST /ui/notices/{id}/{action}` | `md-notices` | — |
| `GET /ui/switchboard` | `md-switchboard` | — |
| `PUT /ui/switchboard/{class}` | `md-switchboard` | `switch=egress\|capture&value=on\|off` |
| `GET /ui/activity` | `md-activity` | — |
| `POST /ui/activity/{seq}/undo` | `md-activity` | — |
| `GET /ui/tracker` | `md-tracker` | — |
| `GET /ui/devices` | `md-devices` | — |
| `POST /ui/devices` | `md-devices` | `name=…&kind=…` |
| `DELETE /ui/devices/{id}` | `md-devices` | — |
| `GET /ui/preferences` | `md-preferences` | — |
| `PUT /ui/preferences` | `md-preferences` | `display_name=…&default_device=…&notify_new_class=on\|off` |

A fragment whose data needs the box, when the box is down, returns 200 with a plain sentence
saying the private service is not answering; it never returns a stack trace or the box URL.
All text from the box or the customer is HTML-escaped.

## 5. Fixed statements (not editable, shown in the page and returned by `/api/md/coverage`)

Every switch and notice shows both halves (Principles 6 and 7 of the original architecture).

`recorded` — for a class with capture on:
1. "Which server was contacted (its name and port)."
2. "When the connection started and ended."
3. "How many bytes went each way."

`not_recorded`:
1. "Nothing inside the connection: no page contents, messages, searches, passwords or form entries."
2. "Not the address of the page you opened, only the server's name."
3. "Nothing at all for a class whose capture switch is off."

`not_covered` — what this hosted service cannot see:
1. "Devices you have not pointed at your private proxy."
2. "A phone's traffic over mobile data; the proxy setting applies to Wi-Fi only."
3. "Apps and devices that ignore the proxy setting, such as many smart TVs and games consoles."

Also fixed, on the page: "Everything starts switched off. A new kind of connection is refused
until you allow it." and "The hosted plan never sells your data."

## 6. Hosting relay — `ANY /v1/customers/{id}/site/{path}`

Bearer `MD_HOSTING_TOKEN`, like every hosting route. Hosting forwards to
`http://md-customer-<id>-site:8090/{path}` adding `X-MD-Site-Token`.

- **Allowlist**, applied with the same normalisation as the management relay (path taken
  undecoded, percent-decoded once, split into segments; any remaining `%`, `\`, `?`, `#`,
  non-printable or non-ASCII character, empty segment, `.` or `..` is refused; the target URL
  is rebuilt from the validated segments): exactly the method and path pairs of §4.1–§4.3.
  The empty path means `GET /`. Anything else → `403 not_relayed`, and the site is not called.
- Query string only on an allowlisted GET, ≤ 512 bytes, characters `A-Za-z0-9_=&.,:%-`.
- Request body ≤ 64 KiB (413 beyond); `Content-Type` forwarded; no other request header is.
- Response: status, `Content-Type` and body passed through; body ≤ 2 MiB (502
  `site_response_too_large` beyond); every other response header dropped.
- Site unreachable or timing out (10 s) → `502 site_unavailable`. Customer purged or not
  found → as the management relay. Customer has no site container yet → hosting creates it
  first (lazy), then relays.

## 7. Portal relay — `/md/{username}` and `/md/{username}/{path}`

- Logged-in **owner only**: `{username}` must be the handle of the session user's live
  container, otherwise 404. Not logged in → `/login?next=…`. No container → the user's next
  step. `GET /md/{username}` (no trailing slash) → 308 to `/md/{username}/`.
- Methods GET, POST, PUT, DELETE. Every non-GET must carry header `X-CSRF-Token` equal to the
  session's CSRF token (constant time), else 403; the header is not forwarded.
- Forwards method, path, query, `Content-Type` and body to the hosting relay. No cookie and no
  other request header is forwarded.
- Response: status, `Content-Type` and body from hosting. The portal adds
  `Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'`,
  `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store`.
  It never passes on `Set-Cookie`.
- Only for `GET /md/{username}/` with a `text/html` answer, the portal replaces every
  occurrence of the literal `__MD_CSRF__` with the session's CSRF token.
- `site.js` (served by the site) configures htmx to send `X-CSRF-Token` from the meta tag on
  every request. There is no inline script anywhere (the CSP forbids it).

## 8. Audit

The box audits switch changes, notice actions and undo, exactly as when they come from the
portal dashboard. The site adds nothing to the box's chain and keeps no log of its own
beyond PocketBase's request log, which must not contain the site token or the management token.
