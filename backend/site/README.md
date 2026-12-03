# backend/site: the per-customer private site

The second container of every activated Tier 0 customer (`md-customer-<id>-site`): PocketBase
with JavaScript hooks, plus one htmx page. Normative contract: `contracts/site/README.md`
(sections 2 to 5 and 8 are what this directory implements; the relays of sections 6 and 7 are
other components).

PocketBase is in front; **the box stays the enforcer**. The site stores only the customer's
preferences and device names (two collections, all API rules locked). Every switch change,
notice action and undo is passed to the box's management API, which enforces default deny and
writes the audit chain. The site never writes box state and never caches it.

## Layout

```
pb_migrations/1794960000_create_site_collections.js   collections `preferences` (one row), `devices`; every rule null (superuser only)
pb_hooks/main.pb.js        the auth middleware (routerUse) and the 31 routes; thin: each handler requires lib/adapter.js
pb_hooks/lib/adapter.js    the only module that touches the request event `e` and $os/$http/toString; guard(), handle()
pb_hooks/lib/auth.js       constant-time token compare
pb_hooks/lib/validate.js   every path parameter, query value and body of contract section 4 (pure)
pb_hooks/lib/escape.js     the one HTML escaper
pb_hooks/lib/box.js        the one client of the box (Bearer MD_MGMT_TOKEN, 5 s timeout, failure -> 502 box_unavailable)
pb_hooks/lib/handlers.js   route logic, free of PocketBase globals (testable with a fake box and store)
pb_hooks/lib/render.js     the page and every fragment (escapes everything; no inline script, handler or style)
pb_hooks/lib/store.js      preferences and devices in PocketBase records ($app)
pb_hooks/lib/fixed.js      the fixed statements of contract section 5, verbatim
pb_public/assets/          htmx.min.js (vendored, 2.0.4), site.css, site.js
test/                      node unit tests (no npm)
```

## Pinned versions and where they come from

