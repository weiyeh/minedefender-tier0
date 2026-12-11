---
type: Index
title: "Index: what each order folder under /mnt/tmp/md-wo proved, where its evidence is kept, and what can be deleted"
description: "One row per order folder (23): the key things shown, how many of its results can be reproduced from the record, how much disk it frees, and what must stay. Each row points to that folder's own note. Written before the folders are deleted to free the build disk."
tags: [tier-0, md-wo, proof, index, disk, evidence-archive, arb]
status: draft
generated: { by: claude-fable-5-2 (ARB), at: 2026-12-07T20:28:18Z }
sources:
  - id: owner
    resource: conversation 2026-12-08
    title: "Owner: capture the knowledge and the proof of each md-wo folder in /opt/git/minedefender-tier0/kb/, with enough to reproduce the proof; show a table of what each proved and whether it can go"
    author: human:weiyeh
  - id: notes
    resource: kb/2026-12-08_*_md-wo-<order>-what-it-proved.md
    title: "The 23 folder notes, written by three sonnet readers for the ARB from the evidence in each folder"
  - id: archive
    resource: /opt/git/minedefender-tier0/archive/md-wo/
    title: "56 archives, 185 MB: each folder's evidence, the small text results of its scratch folders, and its scripts"
  - id: formal
    resource: kb/2026-12-08_001744_proposal-formal-verification-what-we-gain-and-what-it-costs.md
    title: "Why 'proved' here means shown by running code, not formally proven"
---

# What each order folder proved, and what can be deleted

## How to read this

- "Proved" means shown by running code: a test, a test seen failing and then passing, a
  reviewer's planted attack that was refused, or a measurement. Nothing here is a formal
  proof. Each folder note says which kind each result is.
- "Recipes" is how many of the note's results carry the full steps to reproduce them
  (commit, command, what you should see, where the original output is). A result without
  a recipe is listed in its note as not proven, with the words "the command was not
  recorded".
- The recipes were taken from the evidence. Nobody has re-run them.
- The ARB checked that all 23 notes exist with all eight sections, that the archives
  hold no file named like a key, an environment file or a credential, and two results
  against the archived evidence (arb-b's 10 of 10, order 26's 465 cases). It did not
  check every claim. The figures are the readers'.
- "Delete" means the folder's compiled output and scratch copies. "Keep" names what
  must stay on disk. Git branches are not folders and are not deleted by any of this.

## The table

