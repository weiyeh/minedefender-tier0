---
type: Status Note
title: "Owner's key principles and data-sale privacy statements of 2026-12-03, set beside the rulings that already cover them"
description: "On 2026-12-03 the owner stated seven key principles (privacy by design and by default, local LLMs only where LocalDefender data is present, frontier models only where none can leak) and a series of statements on buyers, packages, identifiers and mailboxes. Most restate existing rulings; this note records the words and marks what is new. None of it is a ruling until it is in the decisions log."
tags: [principles, privacy, local-llm, frontier-models, buyers, perturbation, mailboxes, data-packages]
status: draft
generated: { by: claude-fable-5-2, at: 2026-12-03T17:55:33Z }
sources:
  - id: owner
    resource: conversation 2026-12-03
    title: "Owner's statements, quoted or closely paraphrased; discussion still open"
  - id: log
    resource: /opt/git/minedefender/docs/architecture/DECISIONS_LOG.md
    title: "Rulings R5, R10, R13, R24, R27, R28, R44, R45, R67, R68, R77, R82, R97 to R108, R110; questions Q76, Q88, Q101, Q104, Q105, Q107, Q108"
  - id: principles
    resource: /opt/git/minedefender/kb/principles.md
    title: "The seven architectural principles of the April architecture document"
  - id: notes
    resource: /opt/git/minedefender/kb/notes/
    title: "Extends: frontier-model-adversary, anonymous-message-service-pseudonymisation-boundary, named-buyers-and-time-limited-grants, pii-sales-time-limited, privacy-request-service, box-mailbox-and-keys, mailbox-registry-and-reply-path, bounded-contribution-and-cohort-cache, quantum-resistant-cryptography"
  - id: open
    resource: /opt/git/minedefender/docs/open_questions.md
    title: "The open questions raised by these statements (OQ-01 to OQ-27)"
---

# Owner's key principles and data-sale privacy statements, 2026-12-03

## Standing of this note

- These are the owner's statements in a design discussion. The owner said: "We need to
  discuss your principles 1-8 before we write anything", and later asked for what is known
  to be saved here and the open questions to be held in
  `/opt/git/minedefender/docs/open_questions.md`.
- Nothing here is a ruling. A ruling exists only when it is in the decisions log, which
  outranks this note.
- Where a statement is already ruled, this note points to the ruling's note and does not
  repeat it.

## The seven key principles (owner's numbering and words)

0. Privacy by design.
1. Privacy by default.
2. A customer can choose to change the privacy of their data in exchange for monetization
   or some other value.
3. "We seek to bring 4th amendment rights to the internet."
4. "LocalDefender must ONLY have local LLMs that are tuned to defend the customer's data."
5. Layer 1 and layer 2 services on the cloud "also must use local LLMs that never leak data
   to frontier systems or third parties."
6. "The cloud layers of minedefender may use frontier models in use-cases where
   localdefender data will not be leaked."

The stated aim: an individual keeps their LocalDefender data private from adversarial
frontier models and other external threats.

| Principle | Already recorded | New on 2026-12-03 |
|---|---|---|
| 0, 1 | `privacy-by-default-and-ownership.md`; architectural Principle 1 | "By design" named as its own principle, ahead of "by default" |
| 2 | Architectural Principle 1 (the only way out is a consented, monetised transaction); R13 | "or some other value" beside monetization |
| 3 | R5 (`warrant-argument.md`); the two Tier 0 notes of 2026-11-18 and 2026-11-19 on ownership and the law of the land | Stated as a principle of the whole product |
| 4, 5 | Architectural Principle 1: no remote LLM API for any request holding customer context or a derivative | Models are "tuned to defend the customer's data"; the rule is stated for Layer 1 and Layer 2 by name |
| 6 | Not recorded before | Frontier models are permitted in the cloud layers, only where no LocalDefender data can leak. How that is decided is open (OQ-02). |

How these seven sit with the seven architectural principles in `principles.md` (one-way
flow, raw and refined boundary, per-miner isolation, audit trail, Product Cards, customer
communication) is open (OQ-01). Nothing said on 2026-12-03 withdraws any of them.

## Additions the delegate proposed, and the owner's answer to each

The delegate (Claude) proposed eight further principles. The owner's answers:

| # | Proposed | Owner's answer | Already recorded |
|---|---|---|---|
| 1 | Derivatives are data | Agreed: "metadata and derivatives should all be protected" | Architectural Principle 1 says "any derivative" for LLM calls only |
| 2 | Assume the buyer has a frontier model | Agreed: a corporate buyer "may feed our k-anonymized data into a frontier model which may retain that data or train using that data". The owner wants the relation to GDPR, CCPA and similar laws discussed in more detail. | R28 covers a frontier-model attacker aimed at one box, not a buyer |
| 3 | Untrusted input never commands | Agreed | R28's design consequences: every external string is hostile input |
| 4 | One door out, closed by default | Agreed, in these terms: one way to push data from Layer-0 (LocalDefender) to Layer-1 (MineDefender Protective Services); data never leaves Layer-1 for Layer-2 (business services) "until it has been k-anonymized or twiddled" | R8, R18 (default-deny egress); R24, R45, R77 (Layer-1 groups and k-anonymises; Layer-2 gets finished products) |
| 5 | The operator cannot read | "the minedefender operators for Layer-1 and Layer-2 should not see any PII directly" | R24 (Layer-2 cannot re-identify); R100 (PII travels unread by MineDefender) |
| 6 | Verifiable, not promised | Agreed | R28 (signed, reproducible images; audit chain anchored off the box) |
| 7 | Models are a supply chain | Agreed | R49 (signed image updates); nothing specific to model weights |
| 8 | MineDefender's own builders never see customer data | Not agreed yet: "make a note to discuss this further" (OQ-03) | Not recorded |

