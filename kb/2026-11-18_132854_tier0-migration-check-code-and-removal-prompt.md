---
type: Feature
title: "Migration check code and the removal prompt"
description: "After importing on a LocalDefender the box shows a 12-character check code; the portal confirms it against the export and then asks the customer, once, whether the hosted copy is removed. Only their consent removes it."
tags: [tier-0, migration, consent, purge, verification, localdefender]
status: built
generated: { by: claude-fable-5-2, at: 2026-11-18T13:28:54Z }
sources:
  - id: principle
    resource: kb/2026-11-18_125443_tier0-customer-owns-controls-and-monetizes-their-data.md
    title: "Extends: the customer owns, controls and monetizes their data"
    author: claude-fable-5-2
  - id: box
    resource: crates/md-localdefender/src/migration.rs
    title: "Verification::compute, export and import"
    author: claude-fable-5-2
  - id: portal
    resource: crates/md-portal/src/verify.rs
    title: "Check storage, verify and later routes, prompt"
    author: claude-fable-5-2
  - id: contract
    resource: contracts/I11/README.md
    title: "Migration check (added 2026-11-18)"
    author: claude-fable-5-2
  - id: feature
    resource: features/hosting/migration_check.feature
    title: "Three acceptance scenarios"
    author: claude-fable-5-2
---

# Migration check code and the removal prompt

Back to the [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md). This closes the
two gaps left open in
[the customer owns, controls and monetizes their data](2026-11-18_125443_tier0-customer-owns-controls-and-monetizes-their-data.md).

## What the customer does

1. Points their devices at their LocalDefender, then exports on `/account/transfer` (step 1).
2. Imports the bundle on the box (step 2). The box shows a check code, for example
   `7K2M-9QXT-04HD`.
3. Types the code into step 3. Case, spaces and dashes do not matter; `O`, `I` and `L` are read
   as `0`, `1`, `1`.
4. If it matches, a prompt appears over the page: "Your LocalDefender has your data", with two
   answers, **Remove the hosted copy** (after a consent tick) and **Not now, keep the hosted
   copy**. Until they answer, login lands on this prompt.

## What a matching code proves

The code is 60 bits of a SHA3-256 over the bundle id, the head and length of the audit chain
in the bundle, the number of stored connections and the number of connection classes. The
exporting box computes it from what it packed; the importing box computes it from the stores
that are actually live after the import. Equal codes mean that box holds that export, whole.

## What the code is not

- **Not a credential.** It unlocks only a prompt for the logged-in owner. There is no attempt
  limit; failed attempts are audited (`migration.verify_failed`).
- **Not known to the portal.** The portal keeps a hash (table `migration_checks`, migration 6)
  and strips the code from everything it shows or returns, so it can only come from the box.
- **Not proof the box is current.** It proves the export arrived. See the next section.

## How "up to date" is handled

A bundle can be imported only into a fresh box, so a second export cannot top the box up.
The page therefore says "point your devices at your LocalDefender before you export", and the
prompt compares the hosted copy's connection count now with the export's:

- nothing newer: "Your LocalDefender is up to date";
- N newer: it says so, says they would go with the hosted copy, and links to the My data
  download;
- hosted box not answering: it says it could not check.

The customer may still choose either answer in every case.

## What removes data, and what does not

- Verifying, being prompted, and "not now" remove nothing.
- "Not now" is recorded (`migration.removal_declined`) and ends the prompting; step 4 keeps the
  choice. A later successful check asks again.
- Removal is the existing audited purge (`POST /account/migrate/confirm`), reached only by the
  customer pressing the button. Step 4 still allows removal without a verified code, with a
  sentence saying the data has not been confirmed on the box: it is the customer's decision.

## Where it lives

| Part | Place |
|---|---|
| Code computation, `GET /v1/account/verification`, `migration_verification.json` | `crates/md-localdefender/src/migration.rs`, `mgmt.rs` |
| Hash storage, `POST /account/transfer/verify`, `POST /account/transfer/later`, prompt | `crates/md-portal/src/verify.rs` |
| Step 3 form, step 4 choice, prompt placement | `crates/md-portal/src/shop.rs` |
| Login landing on the prompt | `home_for` in `crates/md-portal/src/handlers.rs` |
| Contract | `contracts/I11/README.md`, `contracts/portal/README.md`, `contracts/hosting/openapi.yaml` |

## Verification on 2026-11-18

- Workspace clippy clean with warnings denied.
- Unit and integration tests: box 16 + 32, portal 118, hosting 55, all passing.
- Acceptance: 16 features, 107 scenarios, all passing at concurrency 3. At the default
  concurrency, with the host at load average 45, six scenarios of
  `export_import_bundle.feature` failed on export request timeouts, the known load flake.

## Not verified, and limits

- Nothing was run under Docker or looked at in a browser. The prompt is a CSS overlay with
  plain forms and no script, so there is no focus trap.
- The consent tick is enforced by the browser (`required`), not by the server; the server
  treats the CSRF-protected button press as the consent.
- A LocalDefender has no screen or first-start page yet. Today the box "shows" the code in
  its import answer and at `GET /v1/account/verification`; the customer-facing display belongs
  to the future box interface.
- `scripts/demo.sh` was not extended with the check.
- The prompt and step wording are fixed text, pending the owner's and counsel's review.
