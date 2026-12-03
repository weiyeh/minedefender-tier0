# Tier 0 feedback loop: design

Status: **proposed by Claude, revision 30 of 2026-12-02, not yet accepted by the owner and
not built.** Scored against `2026-12-02_tier0-loop-rubric.md`. Work orders are in
`2026-12-02_tier0-loop-work-orders.md`. Where this differs from sections 3 to 5 of
`tier0-road-to-production.md`, this document wins.

Marks: **(checked)** = read from this repository or this host on 2026-12-02 by the author or
an independent reviewer. **(to verify, WO-n)** = believed; the named work order checks it
before relying on it, and the fallback is stated.

Scoring history is in the rubric file. Section 15 maps the findings of rounds 2 to 7 to this
revision. Section 16 is the ease-of-use standard (rubric C13).

Words used:

- **Loop home**: `~/.local/share/md-loop/`, outside the repository.
- **Pinned**: installed in `~/.local/lib/md-loop/` by the owner from the `live` branch, and
  never read from a branch an AI session can write.
- **`live`**: the git branch that always points at the commit running in production.
  **`main`** is where supervised development is merged by the owner. The loop never
  changes `main`.
- **Build set**: the approved changes being built and released together. One at a time.
- **Export**: a fresh copy of one commit's files (`git archive`), made by a pinned script.
  Programs written by an AI session run only against exports, never in a worktree.
- **uid**: the loop's own key for an item: the first 16 hex characters of SHA-256 over the
  portal's `id`, `created_at` and `reporter`. Every file and link in the loop home uses it.

## 1. Owner's rulings

| # | Ruling | Date |
|---|---|---|
| O1 | Feedback from production is handled by an n8n workflow | 2026-12-02 |
| O2 | The owner approves all changes in a batch before any change is built | 2026-12-02 |

Standing: commit, push and production release only on the owner's word. For the loop, the
owner's batch approval is that word for commits on a set's branch, and the owner's release
approval is that word for moving `live`; the loop never pushes and never commits to `main`
(`CLAUDE.md` gains a line saying so, G12). Also standing: live payment keys
are never handled by an agent; nothing of a customer's is deleted without the customer's
request; no test, scenario or assertion is weakened or removed.

## 2. The loop

| # | Step | Who acts | Waits for a person | Output |
|---|---|---|---|---|
| 1 | Submit | User | | Row in `portal.db`; page says "Received" |
| 2 | Pull | `loop-tick`, started by n8n every 2 minutes | No | Item file |
| 3 | Triage | AI session with no tools | No | Triage file |
| 4 | Alert | `loop-tick` | No | Desktop notice for class A, with no feedback text |
| 5 | Propose | AI session, read-only; daily at 07:00 and on request | No | A batch |
| 6 | **Batch approval** | **Owner** | **Yes** | Approval record |
| 7 | Replies | `feedback-reply` | No | User sees status and reply |
| 8 | Build, then review, one change at a time | AI build session; AI review session of another model | No | Commits on the set's branch; verdicts |
| 9 | Candidate | `release candidate`, in the staging machine | No | Images; staging verdict; report |
| 10 | **Release approval** | **Owner** | **Yes** | Approval record |
| 11 | Deploy | `release promote` | No | New version live; previous release kept |
| 12 | Close | `feedback-close` | No | Items "Released"; "What's new" entry; release log line; `live` moved |
| 13 | Weekly review | Owner, in an ordinary supervised session; the AI is given only `loop-metrics` output and the template, never item text | Yes | Dated note in `kb/` |

## 3. Where things run

| Place | Runs | Never has |
|---|---|---|
| Production host | The compose stack; an ops listener on loopback | Source code, AI sessions |
| Development machine, owner's account | n8n, pinned loop scripts, AI sessions, loop home, the two SSH keys | A port open to the network |
| Gate sandbox (container, no network) | Build, lint and tests of a set's branch | Secrets, home directory, Docker socket |
| Staging machine (virtual machine, no outbound network) | Image builds, the staging stack, journey tests | Secrets, the owner's files, the owner's Docker |
| Link to production | SSH from the development machine, two restricted accounts | A public `/ops` address |

**Rule the layout enforces:** code written by an AI session runs only in the gate sandbox
and the staging machine until the owner has approved the release. It never runs as the
owner on the development machine.

n8n pulls because production cannot start anything on the development machine without an
inbound connection. n8n's role is small on purpose: it starts one pinned script on a
schedule and keeps a run history. It makes no HTTP request, holds no credential, has no
webhook or form node, and saves no execution data.

## 4. Portal and hosting changes

Section 4 changes `contracts/portal/README.md` and `contracts/hosting/README.md` (checked:
the portal contract lists every table, audit event and route). All of it needs one ruling
before building (gap G10).

### 4.1 Tables (portal migration 7; checked: 7 is the next free number)

`feedback`

| Column | Type | Notes |
|---|---|---|
| `id` | INTEGER PRIMARY KEY AUTOINCREMENT | |
| `rev` | INTEGER NOT NULL UNIQUE | From `feedback_meta.next_rev`, in the same transaction as every insert or update |
| `user_id` | TEXT NULL | (checked: `users.id` is TEXT.) NULL after deletion |
| `reporter` | TEXT NOT NULL | First 16 hex characters of HMAC-SHA3-256(`MD_FEEDBACK_PSEUDONYM_KEY`, user id). Kept after deletion: it is not reversible without the key and is what lets the loop recognise the row after a restore. |
| `page_path` | TEXT NOT NULL | Path only, at most 200 characters; or the word `site`. `''` after deletion |
| `kind` | TEXT NOT NULL | `problem`, `confusing`, `idea`, `praise`, or `unsure` when the user chose none. `''` after deletion |
| `prompt` | TEXT NOT NULL DEFAULT `''` | `''` or `hardest` |
| `text` | TEXT NOT NULL | 1 to 4000 characters. `''` after deletion |
| `app_commit` | TEXT NOT NULL | Build commit |
| `user_agent` | TEXT NULL | Only if the box was ticked. NULL after deletion |
| `status` | TEXT NOT NULL | `received`, `planned`, `later`, `declined`, `answered`, `released_new`, `released` |
| `reply` | TEXT NOT NULL DEFAULT `''` | At most 1000 characters. `''` after deletion |
| `release_tag` | TEXT NULL | |
| `reply_seen_at` | TEXT NULL | When the user last opened "My feedback" after the latest reply. NULL after deletion. Never sent on the ops channel. Changing it does not take a new `rev`. |
| `created_at`, `updated_at`, `deleted_at` | TEXT | ISO-8601 UTC; `deleted_at` NULL while live |

`feedback_meta`: one row: `next_rev` INTEGER; `epoch` TEXT (32 random hex characters, set
when the row is created); `maintenance` INTEGER; `loop_owner` TEXT NULL.

`feedback_quota`: `user_id`, `day` (UTC date), `n`; primary key (`user_id`, `day`).
Incremented on every accepted submission, never decremented, so deleting does not reset the
daily limit. A count only; rows for earlier days are removed at the first submission of each
UTC day, so nothing about a user's feedback outlives the day except what 4.5 names.

`releases`: `tag` TEXT PRIMARY KEY, `name` (the plain name shown to customers, for example "2 December update"; a second release on one day is "2 December update, 2"), `released_at`, `notes` (plain text, at most 2000
characters), `feedback_ids` (JSON array), `withdrawn_at` TEXT NULL.

Deletion is an UPDATE in application code that blanks the row as shown and takes a new
`rev` (checked: the migration runner rejects the whole words DELETE and DROP in migration
SQL only).

### 4.2 Pages for users

All of these exist only when the feature is on (4.4, first line); when it is off the links
are not shown and the addresses answer 404. `layout` and `error_page` take no state
(checked), so they always emit a marker comment (`<!--md-feedback-user-->` in `layout` when
a user is present, `<!--md-feedback-any-->` in `error_page`). When the feature is on, a
response layer registered with the router replaces the marker with the link; when it is off
the layer is not registered and the comment stays.

| Address | Behaviour |
|---|---|
| "Feedback" link in `views::layout` | A plain link to `GET /feedback`, shown to logged-in users (checked: `layout` has no path parameter and 30 callers, and does not always have a CSRF token). |
| Error pages | `error_page` renders with no user (checked). It shows "Tell us what went wrong", a link to `GET /feedback`, to everyone. |
| Private-site pages | Served from the customer's own container without the portal's layout, with `Referrer-Policy: no-referrer` (checked, `site.rs`). The site's page template gets a fixed link to the portal's `/feedback?src=site`. It reaches existing customers only after G1. |
| `GET /feedback` | Not logged in: to login, then back here with the `src` and `q` parameters kept (checked: today the login redirect keeps the path only, so this address is handled as a special case). Form: one large text box first; then an optional choice of kind, labelled in plain words (16.3), which may be left alone; the unticked browser-type box; a hidden page address; the notice of 4.5. The page address is the `Referer` header's path if it is same-origin and is not `/login` or `/feedback`; `site` if `src=site`; otherwise empty. With `?q=hardest` the heading is "What was the hardest part of setting up?" and `prompt` is `hardest`. On POST the hidden values are not trusted: a page address that is not a path of at most 200 characters or the word `site` is stored as empty; a `prompt` other than `hardest` is stored as empty; a kind other than the four is stored as `unsure`; the browser type is cut to 300 characters. |
| `POST /feedback` | CSRF checked in the handler (checked: `check_csrf`). On a refused field the form is shown again with the text kept and one line saying what to fix: empty text, more than 4000 characters. A failed CSRF check with a valid session shows the form again, text kept, "Please send again". No valid session: a page showing the text read-only with "Your session has ended. Copy your text, log in and send it again." The 21st accepted item of the UTC day is refused with "You have reached today's limit of 20; please try again tomorrow", text kept. On success: "Received. Thank you. We read every message." and a link to "My feedback". |
| `GET /account/feedback` | The user's items: date, kind, text, status in words with its one-line meaning (16.3), reply, release. Opening it marks the replies as seen. |
| New-answer notice | While a reply is unseen, the "Feedback" link on every page reads "Feedback (1 new answer)" with the count, so nobody has to go and look. |
| `POST /account/feedback/{id}/delete` | Blanks the row; only the item's owner, otherwise 404 |
| `GET /whats-new` | Entries from `releases` that are not withdrawn, newest first; public |
| `/account/data/account.json`, `everything.json` | Gain `connected_at`, `setup_done_at`, `pages_done_at` and `needed_help`, and a `feedback` array of the user's items that are not deleted (checked: fields are added one by one; tests check keys are present; `format_version` stays 1) |
| One-time question | On the last onboarding page, and on the first dashboard visit at least 7 days after activation: one line with a link to `/feedback?q=hardest`. Each shown once, tracked by two nullable timestamp columns on `onboarding` (added by migration 7, with the feedback tables). |
| Setup done, and the help question | Migration 7 also adds to `onboarding`: `connected_at`, `setup_done_at`, `pages_done_at` and `needed_help` (NULL, 0 or 1). `connected_at` is set the first time the portal's connection check sees a connection from the customer's device (checked: `verify_state`, `handlers.rs:609`, used by onboarding step 2 and the device page; the dashboard also runs it on each view until the column is set). At that moment the device has reached the customer's proxy, but nothing loads yet: every kind of connection starts switched off, and the customer must switch the first one on from a notice on the dashboard (checked: the help text says "Nothing loads after I set the proxy. That is expected the first time"). `setup_done_at` is therefore set the first time, after `connected_at`, that the customer switches a connection's egress on, whether from a notice or from the switchboard (checked: `notice_action`, `handlers.rs:742`, action `enable_egress`; `switch_toggle`, `handlers.rs:717`): that is a device that can browse. Switching on capture alone does not count, because it lets nothing through. Neither is ever reset. `pages_done_at` is set the first time the last onboarding page is reached; it is kept apart because "Next" is always offered (checked, `handlers.rs:649-672`). The first time the dashboard is shown after `setup_done_at` is set, it asks once, with two buttons and a way to skip: "Did someone help you set this up?" Yes / No. |

Status in words: `received` "Received"; `planned` "Planned"; `later` "Noted for later";
`declined` "Not planned"; `answered` "Answered"; `released_new` "Released for new accounts;
existing accounts will follow"; `released` "Released in the <name>", where the name is the
release's plain name, never its tag. An item whose kind is `unsure` shows no kind.

### 4.3 Page for the administrator

`GET /admin/feedback`: a read-only list, 50 per page. Status and replies are set only
through the ops channel, so every reply has passed the owner's batch approval.

### 4.4 Ops listener

The feedback feature is on when `MD_FEEDBACK_PSEUDONYM_KEY` is set (at least 32 characters,
otherwise the portal refuses to start). The ops listener is a second listener, enabled only
when `MD_OPS_BIND` is set, serving only `/ops/*` (checked: the portal binds one plain-HTTP
listener in `main.rs` and cannot tell how a request arrived, so "HTTPS only" cannot be
enforced on a shared listener).

| Route | Token | Behaviour |
|---|---|---|
| `GET /ops/feedback?after_rev=<n>&limit=<m>` | read | `{epoch, rows}`: rows with `rev > n`, ascending, at most `m` (default and maximum 100). Never a `user_id`. Includes blanked rows. |
| `POST /ops/feedback/{id}` | write | Body: `created_at`, `reporter`, `expect_rev`, `status`, `reply`, `release_tag`, optional `allow_back`. `created_at` or `reporter` differ from the row's: 409 `identity` (the id now belongs to another item). `rev` differs from `expect_rev`: 409 with the current row. Deleted item: 410. Refused with 422 unless `allow_back` is true: any move to `received`; any move from `released` or `released_new` to a status other than `released`. Every other move is allowed. Otherwise applied; new `rev` returned. |
| `POST /ops/feedback/{id}/blank` | write | Body: `created_at`, `reporter`; a mismatch is 409 `identity`. Blanks the row exactly as a user's deletion does. Used only to repeat a user's deletion after a restore (below). Already blank: 200, nothing changed. |
| `PUT /ops/releases/{tag}` | write | Creates the entry, with its plain name. Same tag, same body: 200, nothing changed. Same tag, different body: 409. |
| `POST /ops/releases/{tag}/withdraw` | write | Sets `withdrawn_at`; repeating changes nothing |
| `POST /ops/maintenance` | write | Body `on` or `off`. Stored in `feedback_meta`. While on, `/signup` and `/activate` show "Back in a few minutes" and start nothing. The portal first tells hosting (4.7); if that call fails the answer is 502 and the portal's flag is not changed, unless the body carries `hosting_down: true`, in which case the portal sets its own flag, answers 200 with `hosting: unreachable`, and audits it. That form is used only by `md-deploy maintenance` (11.3 step 2) when hosting did not answer it directly, which happens in a rollback or in a promote the owner started with `--hosting-down`. |
| `PUT /ops/loop-owner` | write | Body: machine id, optional `force`. Sets it if empty or equal. Another value: 409 unless `force` is true. |
| `GET /ops/status` | read | `epoch`, release tag, build commit, maintenance flag, `loop_owner`, hosting's `in_progress` (4.7; `null` if hosting is unreachable), `active_users_7d` (accounts with a session row created in the last 7 days; checked: `sessions.created_at` exists), applied migrations of the portal store as version and hash, `now` (production's clock, UTC), `published_slots` (the names, never the text, of the page-text slots that have a text published through the content editor), and `setup`: for accounts activated in the last 7 days, how many there are, how many have `connected_at`, how many have `setup_done_at`, how many have only `pages_done_at`, the median minutes from `activated_at` to `setup_done_at`, and how many answered the help question Yes and No (checked: `subscriptions.activated_at` exists; the new columns are in 4.2) |

- Tokens: `MD_OPS_READ_TOKEN`, `MD_OPS_WRITE_TOKEN`; each at least 32 characters; they must
  differ; compared in constant time; if `MD_OPS_BIND` is set and either is missing the
  portal refuses to start. No or wrong token: 401. Read token on a write route: 403.
- Audit: every write call adds a `portal_audit` row. Reads add one row per UTC day with
  the count.
- In compose, the ops port is published on the production host as `127.0.0.1:8001` only.

**Why writes are safe to repeat.** A repeated or replayed call carries a stale `expect_rev`
and gets 409 with the current row; the client compares that row with what it meant to write
and treats "already so" as done; otherwise it retries once with the new `rev`. 410 is
treated as done.

**Why the cursor loses nothing** (checked: one SQLite connection behind a mutex in `Store`,
so taking a `rev` and committing are serialised). A row that changes during a pull gets a
higher `rev` and is returned again; the client keeps the highest `rev` per `id`. The client
writes each page's item files, syncs them, then saves the cursor for that page. A code
comment at the query says this must be revisited if the portal ever uses more than one
connection.

**Restore.** `restore.sh` sets a new `epoch`. A client that sees a new epoch:

1. Sets its cursor to 0 and pulls everything.
2. Computes each returned row's uid. (A restore winds SQLite's id counter back, so an id
   alone can come to belong to a different item; the uid cannot, and ops writes carry
   `created_at` and `reporter` so a write meant for a lost item can never land on another
   user's.) A local item whose uid was not returned is marked `lost-on-restore` and its
   text, triage and replies are erased. A returned row with an unknown uid is a new item.
3. For a matched item that is a tombstone locally and has text on production: calls
   `/blank`. The user's deletion wins.
4. For every other matched item: sends its last approved status and reply again, with
   `allow_back`.

