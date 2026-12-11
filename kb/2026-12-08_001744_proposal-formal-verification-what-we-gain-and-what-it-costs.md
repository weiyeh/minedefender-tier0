---
type: Analysis
title: "Proposal: formal verification for Tier 0, what we would gain and what it would cost"
description: "Three ways to add formal assurance beside tests, each weighed against the defects this project actually had and against an honest estimate of effort. Proposes one measured first step before any commitment. Not decided: the owner asked for the proposal before choosing."
tags: [tier-0, arb, proposal, formal-verification, property-testing, model-checking, protocol-verification, quality]
status: draft
generated: { by: claude-fable-5-2 (ARB), at: 2026-12-07T20:17:44Z }
sources:
  - id: owner
    resource: conversation 2026-12-08
    title: "Owner: 'are you using a formal proof system for these proofs in addition to actual code and measurements?' and 'Lets make a proposal first and weigh what we gain from it and how long it would take to complete.'"
    author: human:weiyeh
  - id: guidance
    resource: kb/2026-12-07_014700_owner-key-guidance-four-points-every-agent-follows.md
    title: "The owner's four points; points 2 to 4 are what formal assurance would serve"
  - id: escalations
    resource: docs/build-questions.md
    title: "Escalations E-01 to E-11 and the night section of 2026-12-07: the defect history this proposal is weighed against"
  - id: methods
    resource: /opt/git/minedefender/docs/qa-methods/PROPERTY_MUTATION_TESTING.md
    title: "The method library's advisory entry on property-based and mutation testing; no ruling requires formal methods"
  - id: rulings
    resource: tmp/orders/arb-rulings/
    title: "The ARB's rulings of the night of 2026-12-07 (in the working copy /mnt/tmp/minedefender-tier0)"
---

# Proposal: formal verification for Tier 0

## 1. Where we are

Nothing in Tier 0 is formally proven. Every result is a test, a test shown red then
green, a reviewer's planted attack that was refused, or a measurement. That shows a claim
held on the cases tried. Three results are stronger because a machine refuses every
case: the redirect rule (the compiler's lint), the closed lists of destinations (a match
the compiler requires to be complete) and, once built, one container row per customer
(the database). No ruling asks for formal methods; the method library lists
property-based and mutation testing as advisory; no such tool is in `Cargo.lock`.

## 2. What it would have caught, judged against our own history

The fair test of a method is the defects this project really had.

| What went wrong (source) | Tests found it after | Property tests | Model checker on the function | Design specification, all interleavings | Protocol verifier |
|---|---|---|---|---|---|
| Payment: each ruling fixed one path, six QA rounds (E-10) | 6 rounds | likely, in one round | yes, within its bounds | yes, at design time | no |
| "Next unfinished step" decided in two places (F20261205-4) | owner's own test | likely | yes | not its kind | no |
| Two activations at once write two rows (BQ-17b) | found by reading | no | no | yes | no |
| A plans-page exit nobody had listed (arb-h N1) | a generated test | yes, same idea | yes | no | no |
| Redirects written in disguised forms (f20261205-4, 3 rounds) | reviewers' plants | no | no | no | no |
| Tests that depend on time or a freed port (arb-b, arb-w) | load | no | no | no | no |
| Gate rules that parallel branches cannot both satisfy (red integration) | a failed merge | no | no | yes, if the gate's rule had been specified | no |
| Lists and promises with no stated end (E-03, E-07, E-08, E-11) | many rounds | no | no | no | no |

Reading the table honestly: most of the rounds this project lost were lost to
specifications without an end and to tests that depend on the machine, which no formal
tool fixes. Formal methods would have helped on the small decision functions and on the
races. Nothing in our history yet tests the fourth column, because the security
protocols have not been attacked; their risk is in the future, not the past.

## 3. Three approaches