| Item | Value | Source |
|---|---|---|
| PocketBase | **v0.40.6** (released 2026-10-23) | https://github.com/pocketbase/pocketbase/releases/tag/v0.40.6 |
| linux amd64 | https://github.com/pocketbase/pocketbase/releases/download/v0.40.6/pocketbase_0.40.6_linux_amd64.zip | |
| sha256 | `0e1f609158ed945f809f8a02ae012aa0427129c66ebb63c1aee76f2c0309373f` | release `checksums.txt` (fetched as text; equals the digest GitHub shows for the asset) |
| linux arm64 | https://github.com/pocketbase/pocketbase/releases/download/v0.40.6/pocketbase_0.40.6_linux_arm64.zip | |
| sha256 | `d22c66ceb67ca92b7d767f36d826e848a276bcfa3c197ead20bf87c42208984f` | release `checksums.txt` |
| htmx | 2.0.4, `pb_public/assets/htmx.min.js`, 50917 bytes | `https://unpkg.com/htmx.org@2.0.4/dist/htmx.min.js` (the portal's `HTMX_SRC`), fetched as a text file |
| htmx sha256 | `e209dda5c8235479f3166defc7750e1dbcd5a5c1808b7792fc2e6733768fb447` | computed on the vendored file; its sha384 `HGfztofotfshcF7+8n44JQL2oJmowVChPTg48S+jvZoztPfvwD79OC/LTtG6dMp+` is htmx 2.0.4's published SRI value |

The PocketBase binary was **not** downloaded by the author of this directory; it is fetched and
verified only inside `docker build` (hard fail on a checksum mismatch). To change version, change
`PB_VERSION`, `PB_SHA256_AMD64` and `PB_SHA256_ARM64` together in the Dockerfile `site` target.

## Build and run

```
docker build -f docker/Dockerfile --target site -t minedefender/md-site:phase1 .
```

Build args: `PB_VERSION`, `PB_SHA256_AMD64`, `PB_SHA256_ARM64` (defaults are the pin above);
`TARGETARCH` is set by BuildKit (`amd64` or `arm64`; anything else fails the build).

Environment (no secret is logged, rendered or returned):

| Variable | Meaning |
|---|---|
| `MD_BOX_URL` | the box's management API, `http://md-customer-<id>:8080` |
| `MD_MGMT_TOKEN` | the box's management bearer token |
| `MD_SITE_TOKEN` | the token every request must carry in `X-MD-Site-Token`; **unset or empty means every request except `GET /api/health` is refused (fail closed)** |

The container listens on `0.0.0.0:8090` (customer network only, no published host port), keeps
its state in the volume at `/pb_data`, runs as the non-root user `pbsite` (uid 10001), and
starts `pocketbase serve --http=0.0.0.0:8090 --dir=/pb_data --publicDir=/app/pb_public
--hooksDir=/app/pb_hooks --migrationsDir=/app/pb_migrations --hooksWatch=false`.
Health: `GET /api/health` (PocketBase built-in, no token).

No superuser is created. PocketBase does not need one to run; the admin UI therefore has
nothing to sign in to and, in any case, `/_/` is behind the token and hosting never relays it.
If someone with the token did open `/_/`, the installer would offer to create the first
superuser: the way to prevent that is the network (no published port, hosting allowlist).

## How requests are protected

* `routerUse` in `main.pb.js` registers one **global** middleware on PocketBase's router. It
  runs for every route of the server: the hook routes below, the admin UI (`/_/...`) and the
  raw API (`/api/collections/...`, `/api/files/...`, `/api/realtime`, `/api/batch`, ...).
  The only exemption is `GET`/`HEAD` of exactly `/api/health`.
* Missing or wrong `X-MD-Site-Token` gives `401 {"error":"unauthorized","message":...}` before any
  handler, any box call or any database access. The compare is a hand-written constant-time
  loop over the longer of the two strings (`lib/auth.js`), never `===` on the secret.
* **Static files.** `pb_public` is *not* served by PocketBase's built-in static handler: PocketBase
  only adds that handler (`GET /{path...}`) when the route is free, and `main.pb.js` registers a
  catch-all `GET /{path...}` that answers `404 not_found`. The three assets are served by the hook
  route `GET /assets/{file}` (name pattern `^[a-z0-9._-]{1,64}$`, no `..`, and an exact whitelist
  of `htmx.min.js`, `site.css`, `site.js`), and `GET /` is rendered by a hook (`GET /{$}`), so both
  sit behind the same middleware.
* Collection API rules are all `null` (superuser only).

## Routes

All 31 registrations are in `pb_hooks/main.pb.js`: the page and assets, the JSON API (`/api/md/...`),
the HTML fragments (`/ui/...`) and the catch-all 404. See `contracts/site/README.md` section 4 for the
tables. Notes on choices the contract leaves open:

* Malformed path parameters answer `422` with `invalid_class`, `invalid_notice_id`, `invalid_action`,
  `invalid_seq`; a malformed or unknown device id answers `404 not_found`; a `limit` outside 1..100
  answers `422 invalid_limit`. None of them reaches the box.
* A body over 64 KiB answers `413 body_too_large`; a wrong `Content-Type` is treated as an invalid body.
* A box answer 400/404/409/422 is passed through with the box's `code` (or a code derived from the
  status) and a fixed plain-words message; the box's own error text is never returned. A box answer of
  5xx, 401, 403, any other status, a timeout, a network error or a non-JSON body is `502 box_unavailable`.
* The `/ui/...` fragments report problems **inside the fragment with status 200** (a banner), so htmx
  swaps them in; the JSON API uses real status codes.
* `PUT /api/md/preferences` accepts a partial object (a missing key keeps its stored value).
* Without JavaScript the page can be read section by section through the plain links in its
  `<noscript>` block; forms (switches, add/remove device, preferences) need htmx for `PUT`/`DELETE`.

## Tests

```
node backend/site/test/run.js        # all unit tests (validate, escape, auth, box, render, handlers)
for f in $(find backend/site -name '*.js' ! -name htmx.min.js); do node --check "$f"; done
```