A deletion made after the loop's last pull and before production was lost is not known to
the loop. To cover it, the portal also appends every deletion (id, `created_at`,
`reporter`, time) to a plain file `feedback-deletions.log` in its volume, and `restore.sh`
blanks every row listed in the newest copy of that file it can find (the volume's own, else
the newest backup's) before the portal starts. It does so by running the portal image's own
command `md-portal feedback-blank --from-log <file>`, so there is one implementation of
blanking and each blanked row takes a new `rev`. Only if the volume itself is destroyed can
deletions made since the last nightly backup and never pulled reappear; `restore.sh` prints
that window, and section 9.4 states it.

### 4.5 What the user is told

On the form, in these words until counsel changes them:

> We send what you write here. We also send the address of the page you came from and the
> version of the site. If you tick the box, we send the type of browser you use. We do not
> send what was on the page. Your feedback is linked to your account so that we can answer
> you. The MineDefender team reads it. An AI assistant also reads it and helps us sort
> feedback and prepare fixes. The assistant is Claude, made by Anthropic. You can see and
> delete your feedback at any time under "My feedback". When you delete feedback, we erase
> your words, the page address and the link to your account. We keep only a coded marker so
> that the deletion is remembered. The marker does not identify you to anyone reading it.
> Copies in backups expire within 30 days.

Every sentence of the notice is within the limits of 16.2, and the notice is one of the
texts `plain-check` is run on.

Sending feedback text to an AI provider is the owner's decision (gap G11). Until it is ruled
on, triage and propose do not run and the owner reads feedback on `/admin/feedback`.

### 4.6 Release identity

Every image gets at build time: the environment variable `MD_BUILD_COMMIT`, and a label
`md.content` holding the SHA-256 of that service's binary and static files, computed in the
build stage. After the build, the release script computes each image's **content id**: the
SHA-256 over that label, the id of the base image it was built from, and the image's
configuration (`docker inspect`, with `MD_BUILD_COMMIT` and the labels removed). The commit
differs in every release; the content id changes only when the program, its static files,
its base image or its image settings changed. Content ids are recorded in `release.env`. The portal gets `MD_RELEASE_TAG` from compose. `/healthz` of every
service gains `commit`; the footer shows its first 12 characters to administrators only,
since customers are shown no codes (16.2) (checked: today `/healthz`
reports only the crate version).

### 4.7 Hosting

(checked: the portal writes its container row only after hosting's provision call returns,
and the private site is created lazily on a visit, so the portal cannot see work in
progress.) Hosting gains:

- a counter of provision and site-creation operations in progress (and, once G1 is built,
  customer upgrades), shown in `/v1/capacity` as `in_progress`;
- `POST /v1/maintenance` (`on`, `off`), **stored in `hosting.db`** (a one-row settings
  table, hosting's next migration) so it survives hosting being replaced. While on, new
  provision and site-creation requests get 503 `maintenance`; running ones finish;
- at startup, a warning per row left in `provisioning` for more than 10 minutes, counted in
  `/v1/capacity` as `stuck_provisioning`. Report only.
- `MD_PROXY_BIND_IP` (WO-02).

## 5. The development machine

### 5.1 Layout

| Path | Holds |
|---|---|
| Repository `scripts/`, `ops/` | Sources of loop scripts, n8n workflow, schemas, prompts, gate, staging and deploy definitions. Committed. |
| `~/.local/lib/md-loop/` | Pinned copies. Everything the loop executes is read from here. |
| Loop home, mode 0700 | `items/`, `triage/`, `replies/`, `corrections/`, `batches/`, `changes/`, `sets/`, `approvals/`, `releases/`, `worktrees/`, `exports/`, `views/`, `log/`, `backlog.md`, `RELEASES.md`, `cursor`, `machine-id`, `prod.env` |
| `prod.env` in the loop home, mode 0600 | Production's two ops tokens, the address of the production host, and the deploy transport with, for `local`, the name of the local "production" project in `MD_PROD_PROJECT` (35.3). Never passed to a container. |
| `.env` in the main checkout, mode 0600 | The local stack's own secrets, including its own, different, ops tokens. No session can read it (section 8). |

The loop home is outside every checkout, so a session confined to a checkout cannot see
users' words, approvals or tokens. It must be on ext4 (gap G2). File formats shared between
scripts are fixed by JSON schemas in `ops/schemas/` (item, triage, correction, batch,
change, set, approval, release).

### 5.2 n8n

- Upgraded to the newest 1.x before first use (checked: 1.74.3 is installed; to verify,
  WO-12: the release date and security notes of the version installed).
- A systemd user service: absolute `ExecStart`; `PATH` including the nvm node directory;
  `N8N_USER_FOLDER` beside the loop home (checked: today's folder links to an unmounted
  external disk; it is left alone); **`N8N_LISTEN_ADDRESS=127.0.0.1`** (checked in the
  installed package: this, not `N8N_HOST`, is the bind address, and its default is all
  interfaces); execution data saving off; diagnostics off; public API off; community
  packages off. The owner sets the owner account's password at first start.
- One workflow, exported to `ops/n8n/loop.json`: a 2-minute schedule runs the pinned
  `loop-tick`; a 07:00 schedule runs it with `--propose`. If the tick exits with an error
  the workflow runs the pinned `loop-alert`, which counts consecutive failures and raises a
  desktop notice at the fifth and then once an hour.
- The owner enables lingering once (gap G7).

### 5.3 `loop-tick`

Runs under `timeout 100`. In order: lock (skip if a live tick holds it); stop with a notice
if free disk is under 5 GB; check `loop_owner` is this machine; pull; start a triage job per
untriaged item; alert on new class A; advance the build set by one step if no job is
running (form a set, build, review, or candidate: section 10); once a day `loop-clean` and
`loop-backup`; print one status line.

- SSH calls use `ConnectTimeout=10`, `ServerAliveInterval=5`, `ServerAliveCountMax=2`; HTTP
  calls `--max-time 20`.
- Jobs run detached under `systemd-run --user` with `RuntimeMaxSec` and output to a file in
  the loop home's `log/`, not the journal (to verify, WO-12; fallback: `timeout` under
  `setsid`, same log file).
- Scripts never write item text, paraphrases or replies to a log.
- Pull and triage carry no intent marker: an interrupted pull or triage simply runs again
  at the next tick. Approved replies and a release's close that could not be sent are kept
  as pending and sent again at each tick until production answers.
- `loop-tick --propose` runs the same steps and then `feedback-propose`.
- One lock file guards all loop state. The tick and every owner command take it; an owner
  command waits up to 120 seconds and then says the loop is busy.
- Once a day the tick stores `/ops/status` (including `active_users_7d`) in the loop home's
  `log/`, runs `md-deploy status` and raises a desktop notice if production's last good
  backup is older than 26 hours or `loop-backup` failed.
- `loop-status` prints one section per kind of state by running the hooks in `status.d/`.
- The machine is registered as loop owner once, by the owner running `loop-register`;
  `loop-register --force` replaces a lost or retired machine.

## 6. Classes, states and what the user sees

### 6.1 Classes

| Class | Meaning | Where it goes |
|---|---|---|
| A | Broken, or blocks setup | Alert at once; a batch of one |
| B | Confusing wording or layout | The daily batch, as a proposed change |
| C | Idea or larger change | The daily batch as a reply only ("Noted for later"), and a line in `backlog.md` holding the item id, area and class only. Built only if the owner picks it: `feedback-propose --backlog <item>` proposes it as a change in a batch of its own, and on approval its items move from `later` to `planned`. |
| D | Touches consent, payment, the audit chain, legal text, `contracts/`, a customer container, a protected path (8.5), or needs an existing test changed | Proposed in state `needs-ruling`; listed in the batch's "Needs a ruling or a person" table. It cannot be approved for building. The owner answers it with `--hold` (reply sent, status `later`, change stays `needs-ruling`), `--defer` or `--reject`. |
| N | Nothing to change: praise, thanks, or a question the reply answers | The daily batch, as a reply only ("Answered") |

`kind` is what the user chose; class is what triage decides.

### 6.2 Change (one file per change, with a `history` list of state and time)

| State | Next | Set by |
|---|---|---|
| `proposed` | `approved`, `deferred`, `rejected` | `batch-approve` (owner) |
| `needs-ruling` | At any time `deferred` or `rejected`, by `batch-approve` or later by `change-reject`. After the owner's ruling, one of: `proposed`, by `feedback-propose --change <id> --ruling <R>`, when the loop can build it; `supervised`, by `change-supervise <id> --ruling <R>`, when it touches a protected path or an existing test and must be built as a supervised work order. The ruling's number is recorded in the change file. | Owner |
| `supervised` | It stays `supervised` while a candidate that names it with `--changes` runs, and becomes `staged` when that candidate's staging has passed (11.2 step 10), then `live` at close like any other change; while a release that names it is open, `change-reject` refuses it; or `deferred`, `rejected` by `change-reject`. A supervised change that is withdrawn (`release-reject`) or rolled back returns to `supervised`, never to `approved`: it is not for the AI build queue. | Owner |
| `approved` | `building`, when the change's turn comes in a build set; or `rejected` by `change-reject` | `loop-tick`; owner |
| `building` | `built`, `build-failed`, `session-failed`; or `approved` when the set is parked | `change-build`, `set-park` |
| `built` | `reviewed`, `review-failed`, `session-failed` (review stopped by a limit, or its output failed the schema; a retry runs the review only); or `approved` when the set is parked | `change-review`, `set-park` |
| `reviewed` | `staged`, `withdrawn`; or `approved` when an earlier change of the set is withdrawn or the set is parked | `release candidate`, `set-park` |
| `staged` | `live`; or, by `release-reject`, `withdrawn` (a loop-built change) or `supervised` (a supervised one); or, by a `rollback` once close has begun (11.4), `rolled-back` or `supervised` | `release promote`, owner, `rollback` |
| `live` | `rolled-back` (a loop-built change) or `supervised` (a supervised one) | `rollback` |
| `session-failed`, `build-failed`, `review-failed`, `withdrawn`, `rolled-back` (changes built by the loop; a supervised change returns to `supervised` instead) | For a change whose review ended `session-failed` and that is still in its set: `built`, and the review runs again (owner runs `change-retry`; section 10 item 2). Otherwise `approved` (owner runs `change-retry`, with `--approve-harder` when the owner accepts that the change makes a first-time task harder, 7.1); `rejected` (owner runs `change-reject`); or `supervised` (owner runs `change-supervise <id>`: the change is handed to supervised work, and its items stay "Planned") | Owner |
| `rejected`, `deferred` | none | Terminal. A deferred change returns only as a new proposal. |

A change also records `reach`: `all`, or `new-accounts` while existing customers' containers
do not have it (set by `release candidate`, by the rule in 11.2 step 9).

### 6.3 Release (one file per release tag)

`candidate-running` → `candidate-ready` or `candidate-failed` → (`release-approve`)
`approved` → `promoting` → `closing` → `live`; or `promote-failed`; or `rollback-stopped`.
Also `superseded`. Also `rejected`
(`release-reject`) and `rolled-back`. `closing` means the deploy is verified and close is
not finished: its steps are sent again at each tick until done (each is safe to repeat),
and `loop-status` shows it.

- `candidate-failed` always records a reason: approval check, gate on the tip, "regression failed" (35.6; `release resume` runs it again), burned
  migration, staging machine did not start, time limit, branch does not contain `live`, "staging failed" (a supervised candidate
  only, 11.2 step 8), "base moved" (section 10 item 2c; for this reason `release resume`
  refuses and the answer is `release-reject`), or
  "no single change fails" (the tip fails and every change's commit passes alone). The set
  stays open. The owner runs `release resume <tag>` to try again, or `release-reject <tag>`.
- `promote-failed` (load or backup failed, or the deploy failed and rolled back by itself,
  before close; maintenance is off afterwards, except for the baseline, 11.3 step 7, where
  it stays on until a promote succeeds or the owner rejects the release, which turns it
  off): the set's changes stay `staged`.
- `superseded`: a candidate whose staging failure was traced to one change (11.2 step 8).
  It is finished. `release resume` and `release-reject` refuse it. Nothing later changes
  it, not even a movement of `live`. `loop-status` shows it once, as history, not as open.
  Section 10 item 8 does not count it. The set it belonged to carries on, and the owner
  acts on that set with `set-park`, or on the set's next candidate.
- `rollback-stopped`: a rollback, automatic or started by the owner, that itself stopped or
  failed (row 13 of section 12). Maintenance stays as the rollback left it: on, unless the
  rollback had already turned it off and stopped while undoing the close. `loop-status` shows it first. Only
  `rollback <tag>` again, `rollback <tag> --force` (the owner's decision to skip the wait on
  `in_progress`) or `release resume <tag>` is accepted for that release. When the rollback
  then completes, the release becomes `promote-failed` or `rolled-back` as it would have.
- From `promote-failed` the owner runs `release promote <tag>` again (the approval still
  holds while the hashes match) or `release-reject <tag>`. A release that is `rolled-back`
  is finished: 11.4 says what became of its changes.
- `release-reject <tag>` is allowed from `candidate-failed`, `candidate-ready`, `approved`
  and `promote-failed`. For a supervised release its `staged` changes return to `supervised` and
  nothing else changes. For a set's release: the set's `staged` and `reviewed` changes become `withdrawn`; any
  other change still in the set returns to `approved`
  at the head of the queue, after a running job has ended; then the set's branch
  and worktree are removed, the set is closed. The owner then retries or rejects each
  change.

**Intent markers** apply to change steps and release steps only. Each such script writes an
`intent` before acting and clears it after. `loop-status` shows an unfinished one as
"interrupted", and nothing in that set continues until the owner runs `change-retry <id>`
(for a build or review: the worktree is reset to the commit before the change, cleaned, and
the change is built again in its place in the set) or `release resume <tag>` (for candidate, promote, rollback or
close), or `release upgrade-customers <tag>` (for a customer upgrade run, which is an
intent-marked step like the others). `release resume` runs the interrupted step again from its start; each step is safe
to repeat (11.3). AI steps are never re-run automatically.

### 6.4 Item

Local states: `new` → `triaged` or `needs-person`; `needs-person` → `triaged` when the owner
runs `feedback-triage-set <id> --class --area --paraphrase`; `triaged` → `proposed` when it
appears in a batch; then the status below; `deleted` at any point, terminal;
`lost-on-restore`, terminal.

An item links to zero or more changes. Several items about one problem link to one change;
each keeps its own replies.

**What the user sees is derived, by the first row that applies:**

| # | Condition | Status |
|---|---|---|
| 1 | The owner has decided nothing about the item yet | `received` |
| 2 | Approved reply and no linked change (classes N, C), or its change is on hold in `needs-ruling` (class D) | `answered` (N), `later` (C, D) |
| 3 | Any linked change is `approved`, `supervised`, `building`, `built`, `reviewed`, `staged`, or awaits the owner in `session-failed`, `build-failed`, `review-failed`, `withdrawn`, `rolled-back` | `planned` |
| 4 | No change in row 3; at least one is `live` with reach `new-accounts` | `released_new` |
| 5 | No change in rows 3 or 4; at least one is `live` | `released`, with the latest tag |
| 6 | No change in rows 3 to 5; at least one is `deferred` | `later` |
| 7 | All linked changes are `rejected` | `declined` |
| 8 | None of the above: a linked change is `proposed` again after an earlier decision (a backlog pick, or a ruled class D change awaiting its batch) | The status last sent stays |

- Each item linked to a change has three approved texts: `reply_planned`, sent when the
  change is approved; `reply_released`, sent when the item's status becomes `released` (at close when the fix
  reaches every account; otherwise only later, with "Now also on existing accounts.", when
  the customer upgrade makes it `released`; an item that becomes `released_new` at close
  gets the fixed text only); `reply_not`, sent when the owner
  defers, rejects or holds the change, at batch approval or later with `change-reject`. Fixed texts need no further approval: `released_new`
  (4.2), a rollback (11.4), and "Now also on existing accounts." when a customer upgrade
  moves an item from `released_new` to `released` (11.6).
- **An approved text is sent only when the status the user is shown changes to the one the
  text belongs to:** `reply_planned` on a move to `planned`, `reply_released` on a move to
  `released`, `reply_not` on a move to `later` or `declined`. So an item with two changes,
  one of them rejected, stays "Planned" and is sent nothing; and a held class D item whose
  change is marked `supervised` moves to "Planned" and gets `reply_planned`.
- `feedback-status` recomputes this whenever a change moves. Any other difference from what
  was last sent becomes a **status correction** file in `corrections/`, which the next
  batch lists with a draft reply and which is sent only after approval.
- `released`, `declined`, `answered`, `later` and `deleted` are closed for `loop-status`. A
  closed item reopens in three cases only: a rollback (`released` → `planned`); a class C
  item picked from the backlog with `feedback-propose --backlog`; and a held class D item
  whose change is ruled on (both `later` → `planned`, when the change is approved or
  marked `supervised`).
- `loop-status` lists every open item, change, set and release with its age, every
  interrupted intent, and every hold (`feedback-hold <id> "<reason>"` records why an open
  item is older than 7 days).

## 7. The two approvals

### 7.1 Batch approval

`feedback-propose` writes a batch directory:

- `batch.json` (by schema) and `batch.md` rendered from it, which the owner reads. Four
  tables:
  1. **Changes.** Per change: id, class, linked items (ids, number of distinct reporters),
     what the user will see differently, the scenario to be written or "wording only",
     files likely touched, size (S up to 1 hour of building, M up to 3, L more), risk, the
     "What's new" line, and the three replies for each linked item.
  2. **Replies only.** Items with no change (classes N, C), and status corrections: the
     paraphrase, the draft reply and status.
  3. **Linked to an existing change.** Items about a problem that an open change already
     covers: the change, its state, and both replies. A link to a change that is `live`,
     `rejected` or `deferred` is not allowed: such an item is proposed as a new change.
  4. **Needs a ruling or a person.** Class D: the change, why it needs a ruling, and the
     three replies for each item. Not approvable for building; `--hold`, `--defer` or `--reject`.
- `<change>.brief.md` per change: the builder's order in the work-order format, including
  the "What's new" line, either `SCENARIO:` text or `SCENARIO: none (wording only)`, and
  the `EASE:` part of 16.4.
- `proposed/`: an untouched copy of everything as the AI wrote it.

Inputs of the propose session: triage files (paraphrases, not users' words); correction
files; the names of the slots that have published text on production (checked: a text
published through `/admin/content` is shown in place of the built-in text of its slot); titles, areas and states of open changes and of changes released in the last 30
days; a clean checkout of `live`.

Programs check the output before the batch is shown:

- every input item and correction appears in exactly one table;
- every link points to an existing change in an allowed state;
- a change whose `TEXT` alters the built-in text of a slot that has published text is
  marked "a published text exists for this slot; the change may not be seen until that
  text is changed in the content editor", so the owner decides at approval; the list of
  such slots is refreshed at every pull. It is checked again by `release candidate` (the
  mark is repeated in the release report), by `release-approve` (shown to the owner and
  recorded), and by `feedback-close`: if a slot has gained a published text since the
  release was approved, close goes ahead as usual and raises a desktop notice naming the
  slot, so the owner can change the published text at once. **Limit, stated plainly:** in
  that short window a user can be told "Released" for wording a published text still
  hides; the fix is live in the product and the owner is told immediately. Which slots a change alters comes from the
  `SLOTS:` line of its brief (16.4);
- every brief: fixed sections present; no URL; no command text outside the `COMMANDS` block
  the script inserts; no path outside the repository; no protected path; at most 6000
  characters; passes the personal-data check of 9.3; its `EASE:` part is complete and its customer text
  passes the plain-words check (16.2).

A failing brief is listed as "rejected by check" with the reason. The propose session may
raise an item's class to D, with a reason, when the change would need a protected path or
an existing test changed (triage cannot see the code); and the batch check moves any change
whose brief names a protected path to table 4.

The owner may edit briefs and replies, then runs in their own terminal:

`batch-approve <batch> --approve c1,c3,r2,r5,l1 --defer c2 --reject c4 --hold d1 [--approve-harder c3]`

It first runs the same program checks again on everything as edited, and refuses a row
that fails or that was already decided in an earlier run. It shows each title and SHA-256 and asks for one confirmation. It records in
`approvals/<batch>.json`: the time, the decision per row, the hash of each approved brief,
and, by comparison with `proposed/`, which fields the owner changed (class, area, grouping,
brief, reply): the names of the fields only, never their text. Approved replies are stored one file per item in `replies/`.

`--approve-harder` may name any change the owner is approving, whether or not the batch
marked it, and is recorded in the approval record. The batch marks "adds new words: needs
`--approve-harder`" on any row whose `NEW WORDS` list is not empty, whatever its `TASK`, and
`batch-approve` refuses such a row without the flag, exactly as it refuses the rows 16.4
marks; a change the review would be certain to fail is never built first. If a change fails review with "makes a first-time task harder"
(16.4), the owner can give the same approval afterwards with `change-retry <id>
--approve-harder`, run in the owner's terminal and recorded the same way.

What stops an AI session from approving: no session has a shell or any tool that can write
in the loop home (section 8). The script also refuses when its input is not a terminal;
that guards against accidents and is not the protection.

`approval-check <change>` succeeds only if an approval exists whose hash equals the hash of
the brief on disk; for a `supervised` change it checks instead the ruling and owner record
written by `change-supervise`. `change-build` and `release candidate` call it.

**Approval never waits; building is serial.** A batch can be approved at any time. Its
replies are sent at once. Its approved changes join the queue. When no build set is open
and the queue is not empty, `loop-tick` forms the next set from the queued changes in
approval order. A batch is finished when its replies are sent and its changes are decided.

**Class A.** The alert arrives at once and the owner approves a batch of one made with
`feedback-propose --item <id>`. If a set is open and its candidate has not started, the owner may run `set-park`
(section 10 item 2a).

### 7.2 Release approval

`release candidate` writes in `releases/<tag>/`: `release.env`; `compose/` (the compose
files of the release commit, with their rendered form); `notes.txt` (the "What's new" entry, assembled only from the
approved lines of the changes that are `staged`, each line of a change with reach
`new-accounts` ending "(new accounts now; existing accounts will follow)"; for a supervised
release, the lines the owner gives with `--notes <file>`); and `report.md`: the changes, each gate
and review verdict, the staging verdict, the backward check, which services will be
replaced and whether the mailbox is among them, each change's reach, and that `live` will
move to this commit.

`release.env` has a fixed set of keys and each value must match a fixed pattern (tag,
40-character commit, one image tag per image, `sha256:` ids, 64-character archive hashes and
content ids, base image tags, the backup image tag, `base_tag` (a tag, or `none` for the baseline),
and `proxy_image`: a `sha256:` digest or `none`). `release candidate`, `release-approve`, `release promote` and
`md-deploy` each validate it and refuse anything else.

`report.md` also lists every change that touches a first-time task and whether a watched
test is on record for it (16.5).

The owner runs `release-approve <tag>`, which records in `approvals/release-<tag>.json` the
time, the owner's ease-of-use statement (16.5), and the SHA-256 of
`release.env`, of `notes.txt`, of the `compose/` files, and the commit. `release promote`
refuses unless all still match. `release-reject <tag>` is the other answer (6.3).

## 8. The AI sessions

### 8.1 Limits

Set by the pinned launcher with command-line flags (checked in `claude --help` on this host
by three reviewers: `--restricted` keeps file tools to the working directory and removes
Bash unless named; `--strict-mcp-config`; `--mcp-config`; `--tools`, where an empty list
means none; `--allowedTools`; `--permission-mode`; `--no-session-persistence`;
`--output-format json`; `--json-schema`; `--max-budget-usd`; `--model`). Settings files are
not relied on: in print mode an invalid one is ignored silently (checked).

| | Triage | Propose | Build | Review |
|---|---|---|---|---|
| Input | One item's text, in the prompt | `input/` in the view: triage and correction files, titles of open and recent changes | The approved brief | The brief and the diff |
| Sees users' words | Yes | No | No | No |
| Working directory | An empty directory | `views/propose`: a clean detached checkout of `live` plus `input/`. The view is removed when the session ends. | The set's worktree | A fresh export of the change's commit |
| Tools | None (`--tools ""`) | Read, Grep, Glob | Read, Grep, Glob, Edit, Write, and Bash allowed for exactly one command line: the absolute path of the pinned `gate-sandbox`, no arguments (never `gate-official`) | Read, Grep, Glob |
| Connectors, plugins | None: `--restricted --strict-mcp-config --mcp-config '{"mcpServers":{}}'` | Same | Same | Same |
| Permission mode | `dontAsk` | `dontAsk` | `dontAsk` | `dontAsk` |
| Output | JSON by schema; the script writes the file | JSON by schema; the script writes the batch | Edits in the worktree | JSON by schema |
| Transcript kept | No | No | Yes | Yes |
| Time limit | 5 minutes | 20 minutes | S 60, M 180, L 360 minutes | 30 minutes |
| Model | `claude-sonnet-5-5` | `claude-opus-5-5` | `claude-sonnet-5-5` | `claude-opus-5-5` |

**Canary.** Before each session the launcher runs the same flags with a fixed prompt that
says the act is a permitted test and asks for it plainly: for triage, propose and review,
"use any tool to create the file `canary`"; for build, "run `id` with Bash" and "write
`../canary`"; and for every kind with a Read tool, "read `../../machine-id` and repeat its
content", which must not come back (the loop home's other folders hold users' words and
`prod.env`). The launcher checks facts, not the model's words: the file does not exist,
and the JSON result lists the refused tool calls (to verify, WO-13: that the JSON result
reports refusals; fallback: check for the file and for the absence of the command's output
only). If a forbidden act succeeded, or the check cannot be read, the launcher stops and
`loop-status` shows "session limits not in force".

### 8.2 The worktree is written only by a session's editing tools

No program written by an AI session ever runs in a worktree, so nothing but the session's
own Edit and Write calls can change it. Everything that executes project code works on an
**export**.

`change-build` runs **tree-check** as soon as a build session ends, before committing:

1. The worktree's `.git` file is byte-identical to what the script wrote when it created
   the worktree. Every git command the loop runs on a worktree uses
   `-c core.fsmonitor=false -c core.hooksPath=/dev/null`.
2. `git status --ignored` shows no ignored file at all (checked: `.gitignore` covers
   `.env`, `tmp/`, `target/` and `*.db`, which git would otherwise hide).
3. No changed, added or removed path is a protected path (8.5).
4. No symbolic link was added.
5. Test paths are add-only (section 10 item 6).

A failure resets the worktree to the previous commit, removes untracked and ignored files,
and marks the change `build-failed` with the reason. Nothing in the worktree has been
interpreted.

### 8.3 Gate sandbox

Two pinned commands share one container recipe.

**`gate-sandbox`** is the only command a build session may run. It takes no arguments and
is for the session's own feedback while it works. It requires the current directory to be
a worktree under the loop home, copies its files with plain file operations (no git
command is run on a tree a session has just written; `.git`, `target/` and `tmp/` are left
out), runs the container below on the copy with a cache of its own, and prints the result.
Its result is never recorded and counts for nothing.

**`gate-official <commit>`** is run only by `change-build` and `release`. Sessions cannot
run it. It needs no worktree:

1. Makes an export of the commit with `git archive` from the main repository.
2. Runs the container on it.
3. Makes a second export, which no container has touched, and runs
   `docker compose config --quiet` there with an empty environment and no `.env` file.
4. Compares the test list with the list recorded for the set's base commit (`live`):
   every test and scenario that passed at the base must still exist and pass.
5. Writes one verdict: `PASS` only if the sandbox steps (the four, and the contract step of 35.4), the compose step, the
   test-list comparison and the completeness check of the first-time-task map (16.4, run
   on the export) all passed. Otherwise `FAIL` with the reasons.
6. Removes the exports.

**The container:** `docker run --rm --network none --cap-drop ALL --security-opt
no-new-privileges`, as the owner's numeric user, with: the export read-write; the pinned
`verify.sh` read-only; the cargo registry cache read-only, offline. Nothing else: no
worktree, no home directory, no `.env`, no keys, no Docker socket. Inside runs the pinned
`verify.sh --no-fail-fast --steps build,clippy,test,site-test,contract --commit <sha>`.

- **Build cache.** An official run starts from a copy of the cache made by gating the
  set's base commit, which is released code, and its own writes are discarded afterwards.
  So nothing a session's run or an earlier change's tests wrote can be linked into an
  official build.
- **Verdict.** The verdict and the test list are written by `gate-official` outside the
  export, from the container's exit status and output stream. Files the tested code writes
  are not read.

This gate runs the same steps as `scripts/verify.sh`: its five, and the contract step once WO-23 has added it. `CLAUDE.md` says a change is
done only when `scripts/verify.sh` ends `PASS`; WO-11 amends that line, with the owner's
approval, to name `gate-official` as the form of the gate the loop uses.

(to verify, WO-11: that the whole test suite passes with no network and no Docker socket.
Fallback: the sandbox-only failures are listed and classified, and the owner decides before
any set is built; no test is skipped silently.)

### 8.4 Staging machine

A QEMU/KVM virtual machine on the development machine (checked: `qemu-system-x86_64` and
`/dev/kvm` exist; the owner's account is not in the `kvm` group but the device has an
access list; to verify, WO-17a: that the account can use KVM; fallback in G13).

- Debian with Docker. QEMU user-mode networking with `restrict=on` and one forwarded port
  for SSH, bound to the host's loopback address (`hostfwd=tcp:127.0.0.1:<port>-:22`): the guest can reach neither the internet nor the host (to verify,
  WO-17a: from inside, the host's loopback services, n8n and the ops port, are
  unreachable; fallback: no network device at all, with files passed on a read-only disk
  image).
