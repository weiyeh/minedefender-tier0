<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 5 scoring, C1 to C6 (design rev 6, work orders rev 5)

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 9.8 | 0 | 0 | 1 |
| C5 Change quality | 8.6 | 0 | 1 | 2 |
| C6 Release | 7.8 | 0 | 2 | 1 |

Result: C5 and C6 are below 9.8. C1 to C4 pass.

## Findings

**C1: no findings.** 4.2 now treats the hidden values as untrusted on POST: an invalid page address is stored as empty, an unknown `prompt` as empty, and the browser type is cut to 300 characters. WO-04a PASS tests each case. The portal sets no global `Referrer-Policy`; only `site.rs:122` does (verified), so the same-origin `Referer` path will arrive. The limits, error pages and acknowledgement are all specified.

**C2: no findings.** The cursor proof holds against the code. `store.rs` has "one SQLite connection behind a mutex. Every method locks for the duration of one short statement sequence", and there is a single `Store::new` at `lib.rs:273` (verified). WO-04a takes `rev` inside the write's transaction. Restore blanking now uses one implementation (`md-portal feedback-blank --from-log`, 4.4 last paragraph, WO-04a and WO-09). Rows in the log either match their identity or are absent before the portal starts, so it is safe (inference).

**C3: no findings.** WO-13 fixes the area list (15 values). 7.1 lets propose raise an item to class D with a reason, and the batch check moves any brief that names a protected path to table 4.

**C4**
- C4-1 | Minor | 11.2 step 1 runs "`approval-check` for every change". 10 item 8 puts `supervised` changes into a `--from-main` candidate. Those changes were in table 4, which "cannot be approved for building", so no approved brief hash exists and `approval-check` (7.1) must fail on them. The design does not say whether they are exempt or what counts as their approval. The safe answer is plain (the ruling recorded by `change-supervise` plus the release approval), so this is Minor. | D 7.1 "Not approvable for building"; D 10 item 8; D 11.2 step 1; WO-17c PASS "`--changes` marks those `supervised` changes `staged`" | Smallest fix: in 11.2 step 1, say that for a `supervised` change `approval-check` checks the ruling and owner record written by `change-supervise`.

**C5**
- C5-1 | Major | The inline test module rule misses test modules that have a visibility modifier. D 10 item 6 defines the module as "a `#[cfg(test)]` line directly followed by `mod <name> {`". Two existing test modules do not match: `crates/md-core/src/lib.rs:50-51` `#[cfg(test)] pub(crate) mod test_support {` and `crates/md-core/src/schemas.rs:257-258` `#[cfg(test)] pub(crate) mod examples {`. The second is commented "One valid example per schema, shared with the other modules' tests." Under the rule as written, only the header line is protected, so a build session can rewrite shared test fixtures. No test disappears or fails, so gate step 4 does not catch it. That contradicts the design's claim that "an existing test's body … cannot be touched". (Verified: the line after every `#[cfg(test)]` in `crates/` was listed. 34 are `mod x {`, 3 are `mod tests;`, 2 are `pub(crate) mod x {`, 3 are single items in `md-hosting/src/store.rs`.) | Smallest fix: define the protected region as the whole item that `#[cfg(test)]` applies to, through its closing brace or semicolon, with any visibility, after any further attributes. Add a WO-11 PASS case: an edit inside `md-core` `examples` is refused.
- C5-2 | Minor | WO-17c FACTS lists "`gate-sandbox` (WO-11)" as what the candidate uses. The candidate needs the official gate on the branch tip (D 11.2 step 1). D 8.3 says `gate-official` "is run only by `change-build` and `release`", and `gate-sandbox`'s "result is never recorded and counts for nothing". The design is unambiguous; the work order's FACT is wrong. This also belongs to C12. | WO-17c FACTS line; D 8.3 | Smallest fix: change it to `gate-official` (WO-11).
- C5-3 | Minor | A "(checked)" claim is still literally wrong. D 10 item 6 and WO-11 FACTS describe "a one-line `#[cfg(test)] mod tests;`" at `md-portal/src/lib.rs:46`, `md-hosting/src/lib.rs:35` and `md-layer1/src/lib.rs:25`. All three are two lines: the attribute, then `mod tests;` on the next line (verified). The rule "that line and the one it applies to" still works, so the consequence is wording only. | `lib.rs:46-47`, `md-hosting lib.rs:35-36`, `md-layer1 lib.rs:25-26` | Smallest fix: say "a `#[cfg(test)]` line followed by `mod tests;`".

