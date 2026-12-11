# Naming conventions and shared-name registry: Tier 0 feedback loop

Revision 9, 2026-12-04. Owner: the architect (Claude, Fable). Only the architect changes
this file.

This is the one place where every name that more than one order, script or component must
spell the same way is fixed. It was built from the design (revision 30) and the work orders
(revision 29). Where it differs from them, **this file wins**; section 12 lists each
difference.

Rules for builders and QA:

- Use a name exactly as written here.
- A name you need that is not here: stop and ask the executor. Do not invent one.
- QA fails an order that adds a shared name not in this file (score item B4).
- "Owner" below is the order that creates the thing. Other orders only use it.

## 1. General rules

| Kind | Rule | Example |
|---|---|---|
| Script source | `scripts/<name>.sh`, lower case, words joined by `-` | `scripts/loop-tick.sh` |
| Installed script | the same name without `.sh`, in the pinned directory | `loop-tick` |
| Test script | `scripts/tests/<name>.sh`, with `ops/regression/suites/<name>.yaml` | `scripts/tests/gate-sandbox.sh` |
| Environment variable | `MD_` then upper case joined by `_` | `MD_LOOP_HOME` |
| JSON field, database column | lower case joined by `_` | `loop_owner` |
| URL path | lower case joined by `-` | `/ops/loop-owner` |
| State word | lower case joined by `-` | `needs-person` |
| Result word | upper case | `PASS` |
| Schema | `ops/schemas/<kind>.schema.json` | `ops/schemas/item.schema.json` |
| Time in a name | UTC, `yyyymmdd` or `yyyymmddThhmmssZ` | `20261204T101500Z` |
| Time in a field | UTC, `yyyy-mm-ddThh:mm:ssZ` | |
| Service in a variable name | the service name in upper case, `-` becomes `_` | `INFERENCE_SIM` |

## 2. Build-time names (used while the loop is built)

| Name | Meaning |
|---|---|
| `/mnt/tmp/minedefender-tier0` | The working copy, on ext4 |
| `/opt/git/minedefender-tier0` | The original copy; plans and notes are written here and copied across |
| `integration` | Branch that receives every passed order |
| `main` | The owner's branch. No agent commits to it, merges into it or moves it |
| `wo/<order>` | An order's branch, for example `wo/03b` |
| `wo/<order>-c<n>` | A correction to that order |
| `/mnt/tmp/md-wo/<order>` | The order's worktree |
| `level-<n>-pass` | Tag on `integration` after the architect accepts level `n` |
| `WO-<order>: <summary>` | Commit message first line for build work |
| `md-wo-<order>` | Compose project of an order's own stack |
| `MD_TAG=wo-<order>` | Image tag of an order's own stack |
| slot | A number from 1 to 5 the executor gives each running order. `MD_PORT_OFFSET` is the slot times 100 |
| `tmp/orders/<order>/` | The order's required artifacts (build plan section 6) |
| `tmp/handovers/<order>.md` | The order's handover |
| `tmp/spikes/<id>/` | A spike's result and verdict |
| `tmp/verify/<run>/` | One gate run; `<run>` is its start time |
| `docs/build-questions.md` | The question register |

Order ids: `00 01 02 03 03b 04a 04b 04c 05a 05b 06 07 08 09 10 11 12 13 13b 14 15a 15b 16a
16b 17a 17b 17c 17d 17e 18 19 20 21 22 23 24 25`. Spikes: `S1` to `S4`.

## 3. Folders and files

### Loop home

`~/.local/share/md-loop/`, mode 0700, or the value of `MD_LOOP_HOME`. Created by
`loop-install` (owner: WO-12), which creates every folder in this table.