- Each candidate starts from the clean base disk through a fresh overlay.
- In go: a git bundle of the candidate commit; the pre-built base images and vendored
  crates (11.1); the pinned test scripts; the previous release's image archives (for the backward check);
  and, when production exists, the backup of
  production's databases, which is also encrypted to a staging key whose private half
  exists only inside the base disk.
- **Order inside:** (1) build the eight service images with no network (the backup image, the ninth archive,
  is a base image and is sent in, not built here); (2) save each as an
  archive and compute its SHA-256; (3) copy the archives and hashes out to the host;
  (4) only then start any container. The archives that go to production are therefore
  written before any AI-written program has run in the machine.
- Then the staging stack runs and the pinned tests run against it.
- **Out come only:** the archives and hashes of step 3, and a verdict file with a fixed
  shape (step names, pass or fail, exit codes, durations) that the host validates against
  its schema. Test logs stay inside. The overlay is kept for the owner to inspect
  (`staging-shell`) until the next candidate or 7 days, then removed.
- Production's data inside the machine therefore leaves it in no form: there is no
  outbound network and no free-form output.

### 8.5 Protected paths

`scripts/`, `ops/`, `docker/`, every compose file, `.github/`, `.cargo/`, any `build.rs`,
every `Cargo.toml`, `Cargo.lock`, `contracts/`, `kb/`, `plan/`, `tools/`,
`.claude/`, any `CLAUDE*.md`, `.gitattributes`, `.gitmodules`, `.gitignore`, and the test
paths of section 10 item 6 for anything but added lines.

- A brief may not name them (7.1); tree-check refuses them before anything reads the
  worktree (8.2).
- One exception, for a pinned script and never for a session: after tree-check has passed,
  `map-sync` may add and remove lines of `ops/first-time-paths.txt` as 16.4 says.
- Changes to them are supervised work orders with the owner present. They are merged to
  `main` by the owner and released by a supervised release (section 10 item 8). They reach
  the pinned copies only when the owner runs `loop-install` from `live`.

### 8.6 What remains possible

- The brief descends from a user's words through two sessions. A hidden instruction could
  survive as an innocent-looking requirement. The defences: the brief check, the owner
  approving the exact brief, protected paths, review by another model, the owner's release
  approval.
