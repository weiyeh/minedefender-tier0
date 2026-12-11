---
type: Index
title: "The results register: one line per result of every order, for agents to query"
description: "What the files in kb/md-wo-results-register/ hold, what each column means, how an agent should use them, and what the register does not claim. A draft format: shared file formats belong to the architect, who may change it."
tags: [tier-0, md-wo, register, machine-readable, results, arb]
status: draft
generated: { by: claude-fable-5-2 (ARB), at: 2026-12-07T21:06:00Z }
sources:
  - id: owner
    resource: conversation 2026-12-08
    title: "Owner: capture every dimension 'so no future AI will doubt the work that we did and so they will not need to go through the effort again'"
    author: human:weiyeh
  - id: register
    resource: kb/md-wo-results-register/<order>.tsv
    title: "One tab-separated file per order folder, written by sonnet readers for the ARB from the folder notes and the archived evidence"
  - id: index
    resource: kb/2026-12-08_002818_md-wo-index-what-each-order-folder-proved-and-what-can-be-deleted.md
    title: "Extends: the index of the folder notes"
---

# The results register

## What it is

`kb/md-wo-results-register/<order>.tsv`: one line for every result an order showed and
for every item it left open. Tab-separated text, first line the column names. It is the
same knowledge as the folder notes, in a form a program or an agent can filter. The notes
remain the explanation; where the two disagree, the note and the evidence it cites win
and the register line is wrong.

## Columns

| Column | Meaning |
|---|---|
| `id` | `MW-<order>-<nn>`. Stable: cite it, never renumber it. A withdrawn result keeps its line with status `not shown` |
| `order` | The order folder |
| `claim` | The result in one sentence |
| `kind_of_evidence` | `test`, `red then green`, `planted attack`, `measurement`, `by construction` or `review only`. None is a formal proof |
| `commit` | The commit at which it was shown |
| `recipe_note` | The note that holds the steps to reproduce it |
| `recipe_complete` | `yes` if commit, command, expected output and original output are all recorded |
| `run_time_s` | Seconds the recipe ran, or `not recorded` |
| `independent` | `builder` (shown only by whoever built it), `qa` (confirmed by an independent reviewer) or `reproduced` (shown more than once) |
| `load_sensitive` | `yes`, `no` or `unknown` |
| `valid_while` | The paths the result rests on; a change to any of them means it must be shown again |
| `guards` | The regression rows or tests that turn red if it comes back, or `none` |
| `status` | `shown`, `not shown` or `open` |
| `last_verified` | The date it was last shown |

## How an agent uses it

- Before redoing work: look for the claim. `status` shown, `recipe_complete` yes,
  `independent` qa or reproduced, and none of the `valid_while` paths changed since
  `commit` (`git diff --stat <commit> HEAD -- <paths>` is empty): rely on it.
- Before changing a file: search `valid_while` for its path. Every line found is a result
  the change puts in question; its `guards` are the tests to run.
- Before trusting a result: `independent` builder, `guards` none, or `load_sensitive`
  yes are the three reasons to look harder.
- `status` open or not shown is the list of what is still owed.

## What it does not claim

It is a record of what the evidence showed on the dates given. Nobody re-ran the recipes
when the register was written. A line is as good as its `kind_of_evidence`: a `review
only` line is someone's reading, not a run.

## Keeping it true

A result shown again gets a new `last_verified`. A new result gets the next number of
its order. The format is a proposal by the ARB; the architect owns shared names and file
formats and may move it beside the regression register.

## Goal relationship

Twenty-three notes are too many to read before every change. One table that says what
was shown, how firmly, and what would undo it is how the work of these orders stays
usable without being repeated.