| Path in the loop home | Meaning | Owner |
|---|---|---|
| `machine-id` | 32 random hex characters | 12 |
| `lock` | The one lock file, taken only through `loop-lock` | 12 |
| `intent.json` | The step in progress, written before and cleared after, through `loop-intent` | 12 |
| `hooks/tick.d/` | Steps of a tick, run in name order | 12 |
| `hooks/on-delete.d/` | Steps run when an item is deleted | 12 |
| `status.d/` | Executables that print open state for `loop-status` | 12 |
| `log/tick.log`, `log/alert.json`, `log/clock.json`, `log/status-<yyyy-mm-dd>.json` | Logs. Never any feedback text | 12, 14 |
| `cursor` | Pull cursor | 14 |
| `items/<uid>.json`, `triage/<uid>.json`, `replies/<uid>.json`, `corrections/<uid>.json` | One file per item | 14 (corrections: 15b) |
| `backlog.md` | Class C lines: uid, area, class | 15a |
| `batches/<batch>/` with `batch.json`, `batch.md`, `<change>.brief.md`, `proposed/` | A batch | 15a |
| `approvals/<batch>.json`, `approvals/release-<tag>.json` | Approval records | 15b, 17d |
| `changes/<change>.json`, `sets/<set>.json` | Change and set state | 15b, 16a |
| `worktrees/`, `exports/`, `views/propose/`, `views/propose/input/` | Working folders | 16a, 11, 15a |
| `gate-base/<commit>/tests.json`, `gate-base/<commit>/cache/` | Base test list and build cache | 11 |
| `sessions/<yyyy-mm-dd>.json`, `sessions/canary.json` | Session counts; last canary result | 13 |
| `customer-words.txt` | Words the product already shows | 13b |
| `ease/<record>.json` | Watched-test records | 17e |
| `releases/<tag>/` with `release.json`, `release.env`, `compose/`, `notes.txt`, `report.md`, `candidate-verdict.json`, `candidate.log` | A release | 17c |
| `RELEASES.md` | Release log | 17d |
| `prod.env`, mode 0600 | Keys in section 5 | 14 |

Hook file names are `<nn>-<name>`. Number ranges by owner:

| Range | Owner | Range | Owner |
|---|---|---|---|
| 10 to 19 | 14 pull | 50 to 59 | 16a sets and build |
| 20 to 29 | 14 triage | 60 to 69 | 16b review |
| 30 to 39 | 15a propose | 70 to 79 | 17c to 17e release |
| 40 to 49 | 15b approval and replies | 90 to 99 | 18 housekeeping |

Lock nesting: a script that holds the lock calls other loop scripts with
`MD_LOOP_LOCK_HELD=1`; `loop-lock` then returns at once. No script takes the lock twice
any other way.

### Other fixed places

| Path | Meaning | Owner |
|---|---|---|
| `~/.local/lib/md-loop/` | Pinned directory: installed scripts | 12 |
| `~/.local/share/md-loop-n8n/` | n8n data folder (`N8N_USER_FOLDER`). `~/.n8n` is never touched | 12 |
| `~/.cache/md-loop/vendor/<hash of Cargo.lock>/` | Vendored crates | 03b |
| `/mnt/rde-work/md-loop-backup` | Second-disk copy of the loop home | 18 |
| `/opt/minedefender/env`, mode 0600 | Production environment file | 21 |
| `/opt/minedefender/releases/<tag>/`, `/opt/minedefender/current` | Production releases; link to the running one | 17b |
| `/var/log/md-deploy.log` | Log of every `md-deploy` call | 17b |
| `/usr/local/bin/md-deploy` | Installed production command | 21 |
| `/etc/md/content-id` | Inside every image: SHA-256 of its binary and static files | 03 |

### In the repository

| Path | Owner |
|---|---|
| `ops/schemas/`: `item`, `triage`, `reply`, `correction`, `batch`, `change`, `set`, `approval`, `release`, `review`, `ease`, `staging-verdict`, `release-env`, `gate-step` | 13 (`gate-step`: 01) |
| `ops/gate/Dockerfile`, `ops/gate/required-steps.txt` | 11, 01 |
| `ops/prompts/{triage,propose,build,review}.md` | 13 |
| `ops/stopwords.txt`, `ops/plain-banned.txt`, `ops/plain-allowed.txt` | 13 |
| `ops/first-time-paths.txt` | 13b; later orders add their own lines |
| `ops/n8n/loop.json` (workflow name `md-loop`), `ops/n8n/md-loop-n8n.service` | 12 |
| `ops/stubs/ops-stub.py`, `ops/stubs/md-deploy-stub` | 23 |
| `ops/fixtures/ops-seeds/{empty,three-pages,one-of-each-status,restore}.json` | 23 |
| `ops/fixtures/md-deploy/{healthy,migration-ahead,no-backup,log-missing}.json` | 23 |
| `ops/fixtures/sessions/<suite>/` | the order that owns the suite |
| `ops/fixtures/feedback/cases.jsonl`, `generate.py` | 24 |
| `ops/fixtures/repo/` | The fixture repository used by gate and build suites | 11 |
| `ops/regression/suites/<name>.yaml` | the order that adds `scripts/tests/<name>.sh` |
| `ops/staging/` with `staging-{up,reset,send,run,fetch,shell}.sh`, `recipient.pub` | 17a |
| `ops/deploy/{md-deploy,prod-check}`, `ops/deploy/md-backup.{timer,service}` | 17b, 09 |
| `ops/weekly-review-template.md` | 18 |
| `contracts/portal/ops-openapi.yaml` | 22 |
| `contracts/loop/README.md`, `contracts/loop/commands/<name>.yaml`, `contracts/loop/schemas/` | 22 |
| `docker/base.Dockerfile` | 03b |
| `docker-compose.prod.yml`, `docker-compose.staging.yml` | 08, 07 |
| `crates/md-acceptance/tests/steps/<topic>.rs`: `hosting_maintenance` (10), `feedback` (04a), `feedback_ops` (05a), `whats_new` (06) | as shown |
| `features/hosting/<topic>.feature`: the same four, and `customer_upgrade` (20) | as shown |
| `target/contract/ops-transcript.jsonl` | 05a |
| `tmp/regress/<run>/regress-verdict.json` | 24 |