(`node backend/site/test/*.js` would run only the first file, because the shell expands the glob into
several arguments; `run.js` loads every `*.test.js`.) They need node only, no npm and no PocketBase.
They cover the validators with hostile input, escaping, constant-time compare, the box client's failure
mapping, the rendered fragments (escaping, no inline script or handler or style attribute, relative
URLs, both halves, the fixed sentences) and every handler with a fake box and store, including that
invalid input never reaches the box.

## Manual verification against a real PocketBase

These commands need Docker and a box. They are the base for the integration script.

```sh
# 1. Build.
docker build -f docker/Dockerfile --target site -t minedefender/md-site:phase1 .

# 2. A box to talk to: the md-localdefender image on a private network (build it from the same Dockerfile,
#    target `localdefender`). Use its own required environment; MD_MGMT_TOKEN must equal the value below
#    and MD_MGMT_ALLOWED_CIDRS must include the site container's network.
docker network create site-it
BOX_TOKEN=box-token-for-test
SITE_TOKEN=$(head -c 32 /dev/urandom | base64 | tr '+/' '-_' | tr -d '=')
#   docker run -d --name box --network site-it -e MD_MGMT_TOKEN=$BOX_TOKEN ... minedefender/md-localdefender:phase1

# 3. The site, with a host port bound to loopback FOR THIS TEST ONLY (production publishes none).
docker run -d --name site --network site-it -p 127.0.0.1:18090:8090 \
  -e MD_BOX_URL=http://box:8080 -e MD_MGMT_TOKEN=$BOX_TOKEN -e MD_SITE_TOKEN=$SITE_TOKEN \
  -v site-it-data:/pb_data minedefender/md-site:phase1
until [ "$(docker inspect -f '{{.State.Health.Status}}' site)" = healthy ]; do sleep 1; done

S=http://127.0.0.1:18090; T="X-MD-Site-Token: $SITE_TOKEN"
code() { curl -s -o /dev/null -w '%{http_code}' "$@"; }
```

Expected status codes (`code ...` prints the number):