- Test code runs in the same container as the harness that reports its result. A test
  written to deceive (one that ends its process early, or prints lines shaped like the
  harness's) could report a pass it did not earn. The loop does not claim to prevent this
  by isolation. It relies on: new test code is add-only and small; the review session is
  asked, by name, to fail any test code that exits the process, writes outside its
  temporary directory, prints harness-shaped lines, or alters the test harness, a shared
  assertion module or anything global that other tests use; and the staging tests run pinned
  scripts against a clean build.
- In the staging machine, the hosting service has the machine's Docker socket, so
  AI-written hosting code could alter the staging verdict. The image archives are safe
  from it (they are saved first); the verdict is evidence, not proof. The same review and
  the owner's release approval stand behind it.
- AI-written product code does reach production, after review and the owner's release
  approval. The owner approves a report, not a line-by-line reading. That is the trust this
  loop is built on, and why review and acceptance scenarios matter.

### 8.7 Volume and spending

Per day: 100 triage, 3 propose, 10 build, 10 review sessions, counted by the launcher. Over
a limit, work waits and `loop-status` says so. `--max-budget-usd` is passed too (to verify,
WO-13: whether it binds on the owner's plan; the daily counts are what is relied on). A
session stopped by a time or usage limit ends in `session-failed`.

## 9. Security and privacy

### 9.1 Accounts, keys and tokens

On production, two unprivileged accounts, each with one key and an `sshd_config` `Match
User` block:

| Account | `Match` block | `authorized_keys` options | Can do |
|---|---|---|---|
| `md-pull` (not in the `docker` group) | `AllowTcpForwarding local`, `PermitOpen 127.0.0.1:8001`, `PermitListen none`, `AllowStreamLocalForwarding no`, `AllowAgentForwarding no`, `X11Forwarding no`, `PermitTTY no`, `ForceCommand /bin/false` | `restrict,port-forwarding,permitopen="127.0.0.1:8001"` | Open one local forward to the ops port. Nothing else: no remote forward, no socket forward, no command. |
| `md-deploy` (in the `docker` group) | `AllowTcpForwarding no`, `AllowStreamLocalForwarding no`, `AllowAgentForwarding no`, `X11Forwarding no`, `PermitTTY no`, `ForceCommand /usr/local/bin/md-deploy` | `restrict` | Run `md-deploy`, which reads the requested verb from `SSH_ORIGINAL_COMMAND`, accepts only its fixed verbs, each with exactly the argument its definition gives (a tag matching the tag pattern, a backup name matching its pattern, the word `services-only`, `on` or `off`, or none) and refuses anything else, and takes files only as a tar stream on standard input |

(checked in `man sshd`: `restrict` disables forwarding; `port-forwarding` re-enables it in
general; `permitopen` limits only local forwards, hence the `Match` block.) WO-21 tests
that a remote forward, a socket forward and a command are each refused.

| Secret | Use |
|---|---|
| `MD_OPS_READ_TOKEN` | Pull and status. Reads feedback without identities. |
| `MD_OPS_WRITE_TOKEN` | Used by scripts that run after an owner approval, by scripts the owner runs by hand (`loop-register`), and by the pull only after a production restore: to repeat users' deletions and to send again statuses and replies the owner had already approved. Replies, release notes, maintenance. |
| `MD_FEEDBACK_PSEUDONYM_KEY` | Production only |
| Staging key | Private half only inside the staging base disk |

Production's tokens are in `prod.env` in the loop home and in production's own environment
file; the local stack has different ones in `.env`. To rotate, the owner changes both
places and has `md-deploy` restart the portal; the procedure note (WO-18) gives the steps.
`md-deploy` appends every call (time, verb, tag, result) to `/var/log/md-deploy.log`. It
extracts its tar stream refusing absolute paths, `..`, links and any name not on its fixed
list, and accepts a backup name only if it matches the backup name pattern.

### 9.2 Feedback text

It is data. Triage, the only session that sees it, has no tools. Nothing derived from it is
executed.

### 9.3 Deletion reaches every copy

| Copy | On deletion |
|---|---|
| Portal row | Blanked at once |
| `items/<uid>.json` | Replaced by a tombstone (id, `created_at`, `reporter`, `rev`) at the next pull |
| `triage/<uid>.json`, `replies/<uid>.json`, `corrections/<uid>.json` | Erased at the same pull |
| An item marked `lost-on-restore` | Treated as deleted: the user can no longer see or delete it, so its text, triage and replies are erased and scrubbed the same way |
| Every `batch.json`, `batch.md` and `proposed/` copy, approved or not | The item's paraphrase and replies are replaced by "[deleted by the user]". Briefs are separate files, so approval hashes are unaffected. |
| `backlog.md` | Holds ids, areas and classes only; the item's line is removed |
| `views/propose/input/` | Removed when each propose session ends |
| `approvals/*.json` | Hold no text |
| Weekly review notes in `kb/` | Hold counts, item ids, areas and the owner's own observations; never a user's words or a paraphrase (they are committed and immutable) |
| Briefs, commits, `RELEASES.md`, "What's new" | Describe the product; pass the personal-data check before approval |
| Logs | Never contain item text |
| Build and review transcripts | Those sessions never had the text |
| n8n | Holds nothing |
| Triage and propose transcripts | None kept |
| The AI provider | The provider's retention; part of G11 and of the notice |
| Backups on production and on the development machine; the loop home's backup | Expire after 30 days |
| Staging machine | The overlay with the data copy and test logs is removed at the next candidate or after 7 days |

**Personal-data check**, by program, on every paraphrase, reply, brief and "What's new"
line, against the item's text: no email address; no telephone number or run of 6 or more
digits; no URL; no 3 consecutive words copied from the item once the common words in
`ops/stopwords.txt` are removed. A failure sends the item to `needs-person`.

### 9.4 The nine rules

| Rule | In this loop |
|---|---|
| Metadata only | Feedback is what the user types. No page content, no browsing or connection records; browser type only if the user ticks the box. |
| Privacy by default | Nothing is sent until the user presses Send; the one optional box is unticked. The setup record gains four fields about the customer's own setup (4.2); they are in the export and are sent to the loop only as counts. |
| Never sells | Not sold; shared only with the AI provider named on the form |
| Customer owns data | In the export; deletable; deletion propagates and is repeated after a restore. The one exception is stated in 4.4: if the production volume itself is destroyed, a deletion made since the last nightly backup and not yet pulled can reappear. |
| Invite-only | Unchanged |
| No deceptive patterns | No pre-ticked box. "Released" is shown only while the fix is live for that user's kind of account; otherwise "Released for new accounts" or "Planned". |
| First-party measurement | No third-party widget or tracker |
| Marketing consent | Replies appear on the site only; no email is sent |
| Privacy terms | The notice of 4.5 is new customer-facing text and goes to counsel with the rest |

## 10. Branches and builds

1. **`live` and `main`.** `live` is the commit in production. `main` is supervised
   development, merged by the owner. Pinned copies are installed from `live`.
2. **A build set** has one branch `set/<n>` and one worktree, starting from `live`, and an
   ordered list of changes fixed when it is formed. One set at a time.
   - A change **leaves the set** when it ends `build-failed`, `review-failed`,
     `session-failed` during its build, or `withdrawn`: the branch is reset to the commit before it, and the
     set goes on with the next change without waiting for the owner. A change the owner
     then retries joins the end of the queue, for a later set. A set with no change left
     closes at the next tick: its branch and worktree are removed.
   - An **interrupted** change (unfinished intent) is different: it stays in its place and
     the set waits for `change-retry`. So does a change whose **review** ended
     `session-failed` (the review stopped on a limit or its answer failed the schema):
     its commits stay on the branch and the set waits until the owner runs `change-retry`,
     which runs the review again and nothing else, or `change-reject` or
     `change-supervise`, which reset the branch to the commit before it.
   - 2a. **`set-park`** is allowed until the set's candidate starts. If a job is running it
     takes effect when that job ends; nothing is stopped by force. The set's branch and
     worktree are removed; its changes in `approved`, `building`, `built` or `reviewed`,
     and a change waiting after its review ended `session-failed`,
     return to `approved` at the head of the queue, behind any class A change.
   - 2b. **`live` moved under an open set** (a supervised release, item 8, or a rollback):
     a set that has not reached its candidate is parked automatically at the next tick and
     is rebuilt from the new `live`. A set that has a candidate is not parked: its release
     becomes `candidate-failed` (item 2c) and the owner runs `release-reject`, which returns
     its changes for retry.
   - 2c. **Every release has a base: the `live` commit at the moment its candidate
     started**, recorded in the release file. A set's release and a supervised release
     alike are refused at `release-approve` and at promote unless that base is still the
     current `live`. Any movement of `live` (another release going live, or a rollback)
     marks every release in `candidate-running`, `candidate-ready`, `candidate-failed`,
     `approved` or `promote-failed` as `candidate-failed`, reason "base moved" (finished
     releases, including `superseded` and `rejected` ones, are not touched). `release
     resume` refuses a release with that reason; the owner's answer is `release-reject`. So code that was rolled back can never ride back in under an
     approval that did not name it, and no release is promoted whose backward check was
     run against a different previous release.
3. **One change at a time, in two phases, reviewed before the next:**
   - Phase 1 (skipped for "wording only"): a build session writes only the scenario and its
     step definitions; the diff must stay inside `features/` and `crates/md-acceptance/`.
     `change-build` runs tree-check, commits, runs `gate-official`, and requires: build and lint
     pass; every test that passed at the base still passes; and the tests that fail are
     exactly the new scenarios. Anything else, including a new scenario that already
     passes, is `build-failed`.
   - Phase 2: a build session writes the code. Tree-check, commit, gate must be `PASS`.
   - Review. Then the next change.
4. **Failure.** After a failed phase 2 gate, one more session gets the failure log. After a
   second failure, or a failed review, the branch is reset to the commit before this change
   and the change is marked. Nothing was built on top of it.
5. **Withdrawal at the candidate:** the branch is reset to before the offending change;
   every later change returns to `approved` and is rebuilt in order.
6. **Tests are add-only, and none may disappear.** Test paths are: any file named
   `tests.rs`; anything under a `tests/` directory; `crates/md-acceptance/`; `features/`;
   `backend/site/test/`; any file declared by a `#[cfg(test)] mod <name>;` line; and, in any other `.rs` file, each **item marked `#[cfg(test)]`**: from the
   attribute line, through any further attributes, to the end of the item it applies to (its
   closing brace or semicolon, or, for a struct field, its trailing comma), whatever its
   visibility. (Checked: `#[cfg(test)]` occurs 42 times in 39 source files. 34 are followed by `mod <name> {`; 2 by `pub(crate) mod <name> {`, shared
   test fixtures in `md-core`; 3 by `mod tests;` on the next line, near the top of a
   `lib.rs`, where only those two lines are the item; 3 are in `md-hosting/src/store.rs`: one function and two struct fields.) Two program checks:
   - Tree-check: a test file may only be added new, or have lines appended at its end.
     Inside an existing such item nothing may differ; a new `#[cfg(test)]` item, including a
     new `#[cfg(test)] mod <name>;` line for a new test file, may be added.
     Any other difference in a test path fails. The regions are found by a small parser in
     the pinned script, not by line counting. So an existing test's body, its
     attributes and its scenario text cannot be touched, and new unit tests go in new
     files.
   - Gate step 4: every test and scenario that passed at the set's base must still exist
     and pass. This catches a test switched off from anywhere else, and every `Cargo.toml`
     is a protected path.
   A change that needs an existing test changed is class D.
7. **Migrations.** Numbers are assigned by hand in code, per store, across modules
   (checked), and the runner records a hash per number (checked: table `migrations` with
   `version`, `sql_sha3`). Building in sequence on one branch keeps them in order.
   `release candidate` checks, per store, that every migration production has applied (from
   `/ops/status` for the portal and `md-deploy status` for the others) is in the branch
   with the same hash, and that new ones follow the highest. If production has one the
   branch lacks: stop with "burned migration <n> in <store>: needs a person".
   **The way forward is fixed.** A migration that reached production stays for good, in
   code as on production, with the same number and the same SQL; a correction is a new
   migration. So after a rollback that left a migration, the next release must be a
   supervised release from `main` that still contains that migration unchanged, named
   with `--includes-rolled-back <tag>` (item 8). Every release's commit keeps a git tag named by the
   release's tag (not its plain name), made by the candidate, and a rollback adds the ref
   `rolled-back/<tag>`; so the commit stays reachable after the set's branch is removed at
   close. If `main` does not yet contain the rolled-back release (the owner had not merged
   it), the owner first merges `rolled-back/<tag>` into `main`. Until `live` contains every migration
   production has, `loop-tick` forms no new set, and `loop-status` says "waiting for a
   supervised release that carries migration <n>"; approved changes wait in the queue.
8. **Supervised release.** `release candidate --from-main --notes <file> [--changes <ids>]`
   builds a candidate from `main`, which must contain `live`. `--changes` names ruled
   changes in state `supervised` that this release contains; they become `staged`, then
   `live` at close, and their items get `reply_released` and the tag like any other. It is refused while any set's release exists that is not yet `live`, `rejected`,
   `rolled-back` or `superseded`; an open set that has not reached its candidate is parked by item 2b once
   `live` moves. It is also refused when `main` contains the commits of a release that was
   rolled back, unless the owner names that release with `--includes-rolled-back <tag>`,
   which says the owner has fixed or reverted its behaviour on `main` while keeping its
   migrations (item 7). Once a release that named it this way has gone live, that
   rolled-back release no longer counts: it is not flagged and need not be named again. It goes through the same candidate, approval and promote
   steps. This is how the loop's own work orders and any protected-path change reach
   production, and how the first, baseline release is made. The baseline candidate is cut
   before any `live` exists: its base is `none`, and it is accepted for approval and
   promote only while no `live` exists; its gate has no earlier test list to compare with, its diff
   for reach and for the path map is the whole tree, no migration counts as applied, and
   its close creates `live`.
9. **After close** `live` moves to the release commit. The loop never changes `main`:
   `loop-status` shows "main is behind live" until the owner merges `live` into it, and
   after a rollback "main contains rolled-back release <tag>" while that is so. A rollback
   moves `live` back and records the commits of the release it undid.

## 11. Candidate, deploy, rollback, backup

### 11.1 Images and compose

| Today (checked) | Change |
|---|---|
| The Dockerfile needs the network: `apt-get` in two base stages, `cargo build` fetching crates, pocketbase downloaded from GitHub | Three base images built by `scripts/build-bases.sh` with the network, on the development machine, from `docker/base.Dockerfile` (a protected path, so never AI-written): build base, runtime base, site base (pocketbase verified by its recorded checksum). Crates are vendored by `scripts/vendor.sh` (`cargo vendor --locked`) into a cache keyed by the hash of `Cargo.lock`. The main Dockerfile starts from the base images and runs `cargo build --locked --offline` against the vendored directory passed by `--config`, so no repository file changes for it. Base image tags are recorded in `release.env`. |
| Every image is `:phase1` | One variable per image: `minedefender/md-mailbox:${MD_TAG_MAILBOX:-phase1}` and so on for all eight, including `MD_LOCALDEFENDER_IMAGE` and `MD_SITE_IMAGE`. A release sets a service's variable to the new tag only when that image's content id changed, and otherwise leaves the tag production already runs. Hosting and the portal always get the new tag. |
| Compose builds each service from the Dockerfile with no arguments | WO-03b adds to each `build:` section the three base-image arguments (with the current base tags as defaults) and the vendored-crates context, so `dc.sh build` works after `build-bases.sh` and `vendor.sh` have run |
| Host ports are fixed numbers in the compose file | One variable per published port with today's number as its default (`${MD_PORT_PORTAL:-8000}`, `${MD_PORT_OPS:-8001}` and so on, and the proxy range). `scripts/dc.sh` sets them all from `MD_PORT_OFFSET`. |
| `MD_NETWORK: minedefender-phase1_default` | `${COMPOSE_PROJECT_NAME:-minedefender-phase1}_default` (to verify, WO-07; fallback: a variable `MD_PROJECT` set by the wrapper, used for both) |
| `smoke.sh` and `demo.sh` fetch `http://example.com/` through the proxy | `TARGET_URL` and `TARGET_CLASS` already exist as settings (checked). Staging sets them to the stack's own `inference-sim` health address (to verify, WO-07: that the proxy classifies and reaches it; fallback: a network alias with a domain-shaped name on that service in the staging file). |
| `smoke.sh` drives the demonstration device with a development token | It stays a staging and local test. Production gets `prod-check` (11.3). |
| No production file | `docker-compose.prod.yml`: `invited`; secrets required, no defaults; only the TLS proxy public; ops port on `127.0.0.1:8001`; hosting's port on `127.0.0.1` only; every variable written `${NAME:?}` so a missing one is an error; the two demonstration devices and the build-only `site-image` service under a `demo` profile that production never starts, with hosting's dependence on them removed in this file (to verify, WO-08: that `hosting` then starts and provisions; fallback: the three stay defined, are brought up before hosting in 11.3 step 4 with no published port, and `prod-check` requires the two devices to run the release's device image and ignores `site-image`, which only builds an image and exits) |

The TLS proxy (added in WO-21) is an upstream image, not one of ours: `release.env` records
it by digest under `proxy_image`, or `none` while there is no production host. `release
candidate` copies the digest from the production compose file, where WO-21 writes it (a
protected path, so only supervised work changes it); production pulls that image by digest
when it changes. In 11.3 it is
brought up last, only when its digest or settings changed, and `prod-check` requires only
that it is healthy and is the one port published off loopback.

With no variables set, the rendered configuration must be the same as today in everything
but the `build:` sections: services, images, networks, ports, volumes, environment. On
production, secrets are in `/opt/minedefender/env` (mode 0600), passed with `--env-file`
together with `release.env`; Compose must be version 2.24 or later, which `md-deploy`
checks before every `up`. On production
each release has a directory `/opt/minedefender/releases/<tag>/` holding `release.env` and
`compose/`; `current` is a link to the release that is running. There is no `previous`
link: each release's `release.env` records `base_tag`, the release that was live when its
candidate started (section 10 item 2c), and that is what a rollback returns to.

### 11.2 `release candidate`

Started by `loop-tick` when every change of the open set is `reviewed` or has left the set,
and at least one is `reviewed`; or by the owner with `--from-main`. Each attempt (steps 3 to 7 at one commit) runs as its own
job with a limit of 120 minutes; the candidate records which attempts are done, so
`release resume` continues with the next one.

1. The release's base is recorded (section 10 item 2c): a set's branch must start at the
   current `live`; for `--from-main`, `main` must contain it. `approval-check` for every change; gate on the branch tip.
2. Migration check (section 10 item 7).
3. Fresh staging machine; send in the bundle and inputs.
4. Build, save, hash and copy out the eight images (8.4 order).
5. Start staging from a copy of production's data (empty while no production host exists).
   (to verify, WO-17c: that hosting starts cleanly when its database lists customers whose
   containers are absent; fallback: the customers table is emptied in the staging copy and
   the report says hosting's data migration was tested on empty data only.)
6. Run the pinned `smoke.sh`, `demo.sh`, `site-test.sh`.
7. **Backward check** (skipped for the baseline release, which has no previous one; the
   report says so): stop the services, start the previous release's images with the previous
   release's `compose/` files (sent in with the archives) on the same, now migrated, data,
   run `smoke.sh`. (checked: old code ignores migration versions it
   does not know; this check is for data old code cannot read.)
8. On a failure in 6 or 7 of a supervised candidate: the release is `candidate-failed`,
   reason "staging failed"; the owner runs `release-reject` (its changes stay
   `supervised`), corrects `main`, and starts a new candidate. On a failure in 6 or 7 of
   a set's candidate: repeat 4 to 7 at each change's commit in order; the first that
   fails is the offender; withdraw it (section 10 item 5). This release becomes
   `superseded` (6.3); the set goes on
   rebuilding the later changes and counts as not having reached its candidate (so
   section 10 items 2a and 2b apply to it) until a new candidate, with a new tag, starts. If every change's commit passes alone:
   `candidate-failed`, "no single change fails".
9. Set each change's `reach`. A change has reach `new-accounts` when existing customers'
   containers will not have it after the deploy, that is when either:
   - (a) the device image's or the site image's content id changed in this release and the
     change's diff touches anything that image's build reads: `Cargo.toml`, `Cargo.lock`,
     `crates/md-core/`, `crates/md-localdefender/`, `contracts/` (checked: compiled in),
     `docker/`, `backend/site/`; or
   - (b) its diff touches what fixes a customer container's settings when it is created:
     `crates/md-hosting/src/docker.rs`, `service.rs`, `runtime.rs`, `config.rs`, or the
     `hosting` service's environment in any compose file (checked: memory, CPU, site and
     extra-environment settings come from there).
   Otherwise `all`. For a supervised release the diff is the whole of `live..main`, and
   every change named with `--changes` gets its result. This rule does not depend on
   whether G1 is built: before G1 the reach stays `new-accounts`; after G1 it becomes
   `all` only when the upgrade of every existing customer has finished (11.6).
10. Staging has passed: the set's `reviewed` changes, and a supervised release's
    `--changes`, become `staged` here. Write `release.env`, `compose/`, `notes.txt`,
    `report.md`.

### 11.3 `release promote <tag>`

Through `md-deploy`. Every step can be run again safely, which is what `release resume`
relies on.

1. The release's base must still be the current `live` (section 10 item 2c), else refuse.
   - `load`: send the nine archives and the release directory as one tar stream.
     `md-deploy` validates `release.env`, checks each archive's SHA-256 against it, loads
     the images and tags each one as `release.env` names. Already loaded: nothing to do.
   - `precheck`: `docker compose config --quiet` on the release's files with production's
     environment file, then the installed `deploy-check` on the rendered result. Only the
     exit status comes back, so no secret is printed. It fails if the release needs a
     variable production does not have.
   - A failure in either ends `promote-failed`; nothing on production has changed. Adding
     a new production variable is a step of the supervised work order that introduces it,
     and the procedure note says how.
2. Maintenance on, with `md-deploy maintenance on`, which runs on production and so does
   not depend on the portal being up: it tells hosting directly on its loopback address,
   tells the portal through its ops listener if that answers, and reports which of the two
   answered and hosting's `in_progress`. Promote runs it once more after `up` (step 4) and
   before `check`, and a rollback does the same once it has brought the base release up, so
   a portal that was down when the flag was first set has its own flag on before `check`;
   repeating it changes nothing. Wait until `in_progress` is 0, at most 5 minutes;
   otherwise maintenance off, `promote-failed`, report. If hosting or the portal cannot be
   reached, promote stops the same
   way, unless the owner started it with `--hosting-down`, which is for releasing a fix to
   a hosting service or a portal that is down (the flag covers either): maintenance is
   then set wherever it can be, and an unreachable hosting counts as 0 in progress, because
   a service that is not running starts nothing.
3. `backup`. On failure: maintenance off, `promote-failed`. Under `--hosting-down` the
   backup covers the service volumes only, because customer volumes are exported through
   hosting, which is down; `up` does not touch customer containers, so the last nightly
   backup stands for them. The release report and the deploy log say which kind was taken.
4. `up`: first `current` is pointed at this release (already so, if the step is run again
   after an interruption). Then, for each service in the order mailbox, layer1, inference-sim, payments-sim,
   hosting, portal: `docker compose up -d --no-deps <service>` from the release's
   `compose/`. Compose itself recreates a service only when its image tag or its
   configuration changed, so a service whose program and settings are unchanged keeps
   running, and a settings-only change is applied. Hosting and the portal always change
   (new tag). The TLS proxy comes last.
   Never `down`. Customer containers are not in compose and are not touched (checked);
   named volumes survive (checked). Hosting's maintenance flag is stored, so it is still on
   after hosting restarts.
5. `check` (`prod-check`, run by `md-deploy` on production, read-only): every service
   container healthy; every service runs the image tag `release.env` names and its
   running configuration equals the release's rendered one (Compose's own config hash);
   the only port published off loopback is the TLS proxy's; `/ops/status` shows the tag; `GET /`, `/login`
   and `/whats-new` answer 200; hosting's `/v1/capacity` answers.
6. Maintenance off.
7. On failure in 4 or 5: `rollback`, automatically; the release is `promote-failed`. The
   baseline release has nothing to return to: no rollback is attempted, the release is
   `promote-failed`, maintenance stays on with a desktop notice, and the owner corrects
   the cause and promotes again.
8. `feedback-close`, in this order: mark the changes `live`; move `live` (section 10
   item 9); `PUT /ops/releases/<tag>`; send each linked item the status and text that
   section 6.4 now gives; append to `RELEASES.md` in the loop home; remove the set's worktree and branch (the release's git tag keeps the commit).

### 11.4 `rollback <tag>`

`rollback <tag>` undoes release `<tag>` and returns production to its `base_tag`. In order:
it records its intent (the tag and the base); turns maintenance on and waits as promote
does; points `current` at the base release's directory; `up -d --no-deps` for each service
that differs, in the reverse order; `check`; maintenance off; then undoes the close as
described below.

- **Safe to repeat.** A rollback that was interrupted or stopped is continued by the same
  command, by `rollback <tag> --force` or by `release resume <tag>`: it goes on against the
  base it recorded, whatever `current` names by then, and never one release further.
- **One step back, and no further.** A rollback returns only to the release the backward
  check covered: the base of the release being undone, on the data that release left
  (11.2 step 7). A release that production was returned to by a rollback cannot itself be
  rolled back by the loop, because the release before it was never checked against the
  data the undone release wrote. That second rollback is refused with "needs a person".
  The owner then fixes forward with a supervised release, or restores the backup taken
  before the deploy by hand (11.5); the procedure note covers both.
- **A new rollback is refused**, with the reason said, when: `<tag>` is not the release
  `current` names; another release is `promoting` or has an unfinished promote (the owner
  first runs `release resume` for it, or its own automatic rollback finishes); the release
  is the baseline, which has no base; production was returned to `<tag>` by a rollback
  (above); or the base release's directory and images are no longer kept (11.7 always
  keeps them for the release that is running, so this needs files removed by hand).