Staging file set, in this order: one `<service>.tar` per image, `archives.sha256`,
`staging-verdict.json` (owner 17a).

## 4. Commands

Loop commands (source `scripts/<name>.sh`):

| Owner | Commands |
|---|---|
| 00 | `dc` (kept as `scripts/dc.sh`; not installed) |
| 01 | `verify` (kept as `scripts/verify.sh`) |
| 11 | `tree-check`, `gate-sandbox`, `gate-official`; `scripts/test-regions.py` |
| 12 | `loop-install`, `loop-tick`, `loop-status`, `loop-lock`, `loop-intent`, `loop-alert`, `loop-register` |
| 13 | `session`, `json-check`, `pii-check`, `plain-check` |
| 13b | `path-tasks`, `map-sync`, `customer-words` |
| 03b | `build-bases`, `vendor` |
| 14 | `feedback-pull`, `feedback-send`, `feedback-triage`, `feedback-triage-set` |
| 15a | `feedback-propose`, `brief-check`, `batch-check`, `batch-render`, `feedback-scrub` |
| 15b | `batch-approve`, `approval-check`, `feedback-reply`, `feedback-status`, `feedback-hold`, `change-reject`, `change-retry`, `change-supervise` |
| 16a | `set-form`, `set-park`, `set-close`, `change-build`, `migration-check` |
| 16b | `change-review` |
| 08 | `deploy-check <prod file> <rendered config>` (always two arguments) |
| 09 | `backup`, `restore` |
| 22 | `scripts/contract-check.py` |
| 23 | `deploy-call` |
| 24 | `regress` |
| 17b | `release-env-check`; production side `md-deploy`, `prod-check` |
| 17c | `release` with subcommands `candidate`, `resume`, `promote`, `upgrade-customers` |
| 17d | `release-approve`, `feedback-close` |
| 17e | `release-reject`, `rollback`, `ease-record` |
| 18 | `loop-clean`, `loop-metrics`, `loop-backup` |

- Session kinds: `triage`, `propose`, `build`, `review`.
- `md-deploy` verbs: `maintenance`, `load`, `precheck`, `backup`, `up`, `check`, `status`,
  `rollback`, `fetch-backup`, `clean`.
- Command contract files: a loop command is `contracts/loop/commands/<name>.yaml`; an
  `md-deploy` verb is `contracts/loop/commands/md-deploy-<verb>.yaml`. So `rollback.yaml`
  is the loop's command and `md-deploy-rollback.yaml` is the production verb.
- Loop commands take an item as `<uid>`. `id` means the portal's integer row id and is
  used only in the portal and in ops routes.
- Exit codes for every command: `0` done or yes; `1` refused or no, with one line on
  standard error; `2` wrong usage; `3` could not finish, safe to run again.

## 5. Environment variables