| Command | Expect |
|---|---|
| `code $S/api/health` | 200 (no token needed) |
| `code $S/` / `code $S/ui/status` / `code $S/api/md/status` / `code $S/assets/site.js` (no token) | 401 each |
| `code -H "X-MD-Site-Token: wrong" $S/` | 401 |
| `code -H "$T" $S/` | 200; body has `<meta name="md-csrf" content="__MD_CSRF__">` and only relative URLs |
| `code $S/_/` , `code $S/api/collections/devices/records`, `code $S/api/settings` (no token) | 401 |
| `code -H "$T" $S/api/collections/devices/records` | 403 (rules locked; superuser only) |
| `code -H "$T" $S/assets/site.js` / `site.css` / `htmx.min.js` | 200; content types `text/javascript`, `text/css`, `text/javascript` |
| `code -H "$T" $S/assets/other.js`, `$S/assets/..%2fsite.js`, `$S/assets/%2e%2e%2f%2e%2e%2fetc%2fpasswd`, `$S/nothing` | 404 |
| `curl -H "$T" $S/api/md/status` | 200 `{"box_reachable":true,"audit":{"ok":true,"length":N},"classes":N,"pending_notices":N}` |
| `curl -H "$T" $S/api/md/switchboard` , `/api/md/notices`, `/api/md/tracker` | 200, the box's bodies |
| `curl -H "$T" "$S/api/md/activity?limit=5"` / `?limit=0` / `?limit=101` / `?limit=x` | 200 / 422 / 422 / 422 (`invalid_limit`) |
| `curl -H "$T" $S/api/md/coverage` | 200 with the nine fixed statements |
| `curl -X PUT -H "$T" -H 'Content-Type: application/json' -d '{"refine_and_sell":true}' $S/api/md/switchboard/a.com` | 422 `not_available_on_hosted`; the box's audit length is unchanged |
| the same with `{}` / `{"egress":"yes"}` / class `A` / class `a..b` | 422 (`invalid_switch_patch` / `invalid_switch_patch` / `invalid_class` / `invalid_class`) |
| make the box see a host (through its proxy), then `curl -X PUT -H "$T" -H 'Content-Type: application/json' -d '{"egress":true}' $S/api/md/switchboard/<class>` | 200 the box's answer; `/api/md/status` audit length grows by one |
| `curl -X POST -H "$T" $S/api/md/notices/<uuid>/enable_capture` ; with a bad uuid ; with action `enable_refine_and_sell` | 200 or the box's 404 `not_found` ; 422 ; 422 |
| `curl -X POST -H "$T" $S/api/md/activity/<seq>/undo` ; `.../abc/undo` | 200 ; 422 |
| `curl -X PUT -H "$T" -H 'Content-Type: application/json' -d '{"display_name":"Sam","default_device":"mac","notify_new_class":false}' $S/api/md/preferences`, then `GET` | 200 the stored object, then the same |
| the same with `display_name` of 65 chars / `{"x":1}` / `default_device:"linux"` | 422 `invalid_preferences` |
| `curl -X POST -H "$T" -H 'Content-Type: application/json' -d '{"name":"Den TV","kind":"tv"}' $S/api/md/devices` | 201 `{id,name,kind,added_at}` |
| `GET /api/md/devices` ; `DELETE /api/md/devices/<id>` ; `DELETE` again ; `DELETE /api/md/devices/..` | 200 ; 204 ; 404 ; 404 |
| `POST /api/md/devices` 51 times | the 51st is 409 `too_many_devices` |
| `GET /api/md/export` | 200 `{"preferences":{...},"devices":[...]}` |
| `curl -H "$T" $S/ui/status` (and `/ui/notices`, `/ui/switchboard`, `/ui/activity`, `/ui/tracker`, `/ui/devices`, `/ui/preferences`) | 200 `text/html`, root ids `md-status`, `md-notices`, `md-switchboard`, `md-activity`, `md-tracker`, `md-devices`, `md-preferences` |
| `curl -X PUT -H "$T" -H 'Content-Type: application/x-www-form-urlencoded' -d 'switch=egress&value=on' $S/ui/switchboard/<class>` | 200 fragment `md-switchboard` with "Saved." |
| `curl -X POST -H "$T" -H 'Content-Type: application/x-www-form-urlencoded' -d 'name=Mum%27s+phone&kind=phone' $S/ui/devices` | 200 fragment `md-devices`, the name escaped as `Mum&#39;s phone` |
| `docker stop box`, then `curl -H "$T" $S/api/md/status` ; `.../api/md/switchboard` ; `$S/ui/notices` | 200 `{"box_reachable":false,"audit":null,"classes":0,"pending_notices":0}` ; 502 `box_unavailable` ; 200 fragment "The private service is not answering right now." (no URL, no token in the body) |
| `docker logs site \| grep -c "$SITE_TOKEN\|$BOX_TOKEN"` | 0 |
| a body of 70000 bytes to `PUT /api/md/preferences` | 413 `body_too_large` |

Clean up: `docker rm -f site box; docker volume rm site-it-data; docker network rm site-it`.

## PocketBase API facts used (v0.40.6) and what is not confirmed

See the author's report for the line-by-line list. In short: hooks load from `pb_hooks/*.pb.js` in
filename order; each handler runs in an isolated scope, so shared code is `require`d inside the
handler as `require(`${__hooks}/lib/x.js`)` (`__hooks` is a global); routes via `routerAdd(method,
path, handler)`, global middleware via `routerUse`; request data via `e.request.pathValue`,
`e.request.header.get`, `e.request.url.query().get`, `toString(e.request.body)`; answers via `e.json`,
`e.html`, `e.blob`, `e.noContent`; outbound HTTP via `$http.send` (timeout in seconds, throws on timeout
or network error); `$os.getenv`, `$os.readFile`; records via `$app.findRecordsByFilter`, `new Record`,
`$app.save`, `$app.delete`, `$app.countRecords`; migrations via `migrate((app) => ...)` with
`new Collection({...})`. The JavaScript engine is goja (ES6 subset, no async/await, no fetch); the
hooks are written in ES5 style.