**C6**
- C6-1 | Major | The reach rule misses hosting changes that alter customer containers. 11.2 step 9 marks a change `new-accounts` only for diffs in `crates/md-localdefender/`, `backend/site/`, or `md-core` when the device content id changed. Customer container settings are built only when the container is created: `md-hosting/src/docker.rs:95` `create_body` sets the environment, ports and `host_ip` "0.0.0.0" at `:116` (verified). So a hosting change to `docker.rs` or `service.rs` that changes the container spec reaches new customers only, yet gets reach `all`. Existing customers keep the old container and their items show "Released". WO-02 (`MD_PROXY_BIND_IP`) is such a change. This is a real unhandled case, not the G1 owner decision: G1 covers the upgrade mechanism, not this classification. | D 11.2 step 9; D 11.6 "a change to the device or site image"; `docker.rs:95-123` | Smallest fix: add `crates/md-hosting/` paths that build the container spec (or any hosting diff, conservatively) to the `new-accounts` rule while G1 is open.
- C6-2 | Major | Promote and the production check do not account for every compose service. 11.3 step 4 brings up six services (mailbox, layer1, inference-sim, payments-sim, hosting, portal). Step 5 requires "every service container healthy; every service runs the image tag `release.env` names". `docker-compose.yml` also defines `localdefender-a` (:140), `localdefender-box` (:190) and the build-only `site-image` (:273, `/bin/true`, healthcheck disabled), and hosting `depends_on` them (:345-355) (verified). The stated fallback in 11.1 for the demo devices is "they stay defined and unexposed". Under that fallback they are never brought up to a new device tag, so step 5 fails and promote rolls back every device-image release. `site-image` is not mentioned in 11.1, 11.3 or WO-08. The fallback is therefore not workable as written, and the builder of WO-17b has to decide. | D 11.1 last row; D 11.3 steps 4, 5; WO-08 SPEC | Smallest fix: state that the production file drops `site-image` and puts the demo devices under a profile that is never started, or else list them in step 4 and define them in step 5.
- C6-3 | Minor | `precheck` "fails if the release needs a variable production does not have". `docker compose config` fails only for `${X:?}`; with plain `${X}` it warns and substitutes an empty string (inference from Compose's documented behaviour; not run here). The design never says that production variables must use `:?`. The builder can settle this safely. | D 11.3 step 1; D 11.1 "secrets required, no defaults" | Smallest fix: say that every variable in `docker-compose.prod.yml` uses `${X:?}`, and make `deploy-check` enforce it.

## Round-4 findings in my scope (all verified against the text)
- C1 hidden fields: fixed (4.2 `GET /feedback` row; WO-04a PASS).
- C2 how restore blanks rows: fixed (4.4 last paragraph; WO-04a; WO-09 SPEC).
- C3 area list and who may set class D: fixed (WO-13 triage schema; 7.1 paragraph after the checks).
- C4 where the release approval is recorded: fixed (`approvals/release-<tag>.json`, 7.2).
- C5 inline-test rule froze ordinary code: fixed in effect (10 item 6; WO-11 PASS accepts an edit below `lib.rs`'s `mod tests;`). The "one-line" wording is still wrong (C5-3), and a new gap in the same rule is C5-1.
- C5 a set where every change fails never closed: fixed (10 item 2 "A set with no change left closes at the next tick"; WO-16a PASS).
- C5 gate stopped at the first failure: fixed (8.3 container runs `verify.sh --no-fail-fast`; WO-01). The acceptance runner runs every scenario (`run_and_exit` with `fail_on_skipped`, verified).
- C6 base-image and image-setting changes never reached unchanged services: fixed (4.6 content id over the label, the base image id and the inspected config; WO-17c PASS covers a runtime-base rebuild and a `HEALTHCHECK` change). The Dockerfile has a `HEALTHCHECK` per stage (verified).
- C6 which compose files the backward check uses: fixed (11.2 step 7; 8.4; WO-17c PASS).
- C6 a release needing a new production variable: fixed (11.3 step 1 `precheck`; 12 row 40; WO-17b, WO-17d, WO-18), apart from C6-3.

## Other claims I verified
- 39 source files contain `#[cfg(test)]`.
- The migration runner rejects DROP, RENAME, DELETE and TRUNCATE (`md-core/src/migrations.rs:75-90`).
- The login redirect is `/login?next=` with the path only (`error.rs:116-120`).
- `verify.sh` has five steps (`:77-81`), stops at the first failure, and writes its verdict under the tree it runs in (`:13-17`).
- `steps/mod.rs` and the `mod steps;` line in `acceptance.rs` allow append-only step files.

## Not checked
I did not run anything, so these are unchecked: Compose interpolation and `config` behaviour, reproducible `md.content` labels, KVM, n8n, the `claude` flags, the hosting export contents, and how the WO-08 profile question turns out.

Observation, not deducted: D 8.6 accepts deceptive test code as a remaining risk. A new `zz.test.js` could reset `h.results` in the shared site test harness and hide failures from both `run.js`'s exit code and its output (`backend/site/test/run.js:12-14`). The review checklist in WO-16b does not name "changes shared harness state". It is worth adding.

Operating rules: CodeGraph was not used because the task says it hangs on this host, and Graphify was not used. The fallback was read-only Read, grep and sed. No files were written and nothing was started or run.