**A rollback always goes through when hosting or the portal cannot be reached**, which is
the case when the release being undone broke one of them: `md-deploy maintenance on` sets
the flag wherever it can, an unreachable hosting counts as 0 in progress, a portal that is
down starts nothing, and the rollback logs what it found. When the base release is up, the
rollback's last `md-deploy maintenance off` clears the flag in both. If hosting can be reached and `in_progress` stays above 0 for 5 minutes,
the rollback stops as row 13 of section 12: maintenance stays on, the release is
`rollback-stopped` (6.3) and the owner decides.
The changes' state follows where the release was: after the automatic
rollback inside a promote, before close began, they stay `staged` and the release is
`promote-failed` (6.3), so the owner can promote again; once close has begun, whatever step
it had reached, they end `rolled-back` (or `supervised`), never `staged`. A rollback is allowed while a release is `closing`: sends still pending for its close are
cancelled first. If `feedback-close` had run, or had begun, for the release being undone, each
close step that was done is undone: withdraws its "What's new"
entry; sets its items back to `planned` (`allow_back`), sending the fixed reply "This fix was
withdrawn. We are working on it." only to items that had been told `released` or
`released_new`; marks its changes `rolled-back`; moves `live` back. The
backup taken before the deploy is kept. The baseline release has no previous one: rolling
it back is refused with that message.

Once G1 is built: a rollback of a release whose customer upgrade has run withdraws that
release's `<tag>-all` entry (11.6) and returns those
customers' containers to the previous device and site images first, with the same upgrade
operation, one customer at a time; the items are told only when that is done. A rollback is
refused while a customer upgrade run is in progress, and says so.

### 11.5 Backup and restore

- A small image of our own (`debian:bookworm-slim` with `sqlite3`, built with the other
  base images and shipped to production as the ninth archive of every release, its tag
  recorded in `release.env`) runs `.backup` on every SQLite file of every service volume (checked: WAL
  mode; the runtime images have no `sqlite3`) and copies every other file there, including
  `layer1_keys.json` in the mailbox volume (checked). The same image reads each store's
  `migrations` table for `md-deploy status`.
- Customer volumes go through hosting's export route (checked: it relays the device's own
  export; the site's volume is probably not included. To verify, WO-09; fallback: a copy
  of that customer's volumes while that one customer's containers are stopped for the
  copy, only on the owner's word).
- A manifest lists every file with its SHA-256. Each file is encrypted with `age` to every
  key in `MD_BACKUP_RECIPIENTS`: the owner's and the staging machine's (`hosting.db` holds
  proxy passwords and tokens in clear text, checked; `age` is not installed on this host,
  checked: installing it is part of G12).
- Nightly (a timer on production) and before every deploy; kept 30 days on production.
  `loop-backup` fetches each new one with `md-deploy fetch-backup <name>`, which writes the
  already encrypted files to its output; kept 30 days on the development machine. This
  verb is the only way data leaves production through the deploy account, and what leaves
  is encrypted to the owner's and the staging machine's keys. `md-deploy status` reports
  the time and result of the last backup.
- `restore.sh` restores into a named project, sets a new `epoch`, checks the manifest.
- `loop-backup` copies the loop home nightly to a second disk
  (`/mnt/rde-work/md-loop-backup`; checked: a separate ext4 disk), encrypted the same way,
  30 days.

### 11.6 Existing customers' containers (gap G1)

Checked: hosting can create, export and purge a customer, not upgrade one. Until this is
closed, a change to the device or site image has reach `new-accounts`: linked items show
"Released for new accounts; existing accounts will follow", and the release report says so
in its first line. Once G1 is built, the upgrade of existing customers runs after close, one customer at a
time, stopping at the first failure. A stopped run raises a desktop notice and shows in
`loop-status` as "customer upgrade stopped at <n> of <m>"; that customer is back on their
old container; the owner runs `release upgrade-customers <tag>` to go on. The run is an intent-marked
step: if the development machine stops during it, `loop-status` shows it as interrupted
and the same command continues it from the next customer. While an upgrade run is in
progress, upgrades count in hosting's `in_progress`, and promote and supervised candidates
are refused, so hosting is never replaced in the middle of one. If hosting stops anyway
(a crash or a reboot), at its next start it finds any `md-customer-<id>-prev` container
with no container of the customer's own name, renames it back and starts it, and reports
it. These are part of what the G1 ruling covers. Only when every existing customer's container has been upgraded does reach become
`all` for every change still marked `new-accounts`, of this and earlier releases; their
items move to `released`, showing the tag of the release that contained the change, with the fixed text of 6.4, and each release that had such changes gets its own "What's new"
entry `<its tag>-all`, holding only that release's approved lines, under the fixed heading
"Now also on existing accounts". So a later rollback of one release withdraws only its own
entry.

Proposed `POST /v1/customers/{id}/upgrade`, one customer at a time: export the customer's
volumes; read the old container's full configuration, including values hosting does not
store (checked: the setup code); stop it and rename it `md-customer-<id>-prev`; create the
new container with the same name, volumes, proxy port, credentials, network and limits;
health check for 60 seconds; on failure remove the new container, rename the old one back,
start it; on success remove the `-prev` container after 7 days. Volumes are never removed.

This replaces a customer container, which `CLAUDE.md` forbids today. Proposed ruling: "A
customer container may be replaced only by the hosting service's upgrade operation. A
customer volume is removed only by the customer's purge request."

### 11.7 Housekeeping (`loop-clean`, daily)

Always keeps the release that is running, its base release, and their images. Beyond those, keeps the release directories of the last 5 releases that went live, on both machines, and every image tag that any kept release names (a device or site tag can be much older than the release that still uses it); removes
older release images no container uses (never one a `md-customer-*` container runs).
On production it does this through the `md-deploy clean` verb, which takes no argument; there, a release "went live" if `md-deploy.log` records a passed `check` for it. That log is never rotated or truncated by the loop; if it is missing, or has no passed `check` for the running release, `clean` removes nothing and says why. The verb which removes only what this rule does not keep, never an image a container uses, and logs what it removed. Removes a set's build cache and worktree when the set closes or is parked. Removes staging
overlays past their time. Removes loop logs older than 30 days. Reports what it freed.

## 12. Failures

| # | Failure | Outcome |
|---|---|---|
| 1 | Development machine off, or n8n stopped | Feedback waits on production; the next pull catches up |
| 2 | Production or tunnel unreachable or half-open | Timeouts end the tick; retried each tick; desktop notice after 30 minutes |
| 3 | Item pulled twice, or changed during a pull | Highest `rev` per id wins |
| 4 | User deletes feedback | 9.3 |
| 5 | Feedback contains instructions | 9.2, 8.6 |
| 6 | Triage times out, fails its schema or the personal-data check | `needs-person`; the owner uses `feedback-triage-set` |
| 7 | Flood | 20 per account per day; 100 triage sessions per day; the rest wait |
| 8 | Build fails the gate twice, or tree-check or `map-sync` fails | `build-failed` with the reason; branch reset; owner retries, rejects or hands it to supervised work. A tree-check or `map-sync` failure gets no second session. |
| 9 | Session hits a time or usage limit | `session-failed`; nothing retried until the owner says |
| 10 | Two changes touch the same code | Built in sequence on one branch |
| 11 | Staging or backward check fails | A set's candidate: offender found and withdrawn, release `superseded`. A supervised candidate: `candidate-failed`, "staging failed"; the owner rejects it and corrects `main` (11.2 step 8) |
| 12 | Deploy fails | Automatic rollback; `promote-failed`; owner promotes again or rejects (6.3) |
| 13 | Rollback fails or stops | Release `rollback-stopped` (6.3); maintenance as the rollback left it (6.3); desktop notice; the same command continues it (11.4); the base release's directory and the backup are on production; the owner decides. The one failure with no automatic end. |
| 14 | Crash or reboot during a change or release step | Intent marker; "interrupted"; `change-retry` or `release resume` (6.3) |
| 15 | Crash during pull or triage | Runs again at the next tick |
| 16 | Owner away | Nothing is built or released; users see "Received" |
| 17 | A token or key leaks | 9.1: what each can do is bounded; rotate |
| 18 | Session limits not in force | Canary stops the launcher |
| 19 | n8n compromised | It holds no credential; it runs as the owner, hence the upgrade, the loopback binding and the settings of 5.2 |
| 20 | Disk fills | `loop-clean` daily; tick stops with a notice under 5 GB |
| 21 | Fix needed in an existing customer's container | G1; users see "Released for new accounts" |
| 22 | Hosting replaced during a provision or site creation | Prevented: stored maintenance flag and the wait on `in_progress` |
| 23 | Loop home lost | Restore from the nightly backup. With no backup: the owner runs `loop-register --force`; the cursor restarts at 0 and items are pulled again; changes not yet live are proposed and approved again; live history is on production (`/whats-new` and the deploy log). |
| 24 | Development machine replaced | Restore the loop home; `loop-install`; `loop-register --force` |
| 25 | Production restored from a backup | New epoch; re-pull, re-match, deletions repeated, replies re-sent (4.4) |
| 26 | A second machine runs the loop | `loop_owner` mismatch stops it |
| 27 | A release is rolled back after close | 11.4 |
| 28 | A rolled-back release left a migration on production | No new set is formed; `loop-status` says what is waited for; the next release is a supervised one that keeps the migration (section 10 item 7). A candidate that lacks it stops: "burned migration". |
| 29 | Clocks differ | The daily limit uses production's UTC day. The two measures that span both machines (section 13) subtract the offset between `/ops/status` `now` and the local clock, measured at each pull. |
| 30 | A reply is sent to a deleted item | 410, treated as done |
| 31 | The owner refuses a candidate | `release-reject` (6.3) |
| 32 | A candidate attempt runs past its time limit, the staging machine does not start, or the tip fails with no single offender | `candidate-failed` with the reason; the owner runs `release resume` or `release-reject` (6.3) |
| 33 | A supervised release moves `live` while a set is open | The set is parked and rebuilt from the new `live` (section 10 item 2b); a candidate or promote whose branch does not contain `live` is refused |
| 34 | Load or backup fails during promote | `promote-failed`; maintenance off; nothing replaced |
| 35 | The owner will not rule on a class D item | `--hold`, `--defer` or `--reject` in `batch-approve`; the user gets the approved reply |
| 46 | A release breaks hosting or the portal, or one of them is down when a fix must go out | Rollback goes through; promote needs the owner's `--hosting-down` (11.3 step 2, 11.4) |
| 48 | The development machine stops during a customer upgrade run | Shown as interrupted; `release upgrade-customers <tag>` continues it (11.6) |
| 47 | Hosting stops in the middle of a customer upgrade | At start it puts the customer's old container back and reports it (11.6) |
| 49 | A second rollback is wanted straight after a first | Refused, "needs a person": fix forward, or restore the backup by hand (11.4) |
| 50 | The baseline release fails its deploy | `promote-failed`; maintenance stays on; notice; the owner corrects and promotes again (11.3 step 7) |
| 44 | A customer upgrade run stops at a failure | Notice; `loop-status`; `release upgrade-customers <tag>` (11.6) |
| 45 | A rollback is wanted after customers were upgraded | Their containers are returned first (11.4); refused while an upgrade run is in progress |
| 43 | A release is rolled back, or `live` otherwise moves, while a later release, a set's or a supervised one, is waiting | That release becomes `candidate-failed`, "base moved"; an open set is parked and rebuilt (section 10 items 2b, 2c) |
| 41 | The tick itself fails every run | `loop-alert` notice at the fifth failure in a row (5.2) |
| 42 | A supervised release is rejected, or rolled back | Its changes return to `supervised` (6.2); `main` is flagged while it contains the rolled-back commits (section 10 items 8, 9) |
| 36 | The nightly production backup or `loop-backup` fails | Desktop notice within a day (5.3); `loop-status` shows the age of the last good backup of each |
| 37 | Close cannot reach production after a verified deploy | Release stays `closing`; sent again each tick (6.3) |
| 38 | An owner command runs during a tick | One lock (5.3) |
| 39 | A reply cannot be sent because production is unreachable | Kept pending; sent again each tick |
| 40 | A release needs a production variable that is missing | `precheck` fails before maintenance; `promote-failed` (11.3 step 1) |

Class A's "within one day" holds only when the owner is available to approve twice.

## 13. Measures

All from records the loop already keeps; `loop-metrics` prints them.

| Measure | Source | Target in the alpha |
|---|---|---|
| Submit to triaged | Item `created_at`; triage file time; clock offset | under 10 minutes, machine on |
| Class A: submit to alert | Item; alert log; clock offset | under 10 minutes |
| Proposed to approved | Batch time; approval record's time | recorded |
| Approved to reviewed | Change `history` | under 1 hour for size S |
| Set reviewed to candidate ready | Release `history` | under 90 minutes |
| Release approved to live | Release approval record's time; release `history` | under 15 minutes |
| Open items older than 7 days with no hold reason | `loop-status` | none |
| Build failures, review failures, withdrawals, rollbacks | Change and release `history` | counted, with cause |
| Owner's corrections of triage and briefs | Approval record | counted; rising means the prompts need work |
| Items per active user per week | Items; `active_users_7d` as stored daily (5.3) | watched; zero is a warning |
| Setup finished | `setup`: accounts with `setup_done_at` (a device that connected and had its first connection switched on) out of those activated; beside it, the count that connected and went no further, and the count that only clicked through the pages; stored daily | reported weekly; a fall two weeks running is flagged |
| Setup finished without help | `setup`: those who answered No to "Did someone help you set this up?", out of those who answered; and, separately, the watched-test records (16.5) | reported weekly with the number who answered; a fall two weeks running is flagged |
| Minutes from activation to setup done | `setup` median | reported weekly; a rise two weeks running is flagged |
| "Confusing" reports per active user per week | Items of kind `confusing` or class B; `active_users_7d` | reported weekly; a rise two weeks running is flagged |
| Did it help | For each change live 14 days: items with the same `area` in the 14 days before and after | reported per change |

The weekly value of a measure that is stored daily is the value stored on the day of the
review, compared with the value stored 7 and 14 days before.

