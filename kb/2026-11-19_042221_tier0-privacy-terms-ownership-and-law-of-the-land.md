---
type: Principle
title: "Privacy terms: you own your data, we act only when you ask, and the law of the place where it sits applies"
description: "Owner's statement of 2026-11-19 on what the privacy terms must say, with a variant per jurisdiction stating what the local government may do to hosted data and to data in the home. Includes a draft United States variant for counsel."
tags: [tier-0, principle, privacy-terms, jurisdiction, government-access, fourth-amendment, consent]
status: owner-stated; draft wording unreviewed by counsel
generated: { by: claude-fable-5-2, at: 2026-11-19T09:22:21Z }
sources:
  - id: owner
    resource: conversation of 2026-11-19
    title: "Owner's statement on the privacy terms"
    author: human:owner
  - id: principle
    resource: kb/2026-11-18_125443_tier0-customer-owns-controls-and-monetizes-their-data.md
    title: "Extends: the customer owns, controls and monetizes their data"
    author: claude-fable-5-2
  - id: warrant
    resource: kb/warrant-argument.md
    title: "The warrant argument (ruling R5)"
    author: sa.arb
  - id: us
    resource: kb/privacy_law/us_united-states.md
    title: "United States federal privacy statutes and constitutional background"
    author: claude-fable-5-2
---

# Privacy terms: ownership, action only on request, and the law of the land

Back to the [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md). Extends
[the customer owns, controls and monetizes their data](2026-11-18_125443_tier0-customer-owns-controls-and-monetizes-their-data.md).

## What the owner said

The privacy terms should say:

1. **You own your data.**
2. **We will not do anything with your data unless you ask us to.**
3. **The physical presence of your data is subject to the laws of the land.** For each
   website instance it must be clear what the local government is allowed to do.
4. Example given: deployed in the United States, Tier 0 (hosted) is subject to government
   search and seizure, while a Tier 1 LocalDefender in the home is protected by the Fourth
   Amendment.
5. **A variant is needed for each jurisdiction** so the terms are clear.

## What this requires of the terms

Every instance's privacy terms have three parts, in this order:

| Part | Content | Who may change it |
|---|---|---|
| A. Ownership | You own your data. We do nothing with it unless you ask. | Fixed text in code; the same on every instance |
| B. Where your data is and whose law applies | The country (and state, where it matters) where this instance stores hosted data; that a LocalDefender stores it wherever the customer's home is | Set per instance |
| C. What the government here may do | Hosted copy: who can demand it, with what legal instrument, and whether we may tell you. Data in your home: what protects it and the main exceptions | One counsel-approved variant per jurisdiction |

## What "an instance" means for the build

Not built. Proposed:

- One setting per deployment, the jurisdiction code of the place where the hosted data
  physically sits (for example `us`), using the same codes as [the privacy law section](privacy_law/README.md).
- The content system gains a `jurisdiction:<code>` variant for the legal slots. Part C is a
  legal slot: only an administrator publishes it.
- An instance refuses to open sign-up while no Part C is published for its jurisdiction.
  There is no fallback to another country's text.
- The variant is chosen by where the data sits, never by guessing where the visitor is.
- If hosting location and customer residence differ, both laws can apply; the terms say so
  and the instance should not accept customers it has no variant for.

## Honest limits the wording must respect

These are points where a plain reading of the owner's sentences needs care so that the terms
stay true. They are for the owner and counsel to settle, not settled here.

- **"Unless you ask us to" has one exception that must be stated:** a lawful demand served on
  MineDefender for the hosted copy. That is the very point of Part C, so Part A should read
  "unless you ask us to, or the law of the place where it sits compels us", and Part C then
  says exactly what that law allows.
- **Storing is already doing something.** Hosting, backing up and showing the customer their
  own data happen because the customer switched collection on. The terms should say that
  switching a class on is the request.
- **The Fourth Amendment is strong, not absolute.** Data in a home generally needs a warrant
  on probable cause, served on the customer. Known exceptions include consent, exigent
  circumstances and border searches ([warrant argument](warrant-argument.md)).
- **Hosted data is not unprotected.** The Stored Communications Act sets which instrument is
  needed for which records, and *Carpenter v. United States* requires a warrant for some
  categories held by third parties. "Subject to search and seizure" should be explained as
  "can be demanded from us, sometimes without a warrant and sometimes without telling you".
- **A copy that has left the home is under the law of where it went.** A backup, a sale to a
  buyer, or a hosted copy not yet removed is not covered by the home's protection.
- **Wording about law waits for counsel** (rulings R62, R63). Everything below is a draft.

## Draft variant: United States (for counsel; not published)

> **You own your data.** It is yours, not ours. We do nothing with it unless you ask us to,
> or the law of the place where it sits compels us. Nothing is recorded until you switch it
> on, and nothing is removed until you ask.
>
> **Where your data is.** On the hosted plan your data is stored on our servers in the
> United States. On a LocalDefender it is stored on the box in your home.
>
> **What the government may do with the hosted copy.** Because we hold it, United States
> authorities can demand it from us. Depending on the kind of record, the law lets them use
> a subpoena, a court order or a search warrant, and a court can order us not to tell you.
> We will require valid legal process, hand over only what it names, and tell you unless we
> are forbidden to.
>
> **What the government may do with data in your home.** The Fourth Amendment protects your
> home and your papers and effects against unreasonable searches and seizures. To take data
> from a LocalDefender in your home, the government generally needs a warrant from a judge,
> based on probable cause and served on you. There are exceptions, including your consent
> and emergencies.
>
> **Why this matters.** Moving your data from the hosted plan to your own LocalDefender, and
> then asking us to remove the hosted copy, moves it from our keeping to yours.

## What is not known

- **Only the United States has a basis in the knowledge base.** The privacy law section
  covers data protection law in 200 jurisdictions; it did **not** research government access
  (search, seizure, surveillance, compelled disclosure, gag orders) or constitutional
  protection of the home outside the United States. Each further variant needs that
  research first.
- State law in the United States adds to the federal position and was not surveyed.
- Whether MineDefender may always notify a customer of a demand depends on the instrument.
- Nothing here has been read by counsel, and it is not legal advice.