| Variable | Meaning | Owner |
|---|---|---|
| `MD_LOOP_HOME` | Loop home, when not the default | 12 |
| `MD_LOOP_LOCK_HELD` | Set to `1` by a script that already holds the lock | 12 |
| `MD_TICK_MODE` | `normal` or `propose` | 12 |
| `MD_SESSION_STUB` | Folder of prepared session answers; refused from the pinned directory | 13 |
| `MD_FAULT` | The one fault switch for tests: a named fault point at which a script stops. Refused from the pinned directory | 12 |
| `MD_DEPLOY_TRANSPORT` | `stub`, `local` or `ssh` | 23 |
| `MD_PROD_PROJECT` | Compose project of the local production | 17b |
| `MD_PROD_OPS_URL`, `MD_PROD_HOST` | Production ops address; production host | 14, 21 |
| `MD_PROXY_BIND_IP` | Address customer proxy ports bind to; default `0.0.0.0`, local `127.0.0.1` | 02 |
| `MD_FEEDBACK_PSEUDONYM_KEY` | Feature switch and key, at least 32 characters | 04a |
| `MD_OPS_BIND`, `MD_OPS_READ_TOKEN`, `MD_OPS_WRITE_TOKEN` | Ops listener and its two tokens | 05a |
| `MD_HOSTING_TOKEN` | Hosting's bearer token; added to the secret table and `gen-secrets.sh` | 07 |
| `MD_BUILD_COMMIT`; build argument `GIT_SHA` | Commit inside each image | 03 |
| `MD_RELEASE_TAG` | Release tag the portal shows; its own variable, default `dev` | 03 |
| `MD_TAG` | Default tag for all eight images; default `phase1` | 07 |
| `MD_TAG_<SERVICE>` | Tag of one image; default `${MD_TAG:-phase1}` | 07 |
| `MD_LOCALDEFENDER_IMAGE`, `MD_SITE_IMAGE` | Full image references hosting uses for customer containers, built from the two tags above | 07 |
| `MD_NETWORK`, `MD_PROJECT` | Compose network and project names | 07 |
| `MD_PORT_OFFSET`, `MD_PORT_<SERVICE>`, `MD_PROXY_PORT_RANGE` | Published ports | 07 |
| `MD_VENDOR_DIR` | Vendored crates folder | 03b |
| `MD_BASE_BUILD`, `MD_BASE_RUNTIME`, `MD_BASE_SITE`, `MD_BASE_BACKUP` | Tags of the four base images | 03b |
| `MD_BACKUP_RECIPIENTS` | Recipients a backup is encrypted to; in the production environment file | 09 |
| `MD_DATA_DIR`, `MD_SIGNUP_MODE`, `MD_COOKIE_SECURE`, `MD_INVITE_CODES` | Existing; unchanged | |

`prod.env` holds exactly: `MD_PROD_OPS_URL`, `MD_OPS_READ_TOKEN`, `MD_OPS_WRITE_TOKEN`,
`MD_PROD_HOST`, `MD_DEPLOY_TRANSPORT`, `MD_PROD_PROJECT`.

`release.env` holds exactly: `RELEASE_TAG`, `RELEASE_COMMIT`, `BASE_TAG` (a tag or `none`),
`PROXY_IMAGE`, the four `MD_BASE_*` tags, and for each image `IMAGE_<SERVICE>_TAG`,
`IMAGE_<SERVICE>_ID`, `IMAGE_<SERVICE>_ARCHIVE_SHA256`, `IMAGE_<SERVICE>_CONTENT`.

## 6. Git names in the running loop

| Name | Meaning |
|---|---|
| `live` | The commit in production |
| `set/<n>` | A build set's branch; the set's id is `s<n>` |
| git tag `<release tag>` | Made by `release candidate` on the release commit |
| git tag `rolled-back/<release tag>` | Added by `rollback` |
| `change <change>: <summary>` | Commit message first line for the loop's own commits |

No remote name is defined: there is no remote.

## 7. Docker names

| Name | Meaning |
|---|---|
| Services and images | `mailbox`, `layer1`, `inference-sim`, `payments-sim`, `hosting`, `portal`, `localdefender`, `site`; image `minedefender/md-<service>:<tag>` |
| Base images | `minedefender/md-{build,runtime,site,backup}-base:<yyyymmdd>` |
| Compose projects | `minedefender-phase1` (the local stack), `md-wo-<order>`, the value of `MD_PROD_PROJECT` |
| Network | `<project>_default` |
| Volumes | `portal-data`, `hosting-data`, `mailbox-data` |
| Customer containers | `md-customer-<id>`, and `md-customer-<id>-prev` during an upgrade. Never touched by a build order |
| Profile | `demo` |
| `contract-docs` | Reserved service name for a contract viewer; not built; forbidden in the production file |