| Folder | State | Key things shown | Recipes | Can delete | Must keep |
|---|---|---|---|---|---|
| 01 | merged | The gate passes only on a clean tree; the test-count floor cannot be lowered without a reason; a forged git environment is refused | 3 of 4 | 8.0 GB | nothing (scripts archived) |
| 01b | merged | The "argument list too long" gate failure: cause measured, values moved to files, output byte-identical | 4 of 5 | 9.3 GB | nothing |
| 02 | merged | The proxy bind address is validated and reaches the real container; an invalid value stops the service | 6 of 6 | 4.4 GB | `tmp/dockercfg`, `tmp/invite-override.yml`, and the demo customers' files in `tmp/demo`: the owner decides |
| 03 | merged | The health page reports only a well-formed commit; the content id is the same across rebuilds and changes only for the service that changed | 7 of 9 | 0.04 GB | nothing |
| 10 | merged | Hosting counts work in progress; maintenance refuses new work while running work finishes; the flag survives a restart and fails safe | 8 of 10 | 1.6 GB | nothing |
| 12 | merged | The loop skeleton, from 17 failing cases to 106 passing; the scheduler listens on this machine only | 4 of 5 | 0.2 GB | nothing in the folder. The RUNNING loop lives in `~/.local/share/md-loop` and is not part of this |
| 13 | merged | The session launcher with one limits table and a canary; the personal-data check passes all 86 owner-set examples; planted objects in the loop home are refused | 4 of 5 | 0.3 GB | nothing (two secret-looking test fixtures were left unarchived) |
| 22 | merged | The contract checker: 974 cases under two Python versions, 139 rules each with a case, every rule's removal caught | 6 of 9 | 58 GB | nothing. The full per-case output of each mutant exists only in the folder and goes with it |
| 26 | merged | 40 earlier defects each given a test; regression became the sixth gate step; where the gate's promise against forgery ends | 5 of 5 | 7.8 GB | nothing (scripts archived) |
| 26b | merged | Product tests run under a controlled toolchain; four page checks failing then passing; steering files outside the repository refused | 4 of 5 | 2.0 GB | nothing |
| 26c | merged | The regression suite's false failures under load removed; the time limit set per executed case from measurement | 3 of 5 | 64 GB | nothing (scripts archived) |
| f20261205-1 | merged | The administrator creates, lists and withdraws invitations; sign-up stays invite-only | 6 of 7 | 0.05 GB | nothing |
| f20261205-2 | merged | Every refusal is shown to the customer; every redirect is a path | 4 of 6 | 0.2 GB | `tmp/dockercfg/.token_seed`: the owner decides |
| f20261205-3 | merged | One settle function for every payment answer, over a generated table of 288 cases; 10 of 10 mutants caught | 9 of 9 | 0.3 GB | nothing |
| f20261205-4 | merged | A customer returns to the next unfinished step (60 of 60); redirects only in one module, enforced by the compiler's lint | 8 of 9 | 16 GB | nothing |
| f20261205-5 | merged | Hosting refuses a proxy address pair a phone cannot use; the network compose file refuses an unset address | 6 of 6 | 12 GB | nothing (its backup branch is in git, not in the folder) |
| merge-arb-b | abandoned merge | Why the merge failed: one scenario of 124, and the floor-history rule; why integration is red | 4 of 5 | 8.7 GB | nothing |
| daily-run5 | finished runs | Why daily runs 5 and 6 failed: a missing test environment, then a full disk | 6 of 7 | 3.5 GB | the folder, only if a run 7 is wanted; its `.env` copy was never opened or archived |
| 11 | NOT merged | The sandboxed gate; which system calls the filter refuses and by what mechanism; git's ownership rule inside the container measured | 8 of 9 | 27 GB, plus 25 GB of loop-home scratch (`lh`, `lh2`) whose results are archived | source, git link, `tmp/orders`, `.venv` |
| arb-b | NOT merged | The cause of the flaky hosting test (10 of 10 failing, then 10 of 10 passing); a test address that must be dead is held | 6 of 7 | 17 GB | source, git link, `tmp/orders`, `tmp/scripts` |
| arb-g | NOT merged | One source for which regression tests exist; each cell of the count table failing then passing | 6 of 6 | 11 GB | source, git link, `tmp/orders`, `.venv` |
| arb-h | NOT merged | Lint exemptions by exact list; lint configuration pinned; data-dependent landings listed | 6 of 8 | 17 GB | source, git link, `tmp/orders`, `tmp/scripts`, `tmp/verify` |
| arb-w | NOT merged | An inventory of 782 timed waits that regenerates byte for byte; one flaky scenario reproduced 3 of 3 | 4 of 6 | 3.4 GB | source, `tmp/orders`, `tmp/scripts` |

Totals: about 196 GB from the 18 finished folders, about 75 GB of compiled output and
finished scratch from the five unmerged ones, and a further 25 GB in order 11 if the
owner agrees: about 296 GB, of 290 GB measured for the whole of `/mnt/tmp/md-wo` (the
readers' figures are rounded per folder).

## Still not shown, across the folders

- Whether the scenario that failed arb-b's merge gate was already failing before arb-b:
  the check the ARB ruled was not written down.
- The cause of the launcher case K16-INT: 30 of 30 passed in reproduction.
- Where a failing state could not be reproduced, the tests and the fix were one commit
  (f20261205-1, -2, -4). Committing the failing test first would have kept it.
- The setup steps every recipe assumes (`scripts/test-setup.sh`, how Docker is reached)
  are in the takeover notes, not in any order's evidence.

## Left for the owner

- Files that may hold credentials or belong to demo customers, named in the table and
  in the notes of 02, 13, f20261205-2, arb-g and daily-run5. None was opened or copied.
- Small stray files the readers left in `/opt/git/minedefender-tier0/tmp/` (eight list
  files and `addkind.py`).
- The archives contain copies of the source tree where the evidence included a clone.
  They stay on this machine.

## Goal relationship

A fix is only worth its cost if it arrives once and stays. These notes keep what each
order showed, and how to show it again, after the folders that showed it are gone.
