---
type: Analysis
title: "Proposal, second part: the tools, the process, the AI agents and the people formal verification would need"
description: "For each of the three approaches of the first part: the tools and what they need to run, the whole process from choosing a target to keeping a result true, which agent does what on which model, and where a person is needed. Tool facts are from general knowledge and none has been installed or tried on this host."
tags: [tier-0, arb, proposal, formal-verification, tools, process, model-routing, people]
status: draft
generated: { by: claude-fable-5-2 (ARB), at: 2026-12-07T20:25:00Z }
sources:
  - id: owner
    resource: conversation 2026-12-08
    title: "Owner: 'Also include what tools we would need. Outline the full process, tech, AI Agents, and people needed to perform it.'"
    author: human:weiyeh
  - id: part-one
    resource: kb/2026-12-08_001744_proposal-formal-verification-what-we-gain-and-what-it-costs.md
    title: "Extends: the first part (gains against our own defect history, three approaches, the measured first step)"
  - id: routing
    resource: /opt/git/secret-tech/prompts/MANDATORY-AI-MODEL-ROUTING-DELEGATION-EXECUTION-POLICY.md
    title: "The owner's routing policy v2.2: which model does what, independent QA, verdict files"
  - id: plan
    resource: plan/2026-12-03_tier0-loop-build-plan.md
    title: "Sections 13 (regression register) and 14 (routing, the specification comes first)"
---

# Formal verification: tools, process, agents and people

Everything about a tool below is from general knowledge. Nothing has been installed,
run or measured here. Each "to check first" is a spike with a stop rule, not a fact.

## 1. Tools

| Approach | Tool | What it is | What it needs | To check first |
|---|---|---|---|---|
| A, step 1 | `proptest` (a Rust library) | Generates thousands of inputs and shrinks a failing one to the smallest example | One new development dependency in `Cargo.lock`; runs under `cargo test`, so inside the gate | Time added to the gate's test step |
| A, step 1 (optional) | `cargo-mutants` | Breaks the code on purpose and reports which breaks no test notices | A separate slow job, not the gate | How long one run takes on md-portal |
| A, step 2 | Kani (a model checker for Rust) | Explores every input of a small function within stated bounds and reports a counter-example | Its own pinned Rust toolchain and a solver, installed beside ours; a separate job | Whether it works beside Rust 1.99 here; whether the two functions can be checked without the database |
| B | TLA+ with its checker TLC | A language for designs as states and steps; the checker tries every ordering | A Java runtime; specifications kept in the repository; a separate job | Whether an agent writes a correct specification of activation that finds the known race |
| B, alternative | `stateright` (a Rust library) | The same idea, with the model written in Rust and run under `cargo test` | One new development dependency; no new language for the agents | Whether it scales to our designs; it is less widely used than TLA+ |
| C | Tamarin or ProVerif | Verifiers for security protocols against an attacker who controls the network | Their own runtimes; long runs; models kept in the repository | Whether an agent can model the audit chain's anchor and get a result a specialist accepts |

Common needs: one pinned tools image for the slow jobs (built with network, run without,
like the gate image); a folder in the repository for specifications and models; each job
writes a log and a verdict file (PASS, FAIL or TIMEOUT, the bounds used, the commit), as
the routing policy requires of every long job; disk space, which this host does not have
today. Every tool named is open source; licences are to be confirmed before adoption.
Fetching a tool is an inbound download and needs the owner's word, as the seccomp profile
did.

## 2. The process, from start to finish

1. **Ruling.** Formal verification is a new method. The owner records that it is used,
   for what, and that its results are a gate for the targets chosen.
2. **Choose targets by a closed rule,** not one at a time: anything on the opus list of
   plan 14.2 that is a decision with more than a handful of states (money, sign-in and
   recovery, consent, the audit chain, activation, the loop's locks, the gate's history
   rules). The list of targets is a table in the plan.