## 8. Database names

| Thing | Names |
|---|---|
| Portal migration | 7 |
| Tables | `feedback`, `feedback_meta`, `feedback_quota`, `releases` |
| `feedback` | `id`, `rev`, `user_id`, `reporter`, `page_path`, `kind`, `prompt`, `text`, `app_commit`, `user_agent`, `status`, `reply`, `release_tag`, `reply_seen_at`, `created_at`, `updated_at`, `deleted_at` |
| `feedback_meta` | `next_rev`, `epoch`, `maintenance`, `loop_owner` |
| `feedback_quota` | `user_id`, `day`, `n` |
| `releases` | `tag`, `name`, `released_at`, `notes`, `feedback_ids`, `withdrawn_at` |
| `onboarding`, new columns | `hardest_asked_at`, `hardest_answered_at`, `connected_at`, `setup_done_at`, `pages_done_at`, `needed_help` |
| Hosting | table `settings` with `key` and `value`; the flag is the row whose `key` is `maintenance` |
| Portal data file | `feedback-deletions.log` |

## 9. State words and results

| Set | Values |
|---|---|
| Job verdict | `PASS`, `FAIL`, `TIMEOUT` |
| Gate verdict | `PASS`, `FAIL`; `PARTIAL-PASS` only with `--steps` |
| Gate step result | `PASS`, `FAIL`, `NOT_RUN`. There is no `SKIPPED` |
| Gate steps, in order | `build`, `clippy`, `test`, `site-test`, `compose-config`, `contract` (from WO-23) |
| `gate-official` stages, by name, never by number | `export`, `tree-check`, `verify`, `test-list`, `path-map` |
| Item, local | `new`, `triaged`, `needs-person`, `proposed`, `deleted`, `lost-on-restore` |
| Item, shown | `received`, `planned`, `later`, `declined`, `answered`, `released_new`, `released` |
| Feedback kind | `problem`, `confusing`, `idea`, `praise`, `unsure` |
| Triage class | `A`, `B`, `C`, `D`, `N` |
| Triage confidence | `high`, `low` |
| Triage area | `landing`, `signup-login`, `plans-checkout`, `activation`, `onboarding-setup`, `dashboard`, `account`, `data-export`, `shop-orders`, `content-pages`, `feedback`, `site`, `device`, `email`, `other` |
| Change | `proposed`, `needs-ruling`, `supervised`, `approved`, `building`, `built`, `reviewed`, `staged`, `live`, `build-failed`, `session-failed`, `review-failed`, `withdrawn`, `rolled-back`, `rejected`, `deferred` |
| Change reach | `all`, `new-accounts` |
| Set | `open`, `parked`, `closed` |
| Release | `candidate-running`, `candidate-ready`, `candidate-failed`, `approved`, `promoting`, `closing`, `live`, `promote-failed`, `rollback-stopped`, `superseded`, `rejected`, `rolled-back` |
| First-time tasks | `sign up`, `sign in`, `pay`, `activate`, `set up a device`, `give feedback`, `read an answer` |
| Path-map classes | a first-time task, or `every-page`, `not-first-time`, `unclassified`; several are joined by a comma and a space |
| Path-map line | three fields separated by a tab: file, region, classes. Region forms: a function name, `type:<Name>`, `slot:<prefix>`, `const:<NAME>`, `*` |
| Suite `needs` | `nothing`, `stub`, `stack`, `staging`, `sessions` |

`SLOTS` means the wording table in `crates/md-portal/src/content.rs`. `SLOTS:` with a colon
is the field of a brief that lists the slot entries a change touches.

Fixed customer texts are spelled as in design sections 4 and 16. A builder copies them from
there and never rewords them.

## 10. Identifier formats

| Identifier | Format | Example |
|---|---|---|
| `uid` | first 16 hex of SHA-256 over `<portal id>` `\n` `<created_at>` `\n` `<reporter>` | |
| `reporter` | first 16 hex of HMAC-SHA3-256(key, user id) | |
| `epoch` | 32 random hex | |
| machine id | 32 random hex | |
| batch | `b<yyyymmdd>-<n>` | `b20261204-1` |
| change | `<batch>-c<n>` | `b20261204-1-c2` |
| batch rows | `c<n>`, `r<n>`, `l<n>`, `d<n>` | |
| set | `s<n>`, branch `set/<n>` | `s3` |
| release tag | `r<yyyymmdd>-<n>` | `r20261204-1` |
| existing-customer entry | `<release tag>-all` | |
| release plain name | `<day> <month> update`, then `, 2` for a second on one day | `4 December update` |
| backup | `backup-<yyyymmddThhmmssZ>` and, for services only, `-services` | |
| ruling | `R<number>` as in the decisions log | `R118` |

