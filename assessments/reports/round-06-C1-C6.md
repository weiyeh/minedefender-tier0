<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 6 scores for C1 to C6 (design revision 7, work orders revision 6)

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C1 Capture | 10.0 | 0 | 0 | 0 |
| C2 Delivery | 10.0 | 0 | 0 | 0 |
| C3 Understanding | 10.0 | 0 | 0 | 0 |
| C4 Owner control | 10.0 | 0 | 0 | 0 |
| C5 Change quality | 8.6 | 0 | 1 | 2 |
| C6 Release | 9.0 | 0 | 1 | 0 |

C5 and C6 fail the 9.8 pass mark.

## Findings

**C1, C2, C3: none.**
- Revision 7 did not change sections 4.2, 4.4 or the triage rules except the `feedback_quota` cleanup in 4.1, which does not weaken the limit (verified by reading).
- Spot-checks all match the code (verified):
  - `check_csrf` at handlers.rs:44.
  - The login redirect keeps the path only (error.rs:116-121).
  - `layout` at views.rs:49 and `error_page` at views.rs:101.
  - One connection behind a mutex (store.rs:407).
  - `no-referrer` at site.rs:122.

**C4: none.**
- 7.1 lines 476-478 now say what `approval-check` checks for a `supervised` change: the ruling and owner record written by `change-supervise`. WO-15b builds `approval-check.sh` and `change-supervise.sh`, and its SPEC covers that paragraph. WO-17c PASS tests it ("after checking each one's ruling record"). Release approval hashes `release.env`, `notes.txt`, the `compose/` files and the commit (7.2).

**C5**
- **C5-1 | Major | The add-only test rule does not cover new unit-test files.**
  - What: tests in a new unit-test file can later be weakened without any check noticing.
  - Evidence: 10 item 6 says "new unit tests go in new files". But a test path is only a file named `tests.rs`, a `tests/` directory, `crates/md-acceptance/`, `features/`, `backend/site/test/`, or a `#[cfg(test)]` item. The natural Rust form, `#[cfg(test)] mod feedback_extra;` plus `src/feedback_extra.rs`, protects only the two declaration lines in the parent. The new file is not a test path, so a later loop change can edit its assertions freely.
  - Gate step 4 only checks that tests still exist and pass, not what they contain. So the claim in 10 item 6 that "an existing test's body … cannot be touched" fails for tests the loop itself adds.
  - Today every such declaration points at a `tests.rs` (portal/hosting/layer1 lib.rs:46/35/25), so only new code is exposed (verified).
  - Smallest fix: one sentence in 10 item 6, "a file declared by a `#[cfg(test)] mod` line is a test path", or have tree-check refuse a new `#[cfg(test)] mod x;` whose file is not already a test path. Add one tree-check case to WO-11 PASS.
- **C5-2 | Minor | Two of the three "single items" in hosting's `store.rs` are not items.**
  - Evidence: store.rs:263-265 is a struct field (`pub(crate) fail_next: …,`). store.rs:297-298 is a field inside a struct literal. Both end in a comma. The rule's end, "its closing brace or semicolon", does not fit them. Only store.rs:531 (`fn injected`) is a real item (verified).
  - Smallest fix: "or, for a field or struct-literal field, its trailing comma".
- **C5-3 | Minor | The census counts occurrences but says "files".**
  - Evidence: "39 source files contain `#[cfg(test)]`. 34 … 2 … 3 … 3". That adds up to 42. I measured 42 occurrences in 39 files; `schemas.rs` has 2 and `store.rs` has 3 (verified by grep). WO-11 FACTS repeats it, and a builder may stop on "a FACT is false".
  - Smallest fix: "42 occurrences in 39 files".
  - Round 5's "one-line" wording is fixed ("only those two lines are the item").

**C6**
- **C6-1 | Major | The `reach` rule (11.2 step 9) still misses changes that leave existing customers behind.**
  - What: it lists paths, but other changes also alter what a new customer gets and an existing one does not.
  - Evidence:
    - Supervised changes to `docker/Dockerfile`'s localdefender stage (Dockerfile:118-120, assets and settings) or its site stage (216-240), or a rebuilt runtime or site base, change the device or site image's content id. They touch none of the listed paths, so they get `all`.
    - Customer-container settings also come from `runtime.rs` (`CONTAINER_PROXY_PORT`, `CONTAINER_MGMT_PORT` and `CONTAINER_VOLUME_MOUNT`, lines 28-34). Some come from `config.rs` fields (`customer_memory_mb`, `container_env_extra` at lines 97 and 112-116). All are used in `service.rs` `container_spec` and `site_spec` (verified).
  - Result: the item shows "Released" while existing containers lack the fix. Round 5's C6-1 was only partly closed.
  - Smallest fix: base the rule on outcome, not paths. Use `new-accounts` when G1 is not built and either (a) the device or site image's content id changed and the change's diff touches an input of that image, or (b) the diff touches `crates/md-hosting/src/{docker,service,runtime,config}.rs`. Add one WO-17c PASS case for a Dockerfile-stage-only supervised change.

Noted, not deducted:
1. **11.7 `loop-clean`:** "the images … of the last 5 releases" should say it means every tag a kept `release.env` names. Device and site tags carry over while the content is unchanged; removing an old carried-over tag would break the next provision. The safe reading is the natural one.
2. **`deploy-check` (WO-08) is never run per release.** It is not in 11.2 or 11.3, and WO-17b lists it in FACTS but uses it in no SPEC step. So a supervised compose change is checked only by `prod-check`'s port test. This belongs to C8 and C12, which the other reviewer scores.

## Round-5 findings in my scope

- **C4 `approval-check` for `supervised`:** fixed (7.1; WO-15b; WO-17c). Verified in the text.
- **C5:**
  - `pub(crate) mod` is now covered by "whatever its visibility". Line references are correct: md-core lib.rs:50→51 and schemas.rs:257→258 (verified), and WO-11 PASS includes the `examples` fixtures.
  - WO-17c FACTS now names `gate-official`: fixed.
  - The "one-line" wording is fixed.
- **C6:**
  - Reach for hosting `docker.rs` and `service.rs`: fixed as far as it goes; see C6-1.
  - Every compose service: fixed in the 11.1 last row (demo profile for `localdefender-a`, `localdefender-box` and `site-image`, with a stated fallback; verified against the compose file's 9 services).
  - `${NAME:?}`: fixed in the 11.1 last row, and WO-08 `deploy-check` enforces it.

Also confirmed against the code:
- Old code ignores unknown higher migration versions (md-core migrations.rs:141-158), which supports the rollback and backward-check claims (verified).
- The cfg(test) census line numbers.
- `create_body` is in docker.rs:95.

## What I could not check
- Anything needing execution: Compose behaviour on the 2.24+ wrapper, the effect of the `demo` profile on hosting, KVM, n8n, and `claude` flags. These are marked "to verify" with fallbacks and were not deducted.
- Under the op rules, CodeGraph was not used because the task forbids it (it hangs on this host). Graphify was not used: this was a read-only scoring of four named files, so I read them directly and checked the code with grep and sed. No files were written.