3. **Write the properties in plain words.** For each target the ARB writes what must
   always hold and what must never happen, in sentences the owner can read ("a payment
   that was taken is either honoured or marked to be returned, never neither"). The owner
   approves the sentences. This is the specification's end: only listed properties are
   claimed.
4. **Write the model or the harness.** A builder turns each sentence into the tool's
   form: a property test, a checker harness, a design specification, a protocol model.
5. **Check the check.** An independent reviewer, never the author, does two things:
   compares each formal property with its plain sentence, and breaks the model or the
   code on purpose to see the tool report it. A check that cannot fail proves nothing;
   this is the same red-then-green rule the regression suite uses.
6. **Run it,** as a job with a deadline and a verdict file. Bounds (how many records,
   how many steps, how many parallel actors) are written in the verdict. A result
   "within bounds" is reported as that, never as "proven".
7. **Tie it to the code.** A design or protocol result says nothing about the Rust code
   by itself. For each one: the paths of the code it describes are listed; a change to
   those paths is refused by the gate's tree check unless the specification changed in
   the same commit or a reviewer records that it still fits; and where the tool can
   produce example runs, they become ordinary tests.
8. **Record it.** A register of properties beside the regression register (one row per
   property: the sentence, the tool, the bounds, the commit, the verdict, the kind of
   assurance), and a kb note with the steps to reproduce it.
9. **Keep it true.** Re-run on every change to a listed path, on every upgrade of the
   tool, and at each release. A property that can no longer be checked is reported as
   lost, not left standing.

## 3. The AI agents

| Work | Model | Why |
|---|---|---|
| Choosing targets, writing the plain-words properties, the closed specification of each order, reviewing each finished package | Fable (the ARB) | Design and specification; routing policy section 2 |
| Writing property tests for one function (A, step 1) | opus | Money and sign-in paths; plan 14.2 |
| Writing checker harnesses, design specifications, protocol models | opus | Unfamiliar tools; a wrong model looks like a pass |
| Checking the check (step 5) | a fresh opus, never the author, in its own scratch copy | Independent QA; never a lower model than the builder |
| Building and pinning the tools image; mechanical register rows | sonnet | A script with its suite; documentation |
| Refreshing facts before an order | haiku | Scouts |
| Issuing orders and merging | the executor, as today | No new role |

Known weakness, stated plainly: language models write TLA+, Tamarin and ProVerif far
less reliably than Rust, and a model that is subtly wrong usually passes. Step 5 and the
people below exist because of that. Whether opus is good enough at each tool is exactly
what the spikes measure.

## 4. The people

| Who | For what | When |
|---|---|---|
| The owner | The ruling; approving each target's plain-words properties; approving tool downloads; deciding how far to go after the measured first step | At the start, and once per target |
| An outside specialist in protocol verification | Reading the protocol models and results of approach C before they are relied on. Agents reviewing agents is not enough for a security claim made to customers, and the ARB cannot be the last judge of its own design | Before approach C's results are used; a review of a few models, not a continuing role |
| Optionally, someone experienced with design specifications | Reading the first one or two specifications of approach B to confirm they say what the sentences say | Once, early |
| Counsel | Only if a verified property is ever stated to customers as an assurance (the same rule as for the rights notes) | Before any such statement |

No one else is needed. The owner is the only person required for approaches A and B.

## 5. How long

Still an estimate. In orders: the measured first step is two (one for property tests on
the payment function, one spike on a design specification). After it, approach A in
full is about four to six orders, B about five, C about four with more rounds each and a
specialist's review. On this project a closed order has taken one to four review rounds;
the calendar time depends on how many builders may run at once and on the machine, both
of which were the limit this week, not the method.

## Goal relationship

A promise to a non-technical customer that their account cannot be talked away is only
as good as the cases nobody thought to test. This note says what it would take, in
tools, steps, agents and people, to check those cases by machine and to keep the result
true as the code changes ([first part](2026-12-08_001744_proposal-formal-verification-what-we-gain-and-what-it-costs.md)).