## 11. Ports and accounts

| Thing | Value |
|---|---|
| Ops listener | `127.0.0.1:8001` |
| n8n | `127.0.0.1:5678` |
| Ops stub | `127.0.0.1:18001` |
| Staging machine, forwarded SSH | `127.0.0.1:12222` |
| Customer proxy range | `20000-20099` plus `MD_PORT_OFFSET` |
| Production accounts | `md-pull`, `md-deploy` |

Other published ports stay as the compose file has them today; WO-07 records them here
when it gives them variables.

## 12. Where this file changes the design or the orders

| # | Design or order said | Now |
|---|---|---|
| N1 | `MD_TAG`, `MD_TAG_MAILBOX`, `MD_LOCALDEFENDER_IMAGE`, `${MD_TAG:-dev}`: three schemes | Section 5: `MD_TAG` default, `MD_TAG_<SERVICE>` per image, `MD_RELEASE_TAG` separate |
| N2 | Hook folders and `status.d/` not in the loop-home list; no file pattern | Section 3, with number ranges |
| N3 | Lock file, intent marker, session counters, base cache, staging files, release verdict: unnamed | Section 3 |
| N4 | `release.env` and `prod.env` keys unnamed | Section 5 |
| N5 | "Fails step 4" | Gate steps and `gate-official` stages are separate lists; stages are named |
| N6 | "Three base images" and "four targets" | Four base images |
| N7 | Port offset is the order's number times 100 | The executor's slot times 100 |
| N8 | `rollback` and `backup` name two commands each | `md-deploy-<verb>` for the production verbs |
| N9 | `<id>` and `<uid>` both used for an item | `<uid>` in every loop command |
| N10 | Image label `md.content` | File `/etc/md/content-id` in the image |
| N11 | Release tag, batch, change, set, backup, machine id formats undefined | Section 10 |
| N12 | Two question timestamps unnamed; hosting settings table unnamed | Section 8 |
| N13 | `SKIPPED` gate step | Removed |
| N14 | No fault switch; no fixture repository owner | `MD_FAULT` (12); `ops/fixtures/repo/` (11) |

Still to be named, by the order shown, with the architect's approval before merge: the
fields of each schema in `ops/schemas/` (13), the JSON keys of `/ops/status` and of
`md-deploy status` (22).

## 13. Gate run folder (added 2026-12-04, revision 2; owner WO-01)

| Name | Meaning |
|---|---|
| `tmp/verify/<run>/verdict.json` | The run's verdict. `tmp/verify/latest.json` is a copy that names the run folder |
| `tmp/verify/<run>/verify.log` | The run's log |
| `tmp/verify/<run>/steps/<nn>-<step>.json`, `.log` | One step's artifact and its log |
| `tmp/verify/<run>/tests.json` | Every test that ran. Keys: `run`, `commit`, `rust_tests`, `acceptance_scenarios`, `site_tests` |
| Gate flags | `--commit`, `--tree-clean`, `--no-fail-fast`, `--steps`, `--out`, `--base-tests <tests.json>` |
| Verdict fields | `status`, `failed_step`, `failed_steps`, `exit_code`, `start`, `end`, `commit`, `tree_clean`, `steps_run`, `run`, `run_dir`, `log`, `tests`, `steps`, `missing_artifacts`, `incomplete_artifacts` |
| Step artifact fields | `step`, `status`, `exit_code`, `command`, `commit`, `tree_clean`, `start`, `end`, `seconds`, `log`, `log_sha256`, `evidence` |
| Evidence keys | build: `binaries`, `missing`; clippy: `tool_version`, `targets_checked`; test: `tests`, `crates`, `base_compared`, `base_tests_file`, `fewer_than_base`; site-test: `tests`, `node_version`; compose-config: `config_sha256`, `bytes`; any step: `tool_missing` |
| Test results | `PASS`, `FAIL`, `IGNORED` |
| Site test output line | `ok - <name>` or `not ok - <name>` |

