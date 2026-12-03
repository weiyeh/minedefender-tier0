<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 23 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 10.0 | 0 | 0 | 0 |
| C8 Security | 9.8 | 0 | 0 | 1 |
| C9 Privacy and the nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement and learning | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.6 | 0 | 0 | 2 |
| C13 Customer ease of use | 10.0 | 0 | 0 | 0 |

C12 is below the 9.8 pass mark because it has two minors. Both are small text fixes, given below.

Method: I read the whole design (all 1820 lines), the whole of the work orders, rubric sections 1 to 3, and policy section 7. I spot-checked FACTS against the code with grep. Graphify and codegraph were not used (codegraph is barred on this host; the targets were known files), so I used Read and grep instead.

### C7 (10.0)
No findings. While no set is formed, queued items stay at "Planned" (D 6.4 row 3 covers `approved`). That is true, because the change is approved and not yet live. After a rollback, the release's items go to "Planned" with the fixed text, and only items already told "released" or "released_new" get it (D 11.4). A rolled-back change can be moved to `supervised` with `change-supervise` (D 6.2, failed-states row) and named with `--changes` in the supervised release. Its items then get "Released" only at close. Nothing claims a fix before it is live, and I found no regression from revision 24. (verified, design text)

### C8 (9.8)
- C8-1 | Minor | D 9.1 says `md-deploy` "accepts only its fixed verbs with a tag matching the tag pattern". That is not true of `clean`, `status` or `backup [services-only]` (no tag) or `fetch-backup <name>` (a backup name). Neither D 9.1 nor WO-17b says that the verbs without arguments refuse any argument. WO-17b's rule, "refuses any other verb or a tag that does not match the pattern", leaves `clean <x>` undecided. For the one deleting verb on a `docker`-group account, the argument rule is the bound that matters. | D line 758 against WO-17b line 348 (verb list). | Change D 9.1 to "accepts only its fixed verbs, each with exactly the arguments WO-17b lists (a tag matching the tag pattern, a backup name matching its pattern, `services-only`, or none), and refuses anything else". Add to WO-17b's PASS: "`clean` and `status` with any argument are refused".
- Why only a minor: the floors still hold. D 11.7 keeps the running release, its base, images any container uses and every tag a kept release names. `clean` takes no target from the caller. Every call is logged twice: D 9.1 logs time, verb, tag and result, and D 11.7 adds "logs what it removed". Docker's own image removal refuses an image a container uses (inference: assumes no force flag; the design does not say). Backups, volumes, the env file and customer containers are outside what D 11.7 covers (release directories and images). So a deploy-key holder cannot point `clean` at the running release, its base, a customer image or a backup. (verified, design text)
- Not deducted: the deploy account can already `load` and `up` any compose files it is sent, so it is close to root on the host. That is the job a deploy key does, it is unchanged from earlier rounds, and D 12 row 17 states the bound.

### C9 (10.0)
No findings. `clean` touches no customer data or backups. D 9.3 and D 9.4 are unchanged. (verified)

### C10 (9.8)
- C10-1 | Minor | The round-22 fix to D 6.3 was not carried into D 12 row 13. Row 13 still says "Rollback fails or stops: … maintenance stays on". D 6.3 now says maintenance stays "as the rollback left it: on, unless the rollback had already turned it off and stopped while undoing the close". An operator reading the failure table gets the old rule. | D line 1191 against lines 383-385. | Row 13: "maintenance as the rollback left it (6.3)".
- The new "no set while production has a migration that `live` lacks" rule is a condition with a defined outcome. No set forms and approved changes wait in the queue (D 10 item 7). `loop-status` names the wait ("waiting for a supervised release that carries migration <n>"). D 12 row 28 covers it, and the procedure note (WO-18 SPEC) covers the way out. Pull, triage, alerts and replies are separate tick steps and go on, so the loop stops cleanly. A second defence: if set formation reads a stale status, the candidate's migration check (D 11.2 step 2) still stops with "burned migration". (verified, design text)
- I rebuilt the release state table. Every state has an exit or is terminal: `candidate-running`, `candidate-ready`, `candidate-failed`, `approved`, `promoting`, `closing`, `live`, `promote-failed`, `rollback-stopped`, `superseded`, `rejected`, `rolled-back`. D 12 rows 1 to 50 are all present (out of numeric order), and every row has an outcome. (verified)

### C11 (10.0)
No findings. D 13 and the weekly-review headings are unchanged and every measure has a source. (verified)