Effort is given in orders (one builder, independent QA, the gate) and is an ESTIMATE,
not a measurement: this project has built none of this before. For scale, a small order
here took one to four QA rounds and a few hours of agent time when its specification was
closed; open-ended ones took ten. Section 4 proposes how to replace the estimates with a
measurement.

### A. In the code, small functions first

1. Property-based tests for the payment settle function and the next-unfinished-step
   function: a tool generates thousands of record states and checks rules that must
   always hold (a payment taken is honoured or marked to be returned, never neither; the
   next step is the same whoever asks).
2. A model checker for Rust on the same two functions, exploring every input within
   stated bounds.

- Gain: closes the "one more case" class on the two functions where a missed case costs
  money or strands a customer. Step 1 runs in the gate on every change, so it also
  guards later edits. No new language.
- Limits: bounded, not unbounded, assurance; says nothing about races or timing.
- Effort: step 1, one order per function (two orders). Step 2, one spike plus one order
  per function. UNVERIFIED: whether the model checker works with this toolchain (Rust
  1.99) and with functions that read the database; the functions may first have to be
  split into a pure decision and its storage, which is one more order each.
- Running cost: property tests add time to the gate's test step (to be measured); the
  model checker is too slow for the gate and would run as its own job.

### B. Specify concurrent designs before coding

A short formal specification of the design (states, steps, what must never happen),
checked over every interleaving, for: activation, payment arriving twice, the loop's
locks and its launcher, and the gate's own history rules.

- Gain: the only approach that finds races before code exists. It would have found the
  two-rows race and the reverted-merge trap. It also forces the specification to have an
  end, which is the discipline this project most lacked.
- Limits: a separate specification language that agents must write correctly; nothing
  ties the code to the specification afterwards except review and tests.
- Effort: one spike to show an agent can write and check one real specification
  (activation); then about one order per design, four designs. Each also lengthens the
  ARB's specification step for such orders.
- Running cost: none in the gate; a check per design change.

### C. Verify the security protocols

A protocol verifier on the signed and sealed envelopes between box and service, the
audit chain, and the passkey sign-in and recovery design before it is built.

- Gain: the properties the owner's points 2 to 4 are about (nobody can impersonate the
  service to the customer; a recorded session stays secret; an entry in the audit chain
  cannot be removed unseen) are exactly what these tools state and check. A flaw found
  here is found before any customer depends on it.
- Limits: specialist tools; it checks the design, not the Rust code; post-quantum
  primitives are modelled as ideal, so it does not check ML-KEM or ML-DSA themselves.
- Effort: the largest. One spike on the smallest protocol (the audit chain's anchor);
  then one order per protocol, three protocols, each likely several QA rounds because
  the reviewers must learn the tool too. The passkey design must exist first (ARB-22).
- Running cost: none in the gate.

## 4. What the ARB proposes

Not a choice among A, B and C yet. One measured step first, because every effort figure
above is a guess:

1. **A1 on one function** (property tests for the payment settle function), as an
   ordinary order with a closed specification. It is the cheapest piece, runs in the
   gate, and its cost in builder time, QA rounds and gate seconds is then a measurement.
2. **One spike for B** on activation, in parallel: can an agent write a specification
   that a checker accepts and that finds the known two-rows race? Yes or no, with the
   time it took.
3. With those two results the owner chooses how far to go. C waits for the passkey
   design in any case, and should be decided together with it.

What this costs before any commitment: two orders. What is known afterwards: the real
price of A and whether B is within the agents' reach.

## 5. What it does not replace

The two things that cost this project the most rounds are untouched by all three:
writing where a promise ends in the first version of a specification, and tests that
wait for an event and never for a time. Those stay the first priority.

## Goal relationship

The owner's product promises a non-technical person that their account cannot be talked
away and their data cannot be taken. Tests can show that the cases we thought of hold;
formal methods are how a promise is shown to hold for the cases nobody thought of, and
this note is about spending that effort where a missed case would break the promise.
