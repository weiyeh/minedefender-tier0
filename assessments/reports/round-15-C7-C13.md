<!-- Full report of an independent scorer, saved unchanged. It is the scorer's own text. -->

## Round 15 scoring, C7 to C13

| Criterion | Score | Blockers | Majors | Minors |
|---|---|---|---|---|
| C7 Closing the loop | 9.8 | 0 | 0 | 1 |
| C8 Security | 10.0 | 0 | 0 | 0 |
| C9 Privacy and nine rules | 10.0 | 0 | 0 | 0 |
| C10 Resilience and operation | 9.8 | 0 | 0 | 1 |
| C11 Measurement | 10.0 | 0 | 0 | 0 |
| C12 Executability | 9.8 | 0 | 0 | 1 |
| C13 Customer ease of use | 8.0 | 0 | 2 | 0 |

C13 is the only criterion below the 9.8 pass mark. Every finding below rests on file and line evidence; each is marked verified or inference.

### C7 Closing the loop: 9.8
- C7-1 | Minor | A wording fix can be released and announced while customers still see the old text. The loop changes a slot's built-in text in code, but a text published through `/admin/content` takes precedence over it. The propose session sees only a checkout of `live` and is never told which slots have published text. So a fix to such a slot is reported "Released" and goes into "What's new", while the page still shows the published text. | Verified: `content.rs:1-10` ("that text shows until something is published for the slot"; the most specific published variant wins), `content.rs:449` `is_overridden`; design D 7.1 inputs to propose (line 468-470); `grep -i override` finds nothing in the design. | Smallest fix: one sentence in D 7.1. Either list the slots that have published text in the propose input, or have `batch-check` mark a change whose `TEXT` alters a slot with published text, so the owner decides at approval. I graded this Minor, not Major, because it needs an override on that exact slot, and the owner, who controls overrides, approves the brief. You may weigh it as Major.
- Otherwise the round-14 state holds. D 6.4 derivation and send rule, D 11.3 step 8 and D 11.4 are unchanged in substance (verified by reading). Revision 16's `change-retry --approve-harder` sends a requeued item no new text: the item stays "Planned" (D 6.4 row 3).

### C8 Security: 10.0
- No findings. The revision-16 additions keep the boundary. `change-retry --approve-harder` runs in the owner's terminal and refuses a pipe (D 7.1 lines 499-501; WO-15b PASS). Map lines written by `map-sync` are left out of the review's diff, and sessions cannot edit the map, which is a protected path (D 8.5, D 16.4). Verified by reading.

### C9 Privacy and the nine rules: 10.0
- No findings. Nothing in revision 16 touches data flows. `ease-record` stores no name (D 16.5). Content published by editors is not feedback data. Verified by reading.

### C10 Resilience and operation: 9.8
- C10-1 | Minor | The state after a retried review is stated two different ways. D 6.2's row for the failed states says `change-retry` moves `session-failed` to `approved`. But D 6.2's `built` row says "a retry runs the review only", and D 10 item 2 (new in revision 16) keeps a change whose review ended `session-failed` in its place with its commits. An `approved` change is one the tick builds when its turn comes (D 6.2 `approved` row), so the transition table contradicts the rule. A builder writing the state enumerations for WO-13 and WO-15b would pick `built` (the review is run again), but the table does not say so. | Verified: design lines 349, 353, 808-813. | Smallest fix: in the D 6.2 failed-states row add "for a change whose review ended `session-failed`: `built`, and the review runs again (10 item 2)".
- Every row of D 12 has an end state; row 13 is the stated exception, with the owner deciding (verified, lines 1100-1149). D 6.3 agrees with D 11.3, 11.4 and 12 rows 12, 13, 32, 34 and 37. With the exception of C10-1, D 10 item 2 agrees with 6.2 and 6.4 row 3: an item linked to a change whose review ended `session-failed` shows "Planned", and the candidate does not start while that change is neither `reviewed` nor out of the set (D 11.2).

### C11 Measurement and learning: 10.0
- No findings. D 13 and 16.6 are unchanged. `loop-status` shows the count of `unclassified` map regions (D 16.4; WO-18 PASS).