## 14. Loop skeleton details (added 2026-12-04, revision 2; owner WO-12)

| Name | Meaning |
|---|---|
| `loop-lock [--wait <seconds>] -- <command>` | Runs the command under the lock. `--wait` is for tests; the default is 120 |
| `skipped-busy` | Status word in `log/tick.log` for a tick that found the lock held |
| `loop-alert fail`, `loop-alert ok` | Count a failed tick; reset the count |
| `loop-intent begin <step> <subject>`, `end`, `show`, `fault <point>` | The intent marker and the fault point |
| `scripts/tests/loop-skeleton.sh` | The skeleton's test script |
| `log/tick.log` status words | `ok`, `fail`, `low-disk`, `skipped-busy` |
| `log/tick-run.out`, `log/tick-run.err`, `log/propose-run.out`, `log/propose-run.err` | Output of the last tick and the last propose run started by n8n |
| `log/alert.json` fields | `failures`, `last_notice` |
| `~/.local/lib/md-loop/tests/` | Installed test scripts |
| `~/.local/lib/md-loop/pinned.json` | What is installed: `commit`, `branch`, `source`, and `installed`, the list of installed names |
| `ops/loop-install.list` | The list of source paths `loop-install` copies, one per line. An order that adds a loop script adds its line. Nothing else is installed |

## 15. Gate details (added 2026-12-04, revision 4; owner WO-01)

| Name | Meaning |
|---|---|
| `RUNNING` | Status in `tmp/verify/latest.json` while a run is in progress. Never a final verdict |
| Gate exit codes | `0` verdict `PASS`; `1` verdict `FAIL` or `PARTIAL-PASS`; `2` wrong usage; `3` the gate could not run (a tool the gate itself needs is missing, the required-steps file is unreadable). A step's own exit code is kept only in its artifact |
| `--allow-dirty` | Lets the gate run on a tree with uncommitted changes; the verdict is then `PARTIAL-PASS` at best. Without it a dirty tree is `FAIL` |
| `ops/gate/test-floor.json` | The least number of tests the gate accepts. Fields: `rust` (crate name to count), `acceptance_scenarios`, `site_tests`, `reasons` (see the floor history rule below). A run with fewer is `FAIL`. Counts only go up, except with a recorded reason |
| `scripts/tests/gate-verdict.sh` | Test script for the verdict function |
| `evidence.binaries[]` keys | `name`, `sha256` |
| `evidence.tests[]` keys | test step: `crate`, `kind`, `target`, `name`, `result`; site-test step: `name`, `result` |
| `kind` values | `unit`, `integration`, `doc`, `acceptance` |
| `evidence.crates[]` keys | `crate`, `tests`, `has_test_targets`, `floor` |
| Scenario name in `tests.json` | `<feature> :: <scenario>` |
| `evidence.floor_base` | test step: short commit of the newest ancestor that changed the floor file, or `none` when no ancestor has one |
| Floor history rule | The gate reads the floor file in every ancestor commit that changed it. A count below the highest it has ever been needs an entry in `reasons` whose `what` is that key and whose `count` is not above the current count. `reasons` only grows: every ancestor's list is a prefix of the current one |
| `note` | Verdict field, present only when `provenance` is `supplied`: fixed text saying the verdict is evidence only to the command that made the export |
| `reasons[]` keys | `date`, `what` (`rust.<crate>`, `acceptance_scenarios` or `site_tests`), `count`, `why` |
| `provenance` | Verdict field: `git` when commit and tree state were read from git; `supplied` when given by `--commit` and `--tree-clean`. A `supplied` run needs `--out`, never writes `tmp/verify/latest.json`, and is evidence only to the command that made the export (`gate-official`) |
| `incomplete_artifacts[]` keys | `step` (or `null` for a problem that belongs to no step), `problems` |

## 16. Tick log and alert details (added 2026-12-04, revision 5; owner WO-12)

| Name | Meaning |
|---|---|
| `log/tick.log` line | `<UTC time> <status word>` then `key=value` fields separated by one space. Keys: `mode`, `hooks`, `seconds`, `reason` |
| `reason` values | `internal-error`, `lock-status-<n>`, `hook-<file name>`, `low-disk` |
| `loop-alert low-disk` | Raises the low-disk notice at once, then at most hourly. Called by `loop-tick` itself |
