---
type: Principle
title: "The customer owns, controls and monetizes their data; nothing is deleted without their consent"
description: "Owner's statement of 2026-11-18: MineDefender never deletes or alters a customer's data until the customer asks. After a move to a LocalDefender the customer is prompted to remove the hosted copy, and it is removed only when they consent."
tags: [tier-0, principle, consent, data-ownership, migration, purge]
status: owner-stated
generated: { by: claude-fable-5-2, at: 2026-11-18T12:54:43Z }
sources:
  - id: owner
    resource: conversation of 2026-11-18
    title: "Owner's statement on data control and removal of the hosted copy"
    author: human:owner
  - id: confirm
    resource: crates/md-portal/src/handlers.rs
    title: "migrate_confirm: the only caller of the hosting purge"
    author: claude-sonnet-5-5
  - id: transfer
    resource: crates/md-portal/src/shop.rs
    title: "transfer_page: the guided move to a LocalDefender"
    author: claude-sonnet-5-5
  - id: cleanup
    resource: crates/md-hosting/src/service.rs
    title: "remove_made and purge"
    author: claude-sonnet-5-5
  - id: enh
    resource: kb/2026-11-18_023805_tier0-enhancements-adopted-and-pending.md
    title: "Extends: enhancements adopted and pending (decision D1)"
    author: claude-sonnet-5-5
---

# The customer owns, controls and monetizes their data

Back to the [Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md).

## The principle, as the owner stated it

The customer's data is **owned, controlled and monetized by the customer**. MineDefender exists
to put a customer's data under their own control.

- MineDefender does not delete a customer's data, or do anything else to it, until the customer
  asks.
- MineDefender's job is to make the privacy-protecting choice as easy as possible. The choice
  itself is always the customer's.

## The mission in one sentence

The owner's words, 2026-11-18: **"We are bringing America's 4th Amendment rights to the
internet."** A person's data should be as secure against search and seizure as the papers in
their own home: held by them, in their own box, reachable by others only with their consent or
a warrant served on them. That is why the hosted Tier 0 copy is a stepping stone and the
LocalDefender in the customer's home is the destination; see the
[warrant argument](warrant-argument.md) (ruling R5).

This is the mission, not a legal claim. Any public wording of the warrant argument waits for
counsel's review (rulings R62 and R63).

## What it means for the move to a LocalDefender

1. The customer receives their LocalDefender and brings their data onto it.
2. The customer validates that the box is up to date.
3. Only then are they prompted: protect your privacy by removing the copy of your data on the
   Tier 0 hosted platform.
4. The hosted copy is removed **only when they consent**. If they do not answer, or say no,
   the hosted copy stays exactly as it is.

## What this rules out

- **Any deletion on a timer.** The original design's "frozen for 14 days, then destroyed after
  a 48-hour warning" (decision D1 in
  [enhancements adopted and pending](2026-11-18_023805_tier0-enhancements-adopted-and-pending.md))
  is not adopted in that form: a clock is not consent.
- **Deletion as a side effect** of cancelling, of a missed payment, of an order shipping, or of
  an administrator's action. None of these is the customer asking.
- **Hiding or burying the choice.** Making removal hard to find fails the "as easy as possible"
  half of the principle just as an automatic deletion fails the other half.

## Monetization

"Monetized by the customer" is the product's thesis: the customer, not a platform, decides
whether their data is sold and receives the proceeds. On the hosted Tier 0 plan nothing is
sold at all (ruling R1); monetization happens only from a LocalDefender, under the customer's
own switches. See [scope and status](2026-11-18_000843_tier0-scope-and-status.md).

## How the build stood when this was written

Checked by reading the code on 2026-11-18:

- **Conforms:** the hosted copy is purged from exactly one place, the customer's own
  `POST /account/migrate/confirm`, with a CSRF check, and the purge is written to the box's
  audit chain and the portal's audit trail. No timer, cancellation path or administrator
  action calls it.
- **Conforms, with a note:** hosting's clean-up after a *failed activation* removes only the
  containers and volumes that the failed attempt itself created. They never held customer data.
- **Gap, fixed the same day:** the removal button existed only on the one-time bundle page; a
  customer who left that page had to export again to find it. It is now on step 4 of
  `/account/transfer`, once an export exists.
- **Gap, open:** "validates it is up to date" is not yet something the system can check. The
  portal cannot see a LocalDefender, so today the customer checks by eye. A verification step
  (compare record counts and the audit-chain head between the hosted copy and the box, then
  offer removal) is enhancement E7 and is not built.
- **Gap, open:** the prompt is a step on a page the customer must visit, not yet a prompt that
  appears on its own once the box is validated.

See also [LocalDefender orders and transfer](2026-11-18_000851_tier0-localdefender-orders-and-transfer.md)
and [per-customer resources and migration](2026-11-18_000846_tier0-per-customer-resources-and-migration.md).

## Status as a ruling

This note records the owner's words. It has not been entered in
`docs/architecture/DECISIONS_LOG.md`; that log is the owner's to amend.