### C12 Executability: 9.8
- C12-1 | Minor | The common rule on the path map names too few kinds of region. Section 1 "Path map" makes an order update the map when it "adds, renames or removes a function, type or slot prefix". Revision 16 added `const:<NAME>` regions and top-level JavaScript `var`/`const`/`let` regions (D 16.4 "Format"), and the rule does not name them. An order that adds a constant (for example the D 4.5 notice text held as a `const` in WO-04b) is not told to add a map line. The gate's `path-tasks --check` would fail, so a builder can settle it safely. | Verified: work orders line 30; design lines 1384-1390. | Smallest fix: "a function, type, slot prefix or top-level constant, static or JavaScript binding".
- Executed in my head: WO-13b, WO-15a, WO-15b, WO-16a and WO-16b, plus WO-04b, WO-06 and WO-17d.
  - FILES: all real or marked new. WO-13b extends WO-11's `test-regions.py` and `gate-official.sh` and WO-12's `loop-install.sh`; all three precede it.
  - FACTS, all verified on this host:
    - `content.rs:148` is `FORGOT_BODY`.
    - `SLOTS` is at line 151 and `slot_line` at line 476.
    - There are 29 slot prefixes.
    - The portal has 17 non-test files and 532 `fn` lines ("about 530").
    - The named JavaScript variables exist: `MESSAGES` at `box.js:26`, `STARTS_OFF` and `NEVER_SOLD` at `fixed.js:23-24`, `DEVICE_KIND_LABELS` at `render.js:19`.
    - "92 declarations" is right for top-level functions. A 93rd, `function call`, is nested inside `box.js:41` and lies inside its enclosing region, so nothing is lost.
  - SPEC and PASS agree with the design:
    - WO-15b tests `--approve-harder` on an unmarked row and `change-retry --approve-harder`.
    - WO-16b tests `FORGOT_BODY`, a dashboard wording fix, a `notice_action` step, and the `session-failed` review path.
    - WO-15a's 19-word "What's new" test matches the 18-word limit at batch time.
  - Order: the dependency table and the parallel-groups line are consistent. WO-15a reaches WO-13b through 14 → 05b → … → 04a; WO-16a reaches it through 15b. No group pairs two map-editing or two step-file orders.
  - Size: WO-13b is the largest order (classifying about 530 functions plus the site code). It is within one handover if it uses whole-file lines, so no deduction.
  - Not deducted: WO-06 FILES lists `handlers.rs` twice (cosmetic). D 7.1's "may make a first-time task harder" mark has no stated refusal at `batch-approve`; I read it as a warning, with enforcement at review, which is consistent with WO-15b PASS.

### C13 Customer ease of use: 8.0
- C13-1 | Major (part e; also f) | The design claims the map covers every piece of customer-facing code ("classifies every function and every page-text slot of the customer-facing code", "none can be left out", "whatever form customer text takes in the code"). In fact it covers only `md-portal/src/*.rs` and `backend/site/pb_hooks/lib/`. Customer-visible words of the first-time task "set up a device" live elsewhere:
  - (1) The device proxy's refusal page, shown in the browser when a customer who has just set the proxy opens a plain-HTTP page before switching anything on: "MineDefender: egress is off for connection class "…" (R8 default-deny). Enable it on the switchboard or act on its notice." (`crates/md-localdefender/src/proxy.rs:376-381`). It is full of internal terms, so a "confusing" report about it is likely, and a fix to it would be a natural change for the loop to build.
  - (2) The `Proxy-Authenticate` realm shown in the device's password prompt (`proxy.rs:39`).
  - (3) The category words in the dashboard notice row where the first switch-on happens, such as "os-telemetry" and "cdn". They come from the device's catalogue (`md-localdefender/assets/catalogue.json`; rendered via `views.rs:505`, `s(n, "category")`).

  A loop-built change to any of these touches no mapped region, and "No line escapes" applies only to covered files. So it gets neither the program's harder check at review nor the `--ease` statement at release. Only the brief's own `TASK` and the batch's `NEW WORDS` mark remain. The design does not state this limit anywhere: `grep` for localdefender, catalogue, proxy.rs and pb_public in D 16 finds nothing. Verified. | Smallest fix: either add the device crate's customer-facing text (`proxy.rs` responses, `assets/catalogue.json` categories) to "What it covers", as file-level `*` lines classed "set up a device", or treat any diff under `crates/md-localdefender/` or `md-core` classification data as touching "set up a device". Then state the boundary in "What remains".