### C12 (9.6)
- C12-1 | Minor | WO-16a's new PASS line, "no set is formed while production has a migration that `live` lacks, and `loop-status` says which", has nothing behind it in the order:
  - Its SPEC cites "D 10 items 1 to 6", not item 7, where the rule is.
  - Its FACTS do not say where production's migrations come from (`/ops/status` from WO-05a; `md-deploy status` from WO-17b).
  - WO-17b is not in WO-16a's "Depends on" column. On the use-before-build question: WO-17b is NOT built after WO-16a. The parallel groups `{15b, 17b} → 16a` (WO line 84) build it first, so the build order is safe, but the dependency table does not show it.
  - The order says nothing about a fixture. It also does not say who owns the code that compares migrations per store: WO-17c builds that check for the candidate, after WO-16a.

  A builder can settle all of this safely (use a fixture, write the comparison in a shared script), so it is not a design decision. | WO lines 71, 327-330, 84; D lines 897-907. | Add "D 10 item 7" to WO-16a's SPEC. Add to its FACTS: "production's migrations: `/ops/status` (WO-05a) and `md-deploy status` (WO-17b, built earlier in the group order; a fixture in this order's tests); the per-store comparison is a script shared with WO-17c, written here". Add 17b to its dependencies.
- C12-2 | Minor | `md-deploy clean` must keep "the release directories of the last 5 releases that went live". It takes no arguments, and production holds no release states (those live in the loop home), so neither D 11.7 nor WO-17b says how production decides "went live". It could be the releases `current` has pointed to, or those that passed `check`. Also, WO-17b's `clean` PASS tests only the floors (running release, base, images in use). It leaves out "every image tag that any kept release names", which WO-18's PASS does test for `loop-clean`. | D lines 1170-1172; WO line 350 against line 390. | In D 11.7: "on production, 'went live' means a release whose `check` passed, from `md-deploy.log`" (or similar). Add to WO-17b's PASS: "`clean` keeps an old device tag that a kept release still names".
- Spot-checks all passed (verified by grep): `check_csrf` `handlers.rs:44`; `verify_state` `:609`; `switch_toggle` `:717`; `notice_action` `:742`; the router merges at `:1019-1025`; `FORGOT_BODY` `content.rs:148`; `slot_line` `:476`; `SEED_PLANS` `store.rs:195`; `0.0.0.0` at hosting `docker.rs:116` and asserted at `tests.rs:1812`; `/login?next=` `error.rs:118`; `no-referrer` `site.rs:122`; `layout` `views.rs:49`; `error_page` `:101`; `TARGET_URL` `smoke.sh:31`; `depends_on` at compose line 345; migrations runner `FORBIDDEN` at `:75` and table `sql_sha3`. `healthz` is at `handlers.rs:982`; the order says 983, which is the body. Not a deduction.
- I walked these orders through: WO-16a (above), WO-17b, WO-17c, WO-17e, WO-18, WO-15b, WO-05a, WO-13b. WO-17b's SPEC now cites D 11.4 and D 11.7, and `clean` has a PASS line. WO-17c's PASS covers the `--includes-rolled-back` migration case, and its SPEC cites D 10 item 7. WO-17e's PASS covers "release-reject of a baseline in promote-failed turns maintenance off". WO-18's SPEC covers the supervised release that must follow a rollback which left a migration. All FILES are real or marked new. The PASS lists of WO-16b, WO-17c and WO-17e are long but unchanged in kind from earlier rounds, so I made no sizing deduction. The order fields match policy section 7, given once in WO section 1.

### C13 (10.0)
No findings. Revision 24 added no customer-facing text. D 16.1 to 16.7 are unchanged, and parts a to h are still designed, checked and measured as in round 22. (verified)

### Round-22 findings
- C10 (D 6.3 maintenance wording): fixed in D 6.3 for both `promote-failed` (the baseline exception; the owner's reject turns maintenance off, and WO-17e's PASS tests it) and `rollback-stopped`. Not carried into D 12 row 13, which is now C10-1. (verified)
- C12 (WO-17b not citing D 11.4): fixed. WO-17b's SPEC cites D 11.4 with the reverse order, and its PASS tests it. (verified)
- Cross-scope note (cleaning on production): fixed in principle by D 11.7's `md-deploy clean` and the `clean` verb and PASS line in WO-17b. The rule is left under-specified (C12-2), and D 9.1's grammar no longer matches (C8-1). (verified)

### Could not check
Nothing was run: the task was read-only. Whether a plain `docker image rm` refuses images that stopped containers use is from general Docker knowledge, not tested here (inference). I did not re-check the facts behind the C1 to C6 sections in depth.