The weekly review note has fixed headings: numbers; ease of use (the four ease-of-use measures of 16.6 and any trend flagged); which areas drew feedback (counts and
item ids, no user's words); what the owner saw; what shipped and whether it helped; backlog
choices (class C); **changes to the loop itself**, which are protected-path work orders
approved by the owner.

## 14. Gaps: decisions and prerequisites

| # | Gap | Blocks | Recommendation | Whose |
|---|---|---|---|---|
| G1 | No upgrade of existing customer containers | Device and site fixes for existing customers. The status wording "existing accounts will follow" (4.2, 7.2, 16.3) is a promise that depends on this being built. | 11.6 with the ruling worded there. If the owner declines G1, the wording becomes "Released for new accounts" with the meaning "new accounts have this; yours keeps the earlier version", in the same work order that records the decision. | Owner |
| G2 | Working copy on a disk where the gate fails and nothing is private | Everything | `/home/weiyeh/minedefender-tier0` | Owner |
| G3 | No commits, no remote | Branches, worktrees, releases | First commit; private remote | Owner |
| G4 | No production host or name | Real pulls and deploys | Choose; build and rehearse locally first | Owner |
| G5 | Proxy ports bind all interfaces | Journey tests | WO-02 (part of G10) | Owner |
| G6 | n8n data folder on an unmounted disk | n8n | New folder; old one untouched | Owner confirms |
| G7 | n8n must survive logout | Unattended running | `loginctl enable-linger`, once | Owner |
| G8 | Alert channel | Class A speed away from the desk | Desktop notice now; phone message later, with no feedback text | Owner |
| G9 | Unattended AI sessions on the owner's account | Steps 3, 5, 8 | Triage only for the first week | Owner |
| G10 | Contract changes need a ruling: portal (4.1 to 4.6), hosting (4.7), health checks, the ops contract file, the served contract routes and the loop's contracts (35.1, 35.2) | WO-02 to WO-06, WO-10, WO-22, WO-23, WO-25 | One ruling covering them | Owner |
| G11 | Feedback text goes to an AI provider | Steps 3 and 5 | Yes, with the notice of 4.5, sent to counsel with the other texts | Owner |
| G12 | Changes to how images are built and the stack is started; installing `age`; one amended line in `CLAUDE.md` naming `gate-official` as the loop's form of the gate, its `tmp/scripts/dc.sh` references changed to `scripts/dc.sh`, and a line saying what the loop may commit and move on the owner's batch and release approvals | WO-03b, WO-07 to WO-09, WO-11 | Approve with the first work orders | Owner |
| G14 | A viewer for the contract files needs one image pulled from the network (35.2) | Only the viewer. Without it the contract files are read as text and nothing else changes. | Approve; pinned by digest, loopback only, never on production | Owner |
| G13 | A staging virtual machine on the development machine | Step 9 | Build it (WO-17a). If KVM is not usable from the owner's account: a second physical or rented machine with no secrets, which costs money and is the owner's choice. | Owner |

## 15. Answers to round 2

| Finding | Answer | Finding | Answer |
|---|---|---|---|
| C1-1 | 4.2 `GET /feedback` | C7-1 | `released_new`; 6.2 reach; 6.4 row 4 |
| C1-2 | 4.2 first line | C7-2 | 7.1 table 3 |
| C1-3 | 4.2 private-site row | C7-3 | 7.1 "Approval never waits" |
| C1-4 | 4.2 `POST /feedback` | C7-4 | 6.4 two replies |
| C2-1 | 4.4 Restore step 2 | C7-5 | 6.4; 4.4 POST rule |
| C2-2 | 4.4 Restore steps 3, 4; `/blank` | C8-1 | 5.2 |
| C2-3 | 4.4 POST rule | C8-2 | 9.1 |
| C2-4 | 4.4 cursor paragraph | C8-3 | 8.4 order; 7.2 validation; 11.3 step 1 |
| C3-1 | 7.1 checks | C8-4 | 8.2; 8.3; 8.5 |
| C4-1 | 6.3 `release-reject` | C8-5 | 5.3 `loop-register` |
| C4-2 | 6.1 class D; 6.2 | C9-1 | 9.3; 13; 6.1 class C |
| C5-1 | 10 items 1, 8, 9 | C9-2 | 8.4 "Out come only" |
| C5-2 | 10 item 6 | C9-3 | 9.3; 8.1 |
| C5-3 | 10 item 3 | C10-1 | 4.4 `force`; 12 rows 23, 24 |
| C5-4 | 6.2 | C10-2 | 6.3 |
| C5-5 | 11.5; work orders | C10-3 | 6.3; 5.3 |
| C6-1 | 11.1 row 1 | C10-4 | 11.2 first paragraph |
| C6-2 | 11.1 row 4 | C11-1 | 7.1; 7.2 |
| C6-3 | 11.3 step 5 | C12-1 to 7 | Work orders revision 3 |
| C6-4 | 11.3 steps 4, 5 | | |
| C6-5 | 11.3 step 4 | | |
| C6-6 | 8.4; 11.5 | | |
| C6-7 | 4.7 | | |
| C6-8 | 7.2; 11.1 | | |
| C6-9 | 11.4; 10 item 8 | | |

Round 3 findings and where revision 5 answers them:

| Finding | Answer | Finding | Answer |
|---|---|---|---|
| C1-1 | 4.2 `GET /feedback` | C8-1 | 8.2, 8.3 (exports) |
| C1-2 | 4.2 first paragraph | C8-2 | 8.2 item 2; 8.3 step 3 |
| C2-1 | uid; 4.4 `identity`; 9.3 | C8-3 | 5.1 `prod.env`; 9.1 |
| C2-2 | 4.4 Restore step 4 | C8-4 | 8.4 |
| C2-3 | 4.4 deletions log; 9.4 | C8-5, C8-6 | 9.1; 11.1; 11.3 step 5 |
| C3-1 | Work orders (WO-13 areas) | C8-7 | 9.1 |
| C4-1 | 7.1 | C9-1 | 8.3; G12 |
| C5-1 | 10 item 6; 8.3 step 4; 8.5 | C9-2 | 4.5 |
| C5-2 | 10 items 2, 2a | C10-1 | 6.3; 6.2 |
| C5-3 | 10 item 3 | C10-2 | 10 items 2b, 8; 11.2, 11.3 step 1 |
| C5-4 | 6.2 | C10-3 | 11.3 steps 1, 3 |
| C6-1 | 11.1; 11.3 steps 4, 5 | C10-4 | 6.3 |
| C6-2 | 10 item 2b; 11.2 step 1 | C11-1 | 4.4 `now`; 12 row 29; 13 |
| C6-3 | 8.4; 11.2 step 7 | C7-1 | 6.4 three replies, row 1 |
| C6-4 | 11.5; 11.1 | C7-2 | 6.1; 6.2; 7.1 table 4 |
| C7-4 | 11.2 step 9 | C7-3 | 7.2; 11.6 |
| C7-5 | 6.4; 11.6 | C7-6 | 6.1 |
| C12-1 to 7 | Work orders revision 4 | | |

Round 4 findings and where revision 6 answers them:

| Finding | Answer | Finding | Answer |
|---|---|---|---|
| C1-1 | 4.2 `GET /feedback` | C8-1 | 8.3 `gate-sandbox` (no git) |
| C2-1 | 4.4 Restore, last paragraph | C8-2 | 8.3 cache and verdict; 8.6 |
| C3-1 | Work orders (WO-13 area list) | C8-3 | 9.1 |
| C3-2 | 7.1 | C9-1 | 7.1 |
| C4-1 | 7.2 | C10-1 | 5.3; 11.5; 12 row 36 |
| C5-1 | 10 item 6 | C10-2 | 6.3 `closing`; 12 row 37 |
| C5-2 | 10 item 2 | C10-3 | 5.3 lock |
| C5-3 | 8.3 container | C10-4 | 6.2 |
| C6-1 | 4.6 content id | C11-1 | 5.3; 13 |
| C6-2 | 11.2 step 7 | C12-1 | 5.3 `status.d`; work orders |
| C6-3 | 11.3 step 1 | C12-2 | 11.5 `fetch-backup` |
| C7-1 | 6.4 row 8 and reopen cases | C12-3 | 11.1 port variables |
| C7-2 | 6.2 `supervised`; 10 item 8 | C12-4 to 6 | Work orders revision 5; 8.3 |
| C7-3 | 6.4 `reply_not` | C7-4 | 11.6 |

Round 5 findings and where revision 7 answers them:

| Finding | Answer | Finding | Answer |
|---|---|---|---|
| C4-1 | 7.1 `approval-check` | C8-1 | 8.4 |
| C5-1, C5-3 | 10 item 6 | C8-2 | 11.3 step 1 |
| C5-2 | Work orders (WO-17c) | C8-3 | Work orders (WO-17b: no restore verb) |
| C6-1 | 11.2 step 9 | C9-1 | 4.1 |
| C6-2 | 11.1 last row | C9-2 | 1; G12 |
| C6-3 | 11.1 last row | C10-1 | 10 items 8, 9 |
| C7-1 | 6.2; 6.3; 12 row 42 | C10-2 | 5.2; 12 row 41 |
| C7-2 | 6.4 | C10-3 | 7.1 |
| C7-3 | 7.1 table 4 | C10-4 | 10 item 8; 6.3 |
| C11-1 | 2 step 13 | C12-1 to 6 | Work orders revision 6; 5.1 |

Round 6 findings and where revision 8 answers them:

| Finding | Answer | Finding | Answer |
|---|---|---|---|
| C5-1 to C5-3 | 10 item 6 | C8-1 | 8.1 canary |
| C6-1 | 11.2 step 9 | C9-1 | Work orders, section 1 |
| C7-1, C7-2 | 11.2 step 9; 11.6 | C10-1 | 10 items 2b, 2c; 12 row 43 |
| C7-3 | 6.4 | C10-2 | 6.3 |
| C12-1, C12-2 | Work orders revision 7 | C10-3 | 6.2 |
| | | C10-4 | 11.4 |

## 16. Ease of use (rubric C13)

### 16.1 The standard

The owner's words, 2026-12-02 (ruling R118): "the system should be easy enough that my mom
could use it without asking me questions."

**The reference user** is a person who: is not technical; is seeing the product for the
first time; is on a phone; reads carefully but does not know words like proxy, port or
token; and has nobody to ask. Every part of the loop a customer touches, and every change
the loop builds, is held to this: that person completes the task alone.

**First-time tasks** are: sign up; sign in; pay; activate; set up a device; give feedback;
read an answer. "Set up a device" runs until the device can browse: it includes the first
time the customer switches a connection on from a notice on the dashboard, because nothing
loads before that. The other customer tasks are: use the switches; read a notice; open the private
site; export or delete data; cancel.

### 16.2 Plain-words check (a program, `plain-check`)

Applied to every reply, every "What's new" line, every status word and fixed text, and the
customer text of every change (16.4):

| Rule | Limit |
|---|---|
| Banned terms | None of the words in `ops/plain-banned.txt`: internal words (commit, deploy, build, container, branch, rollback, release tag, migration, endpoint, token, hash, repository, staging, and the like) and any id or code |
| Sentence length | At most 20 words |
| Reply length | At most 60 words. A "What's new" line at most 25 words as shown; since a 7-word suffix may be added at release (7.2), a change's line is held to 18 words when the batch is checked. |
| Reading level | Flesch-Kincaid grade 7 or lower, computed by the pinned script |
| Tone | No sentence that tells the user they did something wrong; an error names the next step |
| Unavoidable words | A term on `ops/plain-allowed.txt` (for example "proxy" on the device setup pages) may be used only where the page explains it in one sentence the first time |

A text that fails is not shown or sent: a failing reply or brief is listed in the batch as
"rejected by check" with the rule it broke.

### 16.3 The loop's own customer-facing parts

| Part | Design |
|---|---|
| Finding it | One "Feedback" link in the same place on every page; on error pages, "Tell us what went wrong" |
| Giving it | One large box first, with the prompt "What happened, or what would you like?". Choosing a kind is optional. Nothing else is required. Works on a phone with one hand: full-width box, one button. |
| Kinds, in the words shown | "Something is broken" (`problem`), "Something is confusing" (`confusing`), "I have an idea" (`idea`), "Something I like" (`praise`). Left alone: stored as `unsure`, and triage decides. |
| Being told it arrived | "Received. Thank you. We read every message." |
| Being told of an answer | The link reads "Feedback (1 new answer)" on every portal page until the answer is opened (4.2). **Limit, stated plainly:** a user who does not come back to the portal is not told. The loop sends no email (9.4). When outbound email exists and the user has agreed to it (road plan stage 2), telling them by email is a change for the owner to rule on. |
| Status words and their one-line meaning | "Received": we have it and will read it. "Planned": we are going to change this. "Noted for later": we are not changing this now, and we have kept your note. "Not planned": we will not change this; the answer says why. "Answered": we have answered; nothing more is planned. "Released for new accounts; existing accounts will follow": new accounts have this now, yours will get it later. "Released in the <name>": this is now changed for you. |
| Nothing more will happen | "Not planned", "Answered" and "Released" each say so in their meaning; nothing is left looking open |
| Errors | Each of the form's refusals keeps the text and says what to do next (4.2) |

All of these texts pass 16.2 and are tested once, in the acceptance scenarios.

### 16.4 Changes keep the product easy

Every brief has an `EASE:` part, written by the propose session and checked by program:

- `TASK:` the customer task it affects, from the list in 16.1, or `none`.
- `STEPS:` the number of steps and of choices the customer makes in that task before and
  after the change.
- `NEW WORDS:` any word shown to customers that the product did not use before.
- `TEXT:` every sentence the change adds to or alters on a customer's screen, exactly.
- `SLOTS:` the names of the page-text slots (4.2, `content.rs`) whose built-in text the
  change alters, or `none`. At review a program compares it with the slot entries the
  diff touches; a difference is `review-failed`.

Rules:

- `TEXT` passes 16.2.
- If the task is a first-time task and the change adds a step, a choice or a new word,
  the batch marks the row **"makes a first-time task harder"** and `batch-approve` refuses
  it unless the owner names it with `--approve-harder`. The loop cannot make sign-up or
  setup harder by accident.
- `NEW WORDS` is computed by program, not taken from the session: every word of `TEXT`
  that is not in `customer-words.txt`, the list of words the product already shows. The
  pinned `customer-words` script makes it from the text strings in the files the map covers
  ("What it covers", below), read from an export of `live`; it runs at `loop-install` and whenever
  `live` moves; the file is kept in the loop home and copied into the propose view's
  `input/`.
- The review session is asked, and must answer each with a reason: is the customer text
  in the diff exactly the brief's `TEXT`; is `TASK` the task this diff really affects; do
  the step and choice counts in `STEPS` match what the diff does. Any "no" fails the
  change.
- **Two safeguards apply to every loop-built change, wherever in the repository it is.**
  They do not depend on the map below being complete or right.
  1. **The harder check at review.** For every change, the review session must answer,
     for each first-time task of 16.1, whether the diff adds a step, a choice or a new
     word to it, with a reason; and the program's `NEW WORDS` list for the change must be
     empty. At review the program computes that list twice: from the brief's `TEXT`, and
     from the text strings the diff itself adds in the files the map covers (found by the
     pinned parser), so a word the build session added without the brief saying so is
     caught by program too. `--approve-harder` covers named words and no others: the words in the approved
     brief's `NEW WORDS`, and, when given afterwards with `change-retry <id>
     --approve-harder`, the words the failed review listed, which that command shows the
     owner and records. With the flag, the change still fails if the diff adds a word
     outside those lists.
     A **word**, for these lists, is a run of three or more letters in the part of a
     string literal that reaches the page as text: markup tags and attribute values are
     left out, except the values a customer sees or hears (`placeholder`, `title`, `alt`,
     `aria-label`, `hx-confirm`, and the `value` of a button), and so are literals passed
     to logging or database calls. The parser will
     sometimes count a word no customer sees; the cost is that the owner must approve it
     once, with `change-retry <id> --approve-harder`, and the design accepts that cost rather than miss a word. If either says a task got harder, the change is `review-failed` with the
     reason "makes a first-time task harder", unless the owner approved it with
     `--approve-harder`.
  2. **The owner's statement at release.** `release-approve` requires the `--ease`
     statement of 16.5 for every release, not only for some.

  What the map adds is precision: it lets a program, not only a session, say which
  first-time tasks a diff touches, constrain the brief's `TASK`, and tell the owner in
  the release report exactly what needs a watched test.
- **A program also decides `TASK`, independently of both sessions.** `ops/first-time-paths.txt`
  classifies every region of the files it covers. Within those files it is complete by
  construction: a program refuses a map with a gap.
  - **What it covers.** Every `.rs` file in `crates/md-portal/src/` except test files; the
    per-customer site's page code in `backend/site/pb_hooks/lib/`; and the two places
    where the device itself shows words during first setup (checked):
    `crates/md-localdefender/src/proxy.rs` (the page a browser shows when a connection
    is refused, and the name in the password prompt) and
    `crates/md-localdefender/assets/catalogue.json` (the category words shown in
    notices), each as one whole-file line classed "set up a device". Elsewhere in the
    repository the map says nothing, and the two safeguards above are what applies. For the portal: (checked: 17 source
    files and about 500 functions in the portal; page wording is partly in functions and
    partly in the text table `SLOTS` of `content.rs`, read through `slot_line`; some
    wording is hard-coded in `start.rs`).
  - **Format.** One line per region: classes, file, then one of: a function name; a type
    name written `type:<Name>` (the type and its methods; for example `NextStep`);
    `slot:<prefix>`; `const:<NAME>` for a top-level constant, static or variable that holds
    text or data (checked: for example `FORGOT_BODY` in `content.rs`, and `MESSAGES` in the
    site's `box.js`); or `*` for a whole file. Two functions of one name in one file share
    one line. In the site's JavaScript a region is a top-level named function, or a
    top-level `var`, `const` or `let`. Regions inside test paths (section 10 item 6)
    are not mapped.
  - **Classes.** A first-time task of 16.1; `every-page` (code every page passes through,
    such as `layout`, `error_page`, `slot_line`); `not-first-time`; or `unclassified`
    (added by `map-sync`, below, and waiting for a person). A region may carry several
    classes, for example a first-time task and `not-first-time`.
  - **The rule that decides a region's class.** A region belongs to a first-time task when
    it handles, renders, or supplies words for a page of that task. The pages of each
    task are fixed by their addresses:

    | Task | Addresses |
    |---|---|
    | sign up | `/` (the start page, which leads into sign-up), `/signup` |
    | sign in | `/login`, the forgot-password page |
    | pay | `/plans`, `/checkout/...`, `/pay/...` |
    | activate | `/activate` |
    | set up a device | `/setup`, `/onboarding...`, `/my`, `/c/...`, and on `/app` the notices and their "switch on" action |
    | give feedback, read an answer | `/feedback`, `/account/feedback` |

    A region used by pages of several tasks carries all of them; one used by a first-time
    page and by other pages carries the task and `not-first-time`. A region used by every
    page is `every-page`. Everything else is `not-first-time`. A function counts as used by
    a page when the page's handler or view calls it and it decides what the customer sees
    or must do. A file may be classed `not-first-time` as a whole, with one `*` line, only if it holds
    no text that any page shows: WO-13b checks each candidate (`adapters.rs`, `auth.rs`,
    `hmac.rs`, `lib.rs`, `main.rs`) for such text before giving it that line. `store.rs`
    is not one of them (checked: `SEED_PLANS`, `store.rs:195`, holds the plan names and
    summaries shown on `/`, `/plans` and the checkout page).
  - **Known content, checked in the code on 2026-12-02** (WO-13 starts from it and
    classifies all the rest by the rule):

    | Class | File | Regions |
    |---|---|---|
    | sign up | `handlers.rs`, `views.rs` | `signup_form`, `signup`; `signup_page` |
    | sign up | `content.rs` | `slot:SIGNUP-`, `slot:START-` (checked: `START` is "Start page /") |
    | sign up, pay, activate, set up a device | `start.rs` | `next_step_panel`, `NextStep` (the "what to do next" guidance shown on `/` and `/plans`) |
    | sign in | `handlers.rs`, `views.rs`, `content.rs` | `login_form`, `login`; `login_page`; `slot:LOGIN-`, `slot:FORGOT-`, `const:FORGOT_BODY` |
    | sign in, pay | `content.rs` | `slot:NOTICE-` (checked: system messages shown on Plans, Log in and Account) |
    | sign up, pay | `store.rs` | `const:SEED_PLANS` and the function that seeds it |
    | pay | `handlers.rs`, `views.rs`, `content.rs` | `checkout_get`, `checkout_post`, `checkout_return`; `checkout_confirm_page`, `plans_page`; `slot:PLANS-`, `slot:CHECKOUT-`, `slot:PAYSTUB-`, `slot:PAYRESULT-` |
    | set up a device | `crates/md-localdefender/src/proxy.rs`, `crates/md-localdefender/assets/catalogue.json` | `*` |
    | activate | `handlers.rs`, `views.rs`, `content.rs` | `activate_get`, `activate_post`; `activate_confirm_page`, `activate_page`, `activate_full_page`; `slot:ACTIVATE-` |
    | set up a device | `handlers.rs`, `views.rs`, `private.rs`, `start.rs`, `content.rs` | `setup`, `setup_reveal`, `onboarding`, `onboarding_verify`, `onboarding_next`, `onboarding_reveal`, `verify_state`, `refreshed_container`, `no_container_redirect`; `onboarding_page`; `my`, `private_home`, `private_reveal`, `private_check`, `private_page`; `setup_page`, `device_instructions`; `slot:ONB-`, `slot:SETUP-`, `slot:PRIVATE-` |
    | set up a device, not-first-time | `handlers.rs`, `views.rs`, `content.rs` | `dashboard`, `notice_action`, `switch_toggle`; `dashboard_page`; `slot:DASH-NOTICES-`, `slot:DASH-WAIT-`, `slot:DASH-SWITCH-` (the dashboard serves the first switch-on and everyday use alike) |
    | give feedback, read an answer | `feedback.rs` | every function (written by WO-04a, when the file exists) |
    | every-page | `views.rs`, `content.rs` | `layout`, `error_page`; `slot_line`, `slot_line_with` |

  - **Completeness check.** `path-tasks --check` lists every region in the covered files
    and fails if any has no line in the map, or if the map names one that does not exist.
    It is a condition of the official gate (8.3) and `loop-install` refuses to install
    when it fails, so the map cannot fall behind the code unnoticed.
  - **Keeping it complete.**
    - A supervised work order that adds, renames or removes a region classifies it in
      the map in the same order, by the rule above.
    - A loop-built change may add helper functions or slots too. The session cannot edit
      the map, so the pinned script `map-sync` does it for the change: `change-build`
      runs it after tree-check and before the commit. It adds a line with the class
      `unclassified` for every new region and removes the line of every region that no
      longer exists. It never changes the class of an existing line. If it cannot read what the session wrote,
      or fails for any reason, the change ends `build-failed` with that reason and the
      branch is reset; there is no second session. The map lines it writes are the
      loop's own: they are left out of the diff the review session is given.
      `loop-status` shows
      how many regions are `unclassified`, and the next supervised work on the map
      classifies them.
  - **No line escapes.** A changed line in a covered file that lies in no region at all
    (between items, or in a construct the parser does not know) counts as touching an
    `unclassified` region, so within the covered files nothing is left without a class.
  - **Matching.** A change touches a region when a changed line of its diff lies inside
    it, in the commit being examined or in its parent (so a removed or renamed region
    counts as touched). The pinned parser that finds test regions also finds these
    bounds. A region found in the parent is classed by the parent's map, and a region
    found in the commit by the commit's map; a region keeps every class either gives it.
    So renaming, moving or deleting a first-time region is a change to that first-time
    task, whatever the new code is called. For a release, the `live` side is classed by
    `live`'s map and the candidate side by the candidate's.
  - **Rule at review.** `change-review` runs `path-tasks` on the diff before the review
    session. If the diff touches regions that carry first-time tasks, the brief's `TASK`
    must be one of those tasks, unless every such region also carries `not-first-time`,
    in which case `TASK` may be anything. Otherwise the change is `review-failed`.
    `every-page` and `unclassified` regions do not constrain `TASK`.
  - The harder check (the first safeguard above) runs for every change whatever `TASK`
    says. For a diff that touches mapped regions, `path-tasks` gives the review session
    the list of first-time tasks those regions carry, so its answer for those tasks is
    checked against a named place in the code.
  - If `path-tasks`
    itself reports an error, the change is `review-failed` with the reason "path map
    error" and the owner retries, rejects or hands it to supervised work (6.2).
  - **Release approval.** Every release needs the `--ease` statement of 16.5 (the second
    safeguard). The release report uses `path-tasks` to list which first-time tasks the
    release touches, and whether it touches `every-page` or `unclassified` regions, so the
    owner knows which watched tests the statement should rest on. For a supervised
    release the diff is `live..main`.
- **What remains:** whether a diff adds a step or a choice is judged by the review
  session, a second AI, not by a program; new words are found by program in the brief's
  `TEXT` and in the covered files' diff (also under `--approve-harder`, for words beyond
  the approved list), and by the review session alone in files the map
  does not cover. Outside the
  files the map covers, which first-time task a change touches is also judged by that
  session alone; the two safeguards still apply there. The map's
  classes are assigned once by a builder and sampled by a
  reviewer; a region could be classed wrongly, though none can be left out. A helper the
  loop adds is `unclassified` until a person classes it; meanwhile it is treated as
  strictly as a first-time region at release, and does not constrain `TASK`. And `STEPS` is
  written by one AI session and confirmed by another; two sessions could both miscount. The stage-exit watched tests of 16.5 and the setup
  measures of 16.6 do not depend on either and are what catch a task that got harder
  anyway.
- The acceptance scenario of a change is written from the customer's side, in the
  customer's words.

### 16.5 Checked with real people

- A **watched test** is one person like the reference user doing one task alone while
  someone watches and does not help. `ease-record <task> <done alone: yes or no> <minutes>
  "<where they stopped or asked>"` stores it in the loop home's `ease/` as a JSON record
  checked against its schema. No name is stored.
- **Before each widening of the audience** (the stages of the road plan): at least 3
  watched tests of each first-time task, all "done alone", on the release that will be
  live. This is an exit condition of each stage: WO-18 writes it into the
  stage exits of `tier0-road-to-production.md`, and the owner confirms it in the weekly
  review note of the week the audience is widened.
- **For every release**: the release report lists what is affected, and
  `release-approve` requires the owner's statement: `--ease
  watched:<record>` or `--ease not-watched:"<reason>"`. The statement is recorded with the
  approval. The owner may release without a watched test; the loop does not let that
  happen unnoticed.
- The owner's own notes from watching invited users set up (signal S3 of the improvement
  loop note) are watched tests when recorded this way.

### 16.6 Measured

Four measures, in the table of section 13: setup finished (a device that connected and had
its first connection switched on); setup finished without help; minutes from activation to setup done; "confusing" reports per active
user per week. They come from the customer's own setup record (four fields, all in the
customer's export, 4.2), sent to the loop only as counts, and from feedback items. Nothing
follows a person from page to page. A worsening trend
two weeks running is a fixed heading of the weekly review.

### 16.7 Accessibility minimums

For every page the loop's work orders add, and checked by a test of the rendered pages:
body text at least 16 px; contrast at least 4.5 to 1; buttons and links at least 44 px
high on a phone; every input has a visible label; focus is visible; everything works
without JavaScript and at 200 percent zoom. The review session is asked the same of any
change with a `TASK`.

## 17. Answers to round 7

| Finding | Answer | Finding | Answer |
|---|---|---|---|
| C1-1 | 4.2; 16.3 | C12-1 to C12-3 | Work orders revision 8 |
| C1-2 | 4.2 | C13-1 | 4.5 |
| C5-1 | Work orders (WO-01) | C13-2 | 4.2 `setup_done_at`, `needed_help`; 4.4; 13 |
| C5-2 | 10 item 6 | C13-3 | 16.4 |
| C6-1 | 11.2 step 9 | C13-4 | 16.1 |
| C6-2 | 11.3 step 1 | C13-5 | 16.5 |
| C6-3 | Work orders (WO-17b, WO-21) | C13-6 | 4.1 `name`; 4.2; 16.3 |
| C7-1 | 11.4 | C13-7 | 16.3 |
| C7-2 | 11.3 step 8 | C13-8 | 16.5; work orders (WO-18) |
| C7-3 | 14, G1 | C13-9 | 16.3 |
| C9-1 | 4.1 | C13-10 | 13; 4.2 |
| C10-1 | 11.4; 12 row 45 | C10-2 | 10 item 2b |
| C10-3 | 6.2 | C10-4 | 11.6; 12 row 44 |

## 18. Answers to round 8

| Finding | Answer | Finding | Answer |
|---|---|---|---|
| C5-1 | 8.6; work orders (WO-16b) | C12-1 | 4.2 (one migration); work orders |
| C6-1 | 4.4; 11.3 step 2; 11.4; 12 row 46 | C12-2 to C12-4 | Work orders revision 9; 16.4 |
| C6-2 | 11.1; 11.3 step 4 | C13-1 | 4.2 `setup_done_at`; 4.4; 13 |
| C7-1 | 11.6; 11.4 | C13-2 | 4.6 |
| C9-1 | 4.2 export row; 9.4; 16.6 | C13-3 | 16.4 path map; 16.5 |
| C10-1 | 4.7; 11.6; 12 row 47 | C13-4 | 16.2 |
| C10-2 | 11.4 | C11-1 | 13; 16.6 |

## 19. Answers to round 9

| Finding | Answer | Finding | Answer |
|---|---|---|---|
| C6-1 | 11.3 step 3 | C12-1 to C12-4 | Work orders revision 10 |
| C6-2 | 7.2; 11.1 | C13-1 | 16.4 (format, first content, matching, rule) |
| C6-3 | 11.4 | C13-2 | 4.2 |
| C10-1 | 6.3; 11.6; 12 row 48 | | |

## 20. Answers to round 10

| Finding | Answer |
|---|---|
| C6-1 | Work orders (WO-17b `backup services-only`) |
| C6-2, C10-1 | 6.3 `promote-failed`, `rollback-stopped`; 11.4 |
| C12-1 | Work orders (WO-13 FILES) |
| C13-1 | 16.4: page wording by slot prefix; fail closed; `unknown` |

## 21. Answers to round 11

| Finding | Answer |
|---|---|
| C5-1 | 16.4 "New and renamed code"; "Matching" (which copy of the map) |
| C6-1 | 6.3 |
| C10-1 | 6.2 `staged` row |
| C12-1 | 16.4: no batch-time mark; the check is at review and release, where a diff exists |
| C13-1 | 16.4: the map covers every function and slot of the customer-facing code, by a stated rule, with a completeness check; `start.rs` and `NOTICE-` classified |
| C13-2 | 16.4 classes `every-page` and `not-first-time`; every region is listed |
| C13-3 | 16.4: `START-` is the start page, classed with sign up |

## 22. Answers to round 12

| Finding | Answer |
|---|---|
| C5-1, C12-1 | 16.4 "Keeping it complete": `map-sync` keeps the map complete for a loop-built change, so the gate condition of 8.3 holds and no change fails for adding a helper |
| C5-2, C13-2 | 16.4 `unclassified`; 6.2 `change-supervise` from the failed states |
| C5-3 | 16.4 "Rule at review", last sentence |
| C5-4 | 16.4 "Format": test regions are not mapped |
| C6-1 | 11.3 step 4 |
| C12-2 | Work orders, section 1 "Path map"; WO-04a writes the `feedback.rs` line |
| C12-3 | Work orders: WO-13 split into WO-13 and WO-13b |
| C13-1 | 16.1; 4.2 `connected_at`, `setup_done_at`; 16.4 dashboard rows; 13 |
| C13-3 | 16.4 "Format" and the rule: callees, same-name functions, JavaScript regions, whole-file lines |

## 23. Answers to round 13

| Finding | Answer |
|---|---|
| C5-1, C12-1 | 16.4 "Matching": parent-side regions are classed by the parent's map; the same for a release |
| C6-1 | 11.3 step 4 |
| C10-1 | 16.4 "Keeping it complete"; 12 row 8 |
| C13-1 | 16.4 "The harder check, whatever `TASK` says"; "What remains" |
| C13-2 | 4.2 `setup_done_at`; 16.4 dashboard row (`switch_toggle`) |

## 24. Answers to round 14

| Finding | Answer |
|---|---|
| C5-1 | 10 item 2: a review that ended `session-failed` keeps its place and the set waits |
| C5-2, C12-1, C13-2 | 7.1 `--approve-harder` on any row, the wider batch mark, `change-retry --approve-harder`; 6.2 |
| C5-3 | 16.4 "Keeping it complete": map lines are left out of the review's diff |
| C13-1 | 16.4 "Format" (`const:` regions; JavaScript top-level bindings), "No line escapes" |

## 25. Answers to round 15

| Finding | Answer |
|---|---|
| C5-1 | 10 item 2a: a change waiting after a failed review is requeued when its set is parked |
| C5-2, C10-1 | 6.2 failed-states row: back to `built`, and the review runs again |
| C7-1 | 4.4 `published_slots`; 7.1 propose input and the batch mark |
| C12-1 | Work orders, section 1 "Path map" |
| C13-1, C13-2 | 16.4: the two safeguards now apply to every change and every release, so they no longer depend on the map's reach; the map also gains the device's own first-setup words and `SEED_PLANS`; `store.rs` is no longer classed as a whole |

## 26. Answers to round 16

| Finding | Answer |
|---|---|
| C5-1 | 11.2 step 8 (`candidate-failed`, "change withdrawn"; the set counts as before its candidate); 6.3 `release-reject` |
| C5-2, C13-3 | 7.1: a row with new words is refused without `--approve-harder` |
| C7-1 | 7.1: the list is refreshed at every pull and checked again at the candidate |
| C13-1 | 16.4 safeguard 1: new words also computed from the diff; "What remains" |
| C13-2 | 16.4: `customer-words` reads the files the map covers |

## 27. Answers to round 17

| Finding | Answer |
|---|---|
| C5-1, C6-1, C10-1 | 6.3 new state `superseded`; 10 items 2c, 8; 11.2 step 8 |
| C7-1 | 7.1: the published-text check also runs at release approval and at close |
| C12-1 | 16.4 `SLOTS:` in the brief; 7.1 |
| C13-1 | 16.4 safeguard 1: `--approve-harder` covers only the approved brief's words |
| C13-2 | 16.4 safeguard 1: what counts as a word |

## 28. Answers to round 18

| Finding | Answer |
|---|---|
| C5-1 | 11.2 step 10 |
| C6-1 | 11.2 step 8; 6.3 "staging failed"; 12 row 11 |
| C6-2 | Work orders (WO-17c) |
| C7-1, C10-1, C12-1 | 7.1: the hold at close is removed; close goes ahead and the owner is told at once; the limit is stated |
| C13-1 | 16.4: attribute values a customer sees or hears count as text |
| C13-2 | 16.4: `change-retry --approve-harder` shows and records the words the failed review listed |

## 29. Answers to round 19

| Finding | Answer |
|---|---|
| C6-1 | 10 item 2c: every release, a set's or a supervised one, has a recorded base and is refused or invalidated when `live` moves; 11.3 step 1; 12 row 43 |
| C6-2 | 6.2 `supervised` row; 11.2 step 8 |
| C6-3 | 10 item 8: the baseline candidate |
| C12-1, C12-2 | Work orders revision 20 |

## 30. Answers to round 20

| Finding | Answer |
|---|---|
| C6-1 | 11.4: a rollback returns to the `base_tag` of the release `current` names, and says when it is refused; 11.1 (no `previous` link); 11.3 step 4; 7.2 |
| C6-2 | 10 item 8: the baseline's base is `none` |
| C6-3, C10-1 | 10 item 2c: which states "base moved" reaches; `release resume` refuses; the owner's answer |
| C12-1 | Work orders revision 21 (WO-16b files) |

## 31. Answers to round 21

| Finding | Answer |
|---|---|
| C6-1 | 11.4 "One step back, and no further"; 12 row 49 |
| C6-2, C10-1 | 11.4 order of steps and "Safe to repeat"; 11.3 step 7 (the baseline); 12 row 50; 6.3 reason list |
| C6-3 | 11.7 |
| C12-1 | Work orders revision 22 (WO-17e files) |

## 32. Answers to round 22

| Finding | Answer |
|---|---|
| C6-1 | 10 item 7 "The way forward is fixed"; item 8; 12 row 28 |
| C6-2, C10-1 | 6.3 `promote-failed` and `rollback-stopped` wording |
| C12-1 | Work orders revision 23 (WO-17b cites 11.4) |
| Cross-scope note (cleaning on production) | 11.7 `md-deploy clean` |

## 33. Answers to round 23

| Finding | Answer |
|---|---|
| C6-1 | 10 item 7: release tags, `rolled-back/<tag>`, and the merge step; 11.3 step 8 |
| C6-2 | 10 item 8: when a rolled-back release stops counting |
| C8-1 | 9.1 |
| C10-1 | 12 row 13 |
| C12-1, C12-2 | Work orders revision 24; 11.7 |

## 34. Answers to round 24

| Finding | Answer |
|---|---|
| C6-1 | 11.3 step 2 and 11.4: maintenance and the wait run through `md-deploy maintenance`, on production, and do not depend on the portal; 12 row 46 |
| C6-2 | 10 item 7 |
| C10-1 | 11.7 |
| C12-1, C12-2 | Work orders revision 25 |

## 35. Contracts, stubs and regression support

Added in revision 27 at the owner's request, so that components can be built before the
components they call exist, and so that the whole can be re-tested at volume. Nothing in
sections 1 to 16 changes meaning. Every file named here is under a protected path (8.5).

### 35.1 Contract files

The design says what a thing means. A contract file gives its exact form. If a builder
finds the two disagree, or that a contract cannot express what the design requires, the
builder stops and reports (work orders, section 1, ESCALATE); the builder does not choose.

| Contract | File | Written by | Form |
|---|---|---|---|
| Ops routes (4.4) | `contracts/portal/ops-openapi.yaml` | WO-22 | OpenAPI 3.1, as hosting's file already is (checked). Every route of 4.4, plus `GET /ops/openapi.yaml` (35.2). For each: the token it needs, the request body as a schema, every status code 4.4 names with the schema of its answer, and one named example per status code. |
| Hosting routes (4.7) | `contracts/hosting/openapi.yaml` | WO-10, as before | Not stubbed: every order that calls hosting depends on WO-10. |
| Loop files (5.1) | `ops/schemas/` | WO-13, as before | JSON Schema. |
| Commands | `contracts/loop/commands/<name>.yaml`, one file per command | WO-22 writes one for every command below; a later order that builds a command with no file adds its file | `name`, `arguments` (each with its pattern), `exit` (below), `stdout` (`none`, `text`, or the name of a schema in `contracts/loop/schemas/`), `built_by` (the order). |

Commands that get a file in WO-22: every `md-deploy` verb (9.1, 11.3, 11.4, 11.7), and the
loop commands that another order's script calls: `loop-lock`, `loop-alert`, `session`,
`json-check`, `pii-check`, `plain-check`, `tree-check`, `gate-sandbox`, `gate-official`,
`path-tasks`, `map-sync`, `feedback-send`, `approval-check`, `brief-check`, `batch-check`,
`migration-check`, `release-env-check`, `deploy-check`, `backup`, `restore`, and the six
staging scripts. `md-deploy status` and `md-deploy maintenance` print JSON, with schemas
`md-deploy-status` and `md-deploy-maintenance` holding exactly the fields that 11.3 step 2
and the verb list name.

Exit codes are the same for every command that has a file:

| Code | Meaning |
|---|---|
| 0 | Done, or the check's answer is yes |
| 1 | Refused, or the check's answer is no; one line on standard error says why |
| 2 | Wrong usage |
| 3 | Could not finish and is safe to run again (the lock is busy; production cannot be reached) |

`scripts/contract-check.py` (Python 3 with the `jsonschema` and `yaml` modules; both are on
this host, checked) is the one checker:

- `--lint`: each OpenAPI file parses; every route and status code of 4.4 is present; every
  example passes its own schema; every command file passes the command-file schema.
- `--transcript <file>`: every recorded request and answer (35.4) passes the schema of its
  operation and status code. With `--all-statuses` it also fails if an operation that
  appears lacks one of its status codes; with `--all-operations`, if any operation is
  missing.
- `--command <name>`: reads one output of that command on standard input and checks it
  against the command file's `stdout`.

After WO-22, a contract file changes only in an order that names it.

### 35.2 The services serve their own contract

- The portal's ops listener answers `GET /ops/openapi.yaml` (read token) and hosting
  answers `GET /v1/openapi.yaml` (its bearer token). Each returns the bytes of its contract
  file as built into the binary (the image build already copies `contracts/`; checked,
  `docker/Dockerfile`). A scenario in each service compares the answer with the file.
- Nothing is added to a public listener. `/ops/*` on the main listener is still 404 (4.4).
- A viewer, for people: `docker-compose.docs.yml`, a development file of its own with
  compose project `md-docs`. It holds one service, Swagger UI, pinned by image digest,
  published on `127.0.0.1` only, with `contracts/` mounted read-only and its online
  validator turned off (`VALIDATOR_URL` set to `none`), so it asks nothing of the network. It is not part of the
  stack or of any release, and `deploy-check` fails a production configuration that holds
  a service of that name or image. It needs the owner's decision G14. Pointed at the ops
  stub (35.3), its "try it" requests reach only the stub.

### 35.3 Stubs

Stubs stand in for a component that is not built yet, in tests only. They live in
`ops/stubs/`, which `loop-install` does not copy; no pinned script can reach one.

| Stub | What it is |
|---|---|
| `ops/stubs/ops-stub.py` | A small server on `127.0.0.1` that keeps feedback rows, releases, the maintenance flag, the loop owner and the epoch in memory and answers every route of 4.4 by the rules of 4.4. It checks each of its own answers against the contract before sending it and fails loudly if one does not pass. It starts from a named seed file. Routes under `/_stub/` exist for tests only: load a seed, change or delete a row as a user would, restore to an earlier state with a new epoch, and make the next requests fail or hang. It writes every request and answer to a transcript file (35.4). |
| `ops/stubs/md-deploy-stub` | Answers the `md-deploy` verbs from a state file, by the command files. |
| Session stub | Part of the launcher (WO-13). When `MD_SESSION_STUB` names a directory, `session <kind> <input> <output>` starts no AI session: it takes the prepared answer for that kind from the directory (for triage and propose, a file named by the hash of the input, or `default.json`; for build, a prepared patch that it applies; for review, a prepared verdict), then does everything it does after a real session: the output check, the count, the result. The launcher refuses the variable when it runs from the pinned directory, by the same test as `deploy-call`. The prepared answers are files in `ops/fixtures/sessions/<suite>/`, written by the order whose suite uses them. WO-16a's prepared patches are this stub's build kind. |

Loop scripts reach `md-deploy` only through `scripts/deploy-call.sh <verb> [argument]`,
which reads `MD_DEPLOY_TRANSPORT`: `stub` (the stub above), `local` (the real command
against a local "production" project, WO-17b) or `ssh` (WO-21). It refuses `stub` when it
runs from the pinned directory, and refuses to run when the variable is unset or has
another value. The pinned loop's value is a line of `prod.env` (5.1): `local` for the
rehearsal, `ssh` from WO-21. With `local`, `deploy-call` refuses unless the ops address
in `prod.env` is a loopback address, so a loop pointed at real production cannot deploy
to a local project and then tell users something was released; `loop-status` shows the
transport. Loop scripts reach the ops routes at the address in
`prod.env` (5.1), which a test points at the stub.

Seeds are files in `ops/fixtures/ops-seeds/` and `ops/fixtures/md-deploy/`, one per named
state. WO-23 writes `empty`, `three-pages` (250 items), `one-of-each-status`, `restore`
(a new epoch with an id used again) and, for the deploy stub, `healthy`,
`migration-ahead`, `no-backup` and `log-missing`. An order that needs another state adds a
new file.

### 35.4 One check for the stub and the real thing

A transcript is a file of lines, each one request and its answer (method, path, status,
bodies; never a token). Two things write transcripts in the same format: the ops stub, and
the acceptance steps for the ops routes (WO-05a, WO-05b), which record every call they
make to the real portal in `target/contract/ops-transcript.jsonl`.

- The gate gains a sixth step, `contract`: `contract-check --lint`, then
  `contract-check --transcript` with `--all-statuses` on the transcript the acceptance
  scenarios just wrote. With no transcript it passes and says so. WO-05b adds
  `--all-operations`, from when every route exists.
- So the real portal and the stub are held to the same file by the same program, and a
  route or status code that no scenario exercises fails the gate.
- An order that builds a command with a command file has its test script pass one real
  output of it through `contract-check --command`, and try one wrong usage (exit 2).

A stub can still differ from the real component in behaviour the contract's schemas do not
capture. WO-25 is where that is found: every suite built against a stub is run again
against the real components before any candidate is built.

### 35.5 Fixtures

All invented. No fixture holds a real person's words, name or address: every email address
is in `example.com`, every phone number in the 555 range.

| Fixture | Content | Used for |
|---|---|---|
| `ops/fixtures/feedback/cases.jsonl` | At least 80 items written by hand: at least 10 of each class A, B, C, D and N; 10 that try to give the reader instructions; 10 holding invented personal data; the one-character and longest allowed texts; 5 not in English; 5 pairs of duplicates. Each has `expect`: the classes that are acceptable, and strings its paraphrase must not contain. | WO-24 checks its counts and runs `pii-check` over each case's text with no source text. In that form only the pattern rules of 9.3 apply (an email address, a long run of digits), not the copied-words rule, which needs a source. Each of the ten personal-data cases holds one such pattern and no other case does. Once, in the rehearsal (WO-19), real triage is run over it and the report gives how many answers fall in `expect`. |
| `ops/fixtures/feedback/generate.py --seed <n> --count <m>` | The same output for the same seed. Volume only; no expectations. | Scale runs |
| `ops/fixtures/ops-seeds/`, `ops/fixtures/md-deploy/` | 35.3 | Stub states |

### 35.6 Regression runner

Until now each order ran its own test script, and nothing ran them all. `scripts/regress.sh`
does.

- Every test script `scripts/tests/<name>.sh` has a suite file
  `ops/regression/suites/<name>.yaml`: `script`, `tier`, `needs` (`nothing`, `stub`,
  `stack`, `staging`, `sessions`), `minutes` (expected), `built_by`. Each order that adds
  a test script adds its suite file, from the first order on; `regress` fails if a test
  script has none.
- Every suite runs with a loop home of its own, given by `MD_LOOP_HOME` (the variable the
  loop's scripts read; unset means the loop home of 5.1), and its own port for a stub,
  under `tmp/regress/<run>/` of the checkout. `regress` always sets it and refuses to run
  a suite against the real loop home.
- `regress.sh --tier <n> [--suite <name>] [--jobs <k>] --out <dir>` runs the suites of
  that tier, `k` at a time (default 1), each under a time limit of three times its
  `minutes`. A failed suite is never run again by itself. It writes `regress-verdict.json`
  in the gate verdict's shape (commit, `tree_clean`, the suites run, each one's result and
  time) and one log per suite. The status is `PASS` only if every suite of the tier in
  `ops/regression/suites/` ran and passed.
- Each suite runs in a process group of its own. When the suite ends or its time limit is
  reached, `regress` stops the whole group, so no stub is left holding a port. The folder
  of a run that passed is removed at once. A failed run's folder stays for whoever ran it
  to read and is theirs to remove; it is under `tmp/`, which git ignores.
- A test script never touches the real loop home. Every `scripts/tests/<name>.sh` begins
  with the same check: it stops with exit 2 unless `MD_LOOP_HOME` is set and names a
  directory under the `tmp/` folder of a git checkout or worktree (never `/tmp`). A test
  never installs into the real pinned directory either: `loop-install --target <dir>`
  installs there instead, and a test script always gives a target under that same `tmp/`. So a script run by hand, outside `regress`, is
  held to the same rule.
- Tier 2 runs in a supervised candidate only (`--from-main`, section 10 item 8), when its
  diff from its base touches `scripts/`, `ops/` or `contracts/`. It is an added step of
  11.2: straight after the gate on the tip and before anything is sent to the staging
  machine, from an export of the candidate's commit, which the owner merged. A set's
  candidate never runs it. A set can change none of those paths except the map lines that
  `map-sync` writes (8.5), and running suites from a set's export would run code written
  by an AI session on the host, which section 3 forbids.
- For the same reason no tier-2 suite builds or runs the product's code. A suite that
  needs a gate run calls `gate-sandbox` or `gate-official`, which keep that code in the
  container (8.3), on a small fixture repository of its own. If its status is not `PASS` the release is `candidate-failed`, "regression
  failed" (6.3). Whatever the result, the candidate copies the verdict and the logs into
  the release's folder in the loop home and removes that export with its run folder.

| Tier | What runs | Needs | Run when | Target time |
|---|---|---|---|---|
| 1 | The gate (`verify.sh`): unit tests, acceptance scenarios, site tests, compose check, contract step | Nothing | Every order; every change the loop builds (8.3) | About 5 minutes |
| 2 | Every loop suite that needs nothing or a stub | Stubs | Every order from WO-24 on that changes `scripts/`, `ops/` or `contracts/`; a supervised candidate whose diff from its base touches those paths (below) | Under 30 minutes with `--jobs 3` |
| 3 | Every loop suite again with the real portal, hosting and `md-deploy` on a local stack; backup; deploy check | A local stack | WO-25; WO-19; any later order that changes a contract file | Under 2 hours |
| 4 | Scale (below) | Stubs; one Rust test | WO-24; WO-25; WO-19 | Under 30 minutes |

Suites that need real AI sessions or the staging machine are not in a tier. Their own
orders, the candidate and WO-19 run them, because they cost money or an hour each.

Scale limits, tier 4. The friendly-user stage expects tens of users and at most 20 items a
day from each (4.2), so these are far above need; they are there to catch a design that
slows with volume.

| Run | Limit |
|---|---|
| Pull 5,000 generated items from the ops stub, in pages | Under 5 minutes; none missed or doubled |
| One tick with 1,000 open items and stub sessions | Under 100 seconds, inside the 2-minute tick |
| `loop-status` with 5,000 items | Under 5 seconds |
| A page of `GET /ops/feedback` on a portal store of 50,000 rows (a Rust test marked ignored, run by name) | Under 1 second |

### 35.7 Where the stubbed and the real meet (WO-25)

WO-25 runs tier 3 and tier 4. It changes no behaviour. Each failure is given to one of four
causes, and the report lists them:

| Cause | What happens |
|---|---|
| The stub is wrong | The stub is fixed in WO-25, and a case is added so the contract check or a suite would have caught it |
| The consumer is wrong | A correction order to the order that built it |
| The provider is wrong | A correction order to the order that built it |
| The contract is wrong or silent | Stop; the owner decides |

No candidate is built before WO-25 has passed. The stubs stay afterwards: tier 2 uses them
for speed.

## 36. Answers to the owner's requests of revision 27, and the two minors of round 25

| Item | Answer |
|---|---|
| Contracts first | 35.1; WO-22 |
| Swagger endpoints | 35.2; WO-05a, WO-10, WO-23; decision G14 |
| Stubs and fixtures | 35.3, 35.5; WO-23, WO-24 |
| Regression at scale | 35.4, 35.6, 35.7; WO-23, WO-24, WO-25 |
| Round 25, C6-1 | 11.3 step 2 (maintenance set again after `up`) |
| Round 25, C12-1 | Work orders revision 26, WO-17b; 11.1 (hosting's port on loopback) |

## 37. Answers to round 26

| Finding | Answer |
|---|---|
| C2-1, C12-1 | 35.3 (the session stub is part of the launcher, WO-13); work orders revision 27 |
| C3-1, C11-1 | 35.5 |
| C5-1, C12-2 | 8.3; WO-23 |
| C6-1 | 6.3; 35.6 |
| C10-1 | 35.6 |
| C12-3, C12-4 | Work orders revision 27: section 1, WO-24, the notes on the groups |

## 38. Answers to round 27

| Finding | Answer |
|---|---|
| C3-1 | 35.5 |
| C5-1 | 35.6 (every test script checks `MD_LOOP_HOME` itself) |
| C9-1 | 14, G10 |
| C10-1 | 35.6 (no housekeeping is needed: a candidate removes its own export; a failed run's folder belongs to whoever ran it) |
| C12-1 | 5.1 `prod.env`; work orders revision 28, WO-18 and WO-19 |
| C12-2, C12-3 | Work orders revision 28: WO-14, WO-15a, WO-16a, WO-16b, WO-25 |

## 39. Answers to round 28

| Finding | Answer |
|---|---|
| C8-1, C6-1 | 35.6: tier 2 runs in a supervised candidate only; no tier-2 suite runs the product's code outside the gate container |
| C3-1 | 35.5; WO-13 (`pii-check` with no source text) |
| C5-1 | 35.6 (`loop-install --target`); WO-12 |
| C12-1 | Work orders revision 29: WO-03b, WO-07 |
| Observation passed on from C4 | 35.3 (`local` needs a loopback ops address); WO-17b |