- C13-2 | Major (part e) | The design files `store.rs` as `not-first-time` as a whole ("a file that renders nothing and only stores… (`store.rs`, …) is `not-first-time` as a whole, with one `*` line", D 16.4). But `store.rs:195` `SEED_PLANS` holds the plan names and summaries shown on `/` (sign up, `handlers.rs:181`), `/plans` and the checkout confirmation (pay, `views.rs:239-250`). By the design's own rule ("supplies words for a page of that task") that region is first-time. The summaries carry internal words ("container", "connection metadata", "switch a class on"). They are seeded with `INSERT OR IGNORE` (`store.rs:439`), so a wording fix would also land in `store.rs`. Such a change is classed `not-first-time` by the design's explicit instruction, which bypasses the harder check and `--ease`. A WO-13b builder also faces a conflict between the example list and the rule. Verified. | Smallest fix: drop `store.rs` from the whole-file list and map `const:SEED_PLANS` (and the seeding function) as "sign up, pay". Add a WO-13b PASS line for a diff inside `SEED_PLANS`.
- Parts re-confirmed, no deduction:
  - (a) D 16.1.
  - (b) D 4.2 and 16.3.
  - (c) The new-answer notice, with the openly stated limit for users who do not come back (16.3).
  - (d) D 16.2 `plain-check`.
  - (f) D 16.5: `--ease not-watched` is an explicit, recorded owner decision, as in earlier rounds.
  - (g) D 13 and 16.6.
  - (h) D 16.7.
  - (e) Inside the covered files the gap is closed by rule (verified by reading). Every changed line is either inside a region, including `const:` regions and JavaScript top-level bindings, or counted as `unclassified`, and `unclassified` brings both the harder check and `--ease`. The remaining risk of a wrong class is stated in "What remains", apart from C13-2, where the design itself prescribes the wrong class.
- Boundary checked, not deducted:
  - `pb_public/assets/site.js` adds only the CSRF header and has no text; `site.css` styles the private site, which is not a first-time task (D 16.1).
  - `pb_hooks/main.pb.js` is a route table with no text.
  - `pb_migrations` holds the collection schema only.
  - `md-hosting` error messages: I found no path that shows them to a customer (`http.rs:13`); not checked exhaustively.
  - The `md-payments-sim` checkout page (`lib.rs:397-417`) is a simulator, not the production payment page.
  - `paystub.rs` is inside the covered files.
  - `lessons.json` (`start.rs:24`) is shown on `/learn` and the dashboard lessons, neither of which is a first-time page.
  - Runtime edits through `/admin/content` are not loop-built changes, so rubric (d) and (e) do not require the loop to cover them. Their one effect on the loop is C7-1. Their other effect, words missing from `customer-words.txt`, only makes `NEW WORDS` stricter.

### Round-14 findings
- C12 minor (does `batch-approve` accept `--approve-harder` on a row it did not mark): fixed. D 7.1 lines 496-501 and WO-15b PASS. Verified.
- C13 major (top-level constants and variables lay in no region of the map): fixed for the covered files. `const:` regions, JavaScript bindings, the `FORGOT_BODY` line in the known content, and "No line escapes"; WO-13b and WO-16b test them. Verified by reading. The claim that nothing can be left out still fails outside the covered files and for `store.rs` (C13-1, C13-2, both new).
- C13 minor (no way to give the harder approval after a failed review): fixed. `change-retry <id> --approve-harder` (D 7.1, 6.2; WO-15b and WO-16b PASS). Verified.

### Not checked
- `md-hosting` text reaching customers, beyond one grep.
- Whether a phone shows the proxy's 403 body or the realm. Browsers do show a 403 body on plain HTTP and do not show one for a refused HTTPS tunnel (inference).
- The "21 duplicated function names" fact.
- Whether `/c/...` covers the relayed private-site pages.
- I ran no commands that change anything, made no writes, and used about 27 tool calls.