## Buyers

Owner's statements:

- "we only sell to 'known' buyers and localdefender owners can choose who to sell to. They
  explicitly choose who NOT to sell to as well."
- "With known buyers who behave badly they can be blacklisted."

Already ruled: every sale names the buyer and needs the customer's approval of that buyer
(R13); buyers are authenticated companies, sold to directly, with no resale (R99, ruled for
PII). New on 2026-12-03: an explicit refusal list held by the customer, and blacklisting of
a buyer for bad behaviour. The details are open (OQ-08 to OQ-10).

## Sales, expiry and deletion

Owner's statements:

- "Once a sale is done, then for that set of vectors and for that time quanta, it cannot
  be undone."
- "we never grant data access for a perpetual time period or a long time quanta, so these
  data packages sold always expire. In principle, we want them to expire quickly so the
  customer has more control."
- "Expiry is a contract term and enforcable through delete-me statues in GDPR, CCPA, etc."
- The owner asked for a note: "we want to map out all the dimensions of a package and
  optimize these dimensions for privacy (vectors, tx_id, mailbox_id, start_datetime,
  end_datetime, etc)" (OQ-11).

Already ruled: every sale is a grant with a term (R13, R44); delivered copies are not
recalled (R10); at the end of a PII grant the buyer is sent a deletion request by the
Layer-1 privacy-request service (R97, R98). New on 2026-12-03: the preference for short
terms, and the package-dimension mapping. How "cannot be undone" reads beside R13's
"rescind the right" is OQ-17. The delegate's caution that deletion statutes reach only data
that is still personal data is OQ-07; it is the delegate's reading, not counsel's.

## Identifiers and perturbation

Owner's statements:

- "Identifiers that a buyer sees is always by transaction. On our side, there is always a
  mapping of each vector line item back to a mailbox. The mailbox anonymously leads back to
  the LocalDefender and to the customer."
- "typically the vector sold does not have PII on it. Unless the customer opts to sell PII
  to the buyer for a time period, then the buyer would be entitled to match the vector to
  the unexpired PII payload."
- "The vector payload themselves need to be 'twiddled'/perturbed so it makes it difficult
  for an AI to cross match."

Already ruled: buyer-facing customer_ids differ for each sale and the mailboxID stays in
Layer-1 (R105); the mapping store is Layer-1's alone (R24); fresh transaction ids at
release (R77); PII is sold only by opt-in, for a period (R97, R100). New on 2026-12-03:
**perturbation of the vector payload** is required. No ruling or note mentioned noise or
perturbation before; R24's note names re-linking "by timing, volume or vector similarity"
as a threat-model item, and this is the owner's answer to the similarity part. Where and
how the perturbation is done is open (OQ-12 to OQ-14).

## Mailboxes

Owner's statements:

- "MineDefender Layer 1 only knows which mailbox a message goes to, but not who owns the
  mailbox."
- "Only the mailbox owner can open the mailbox to read messages out of it or place
  messages in it for other services."
- "every localDefender could have multiple mailboxes."
- "a localdefender will have the necessary ML-KEM+ML-DSA to access the mailboxes that they
  own."
- "Only a LocalDefender that has been cryptographically authenticated with us through our
  thorough validation process can request that MineDefender create mailboxes on their
  behalf. We need to work out that exact protocol, but I believe it is achievable."

Already ruled: mailboxes are a generic two-way mechanism, several per person, reached with
rotated quantum-resistant tokens (R67, R68, R102); the box requests new mailboxIDs and
Layer-1 allocates and validates (R103, R107); the set-up protocol is a to-do (Q105). New on
2026-12-03:

- Layer-1 does not know who owns a mailbox. Earlier notes call Layer-1 "the only layer
  that holds identity" (`layers-and-interfaces.md`); the two need reconciling (OQ-05).
- The algorithms are named: ML-KEM and ML-DSA. R27 names those families; R82 holds the
  choice until the post-quantum study reports (Q88). Whether the statement of 2026-12-03
  settles it is OQ-22.
- Mailbox creation is limited to a LocalDefender that has passed validation. How that is
  done without telling Layer-1 whose mailbox it is belongs to Q105 (OQ-19).

## What is not in this note

The delegate's suggested answers (perturb on the box, noise that stays the same for a value
and time quantum, blind tokens for mailbox creation, a rule on government buyers, and
others) are not the owner's statements. They are recorded beside the questions they answer
in `/opt/git/minedefender/docs/open_questions.md`.
