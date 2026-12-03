# Rubric: what a working Tier 0 virtuous loop means

Status: proposed by Claude on 2026-12-02 at the owner's request. Used to score
`tier0-feedback-loop-design.md` and the work orders derived from it. Criterion C13 was added
on 2026-12-02 at the owner's instruction and is scored from round 7 on.

## 1. What is being scored

The **design and its work orders**, before building. A pass here means: an independent
reviewer, reading the design against the repository and this host, finds nothing that would
stop the loop from working and nothing left for a builder to decide. It does not mean the
loop works; that is scored again, with the same criteria, from evidence after the rehearsal
(design section 11, step 6) and after the first real release.

## 2. How a score is produced

- Scored by a reviewer that did not write the design, with evidence for every deduction
  (a file and line, a command output, or a quoted passage of the design).
- Each criterion starts at 10. Deductions:

| Finding | Meaning | Deduction |
|---|---|---|
| Blocker | The loop cannot work, or a rule is broken, as designed | 3.0 |
| Major | A real case is unhandled, a claim is contradicted by the code or host, or a builder would have to make a design decision | 1.0 |
| Minor | Unclear wording, a missing detail a builder could settle safely without asking | 0.2 |

- Pass mark: **9.8 on every criterion**, which means no blocker, no major, and at most one
  minor per criterion.
- An open decision that only the owner can make is not a deduction if the design names it,
  says what depends on it, and gives a recommendation. A decision hidden inside the design
  is a major.
- Scores are never averaged. The loop is as good as its weakest criterion.

## 3. Criteria

| # | Criterion | A 10 means |
|---|---|---|
| C1 | **Capture** | From any page, a logged-in user can send feedback in under 30 seconds without JavaScript. The form states exactly what is sent. The user gets an immediate acknowledgement. Limits and error cases are specified. |
| C2 | **Delivery** | Every item, change and deletion reaches the development machine exactly once in effect, within a stated time, across outages of either side. The paging and cursor logic is proven correct for rows that change during a pull. |
| C3 | **Understanding** | Every item gets a class, a paraphrase and an area by a defined procedure with a fixed output format that is checked by a program. Anything uncertain goes to a person. Several items about one problem are grouped. |
| C4 | **Owner control** | Nothing is built without a recorded batch approval and nothing goes live without a recorded release approval. Both are enforced by scripts, not by instructions to an AI. What the owner sees at each approval is specified. Every approval is recorded with what was approved. |
| C5 | **Change quality** | Each change is bounded, begins with an acceptance scenario, passes the gate, and is reviewed by a reviewer that did not write it. Tests are never weakened. A failed build has a defined end. Conflicts between changes are handled. |
| C6 | **Release** | One command produces a candidate, proves it on staging, and after approval puts it live; one command goes back. No customer data can be lost. A fix reaches every user it is meant for, including customers who already have a container. Database changes cannot strand a rollback. |
| C7 | **Closing the loop** | The user sees the status of each item, a reply, and the release that answered it. "What's new" is truthful and written from what was actually released. Nothing tells a user something was fixed before it is live. |
| C8 | **Security** | Feedback text can never cause an action. Every token, key and session has the least power that works, and those limits are enforceable with real mechanisms on this host. No inbound connection to the development machine. Secrets never reach a workflow file, a log or a commit. Every privileged call is audited. |
| C9 | **Privacy and the nine rules** | Feedback is first-party, minimal, in the customer's export, and deletable; a deletion reaches every copy. Nothing in the loop conflicts with the nine rules of the upgrade plan, `CLAUDE.md`, or a contract in `contracts/`. Where a ruling is needed it is named. |
| C10 | **Resilience and operation** | Every step is safe to repeat. Every failure listed has a defined outcome and every realistic failure is listed. One command shows the state of every open item. The loop runs unattended within stated time and cost limits and stops cleanly when a limit is hit. |
| C11 | **Measurement and learning** | The loop measures its own speed and quality from data it already records. The weekly review has a fixed format and can change the loop itself. Each measure has a source. |
| C12 | **Executability** | The work orders can be handed to builders as they are: files, facts checked against the repository, specification, commands, pass conditions, defaults, when to stop and ask. Dependencies and order are explicit. No builder needs to make a design decision or weaken a rule to finish. |
| C13 | **Customer ease of use** | The owner's standard, in the owner's words (2026-12-02): "the system should be easy enough that my mom could use it without asking me questions." A 10 means all of the following are designed, checked by a program or a person named in the design, and measured: |
| | a. One standard, written down | The reference user is defined (not technical, first visit, on a phone, nobody to ask) and every customer-facing part of the loop is held to it. |
| | b. Giving feedback | A first-time user finds the way to give feedback without being told, finishes in under 30 seconds, never has to choose between options they do not understand, and can do it on a phone with one hand. |
| | c. Hearing back | The user learns that they were answered without having to go and look, in words they understand, and can tell at a glance what will happen and when nothing more will happen. |
| | d. Plain words | Every word the loop shows a customer (form, statuses, replies, "What's new", errors) is free of internal terms, short, and at a reading level a program checks. No message blames the user; every error says what to do next. |
| | e. Changes keep the product easy | Every change the loop builds says which customer task it affects and whether it adds a step, a choice or a new word; a change that makes a first-time task longer or harder cannot be built without the owner deciding so explicitly; the review checks the customer-facing text against the same plain-words rules. |
| | f. Checked with real people | Before the audience is widened, and for any change to sign-up, sign-in or device setup, a person like the reference user does the task alone while someone watches without helping; the result is recorded and the owner sees it at release approval. |
| | g. Measured | The loop reports, from its own records, how many people finish setup without help, how long it takes them, and how often something is reported as confusing; a worsening trend is flagged at the weekly review. |
| | h. Accessible | Text size, contrast, touch targets and keyboard use meet stated minimums, and nothing customer-facing needs JavaScript. |

## 4. Record of scoring rounds

| Round | Date | Design revision | Lowest criterion | Result |
|---|---|---|---|---|
| 0 | 2026-12-02 | Design 1 (review, not scored) | | 2 blockers, 13 majors, 8 minors |
| 1 | 2026-12-02 | Design 2, work orders 1 | C8 3.4 | Fail. C1 8.4, C2 5.8, C3 7.0, C4 9.4, C5 5.6, C6 5.6, C7 5.8, C8 3.4, C9 6.8, C10 6.6, C11 7.8, C12 5.2 |
| 2 | 2026-12-02 | Design 3, work orders 2 | C6 2.6 | Fail. C1 9.2, C2 7.6, C3 9.8, C4 8.8, C5 7.4, C6 2.6, C7 6.6, C8 5.8, C9 7.8, C10 7.6, C11 9.8, C12 6.2. No blockers; 26 majors. |
| 3 | 2026-12-02 | Design 4, work orders 3 | C8 6.2, C12 6.2 | Fail. C1 9.6, C2 8.6, C3 9.8, C4 9.8, C5 7.6, C6 7.6, C7 6.4, C8 6.2, C9 9.6, C10 7.6, C11 9.8, C12 6.2. No blockers; 16 majors. |
| 4 | 2026-12-02 | Design 5, work orders 4 | C12 7.2 | Fail. C1 9.8, C2 9.8, C3 9.6, C4 9.8, C5 7.8, C6 8.6, C7 7.6, C8 7.8, C9 9.8, C10 8.4, C11 9.8, C12 7.2. No blockers; 10 majors. |
| 5 | 2026-12-02 | Design 6, work orders 5 | C12 7.2 | Fail. C1 10.0, C2 10.0, C3 10.0, C4 9.8, C5 8.6, C6 7.8, C7 7.8, C8 9.4, C9 9.6, C10 8.4, C11 9.8, C12 7.2. No blockers; 8 majors. |
| 6 | 2026-12-02 | Design 7, work orders 6 | C7 7.8 | Fail. Average 9.42. C1 10, C2 10, C3 10, C4 10, C5 8.6, C6 9.0, C7 7.8, C8 9.8, C9 9.8, C10 8.4, C11 10, C12 9.6. No blockers; 5 majors. |
| 7 | 2026-12-02 | Design 8, work orders 7 | C13 4.0 | Fail. Average 9.07 over 12 scored. C1 9.6, C2 10, C3 10, C4 10, C5 9.6, C6 8.6, C7 9.4, C8 10, C9 9.8, C10 8.4, C11 not scored, C12 9.4, C13 4.0 (first scoring). No blockers; 7 majors. |
| 8 | 2026-12-02 | Design 9, work orders 8 | C12 8.4, C13 8.4 | Fail. Average 9.51. C1 10, C2 10, C3 10, C4 10, C5 9.8, C6 8.8, C7 9.8, C8 10, C9 9.8, C10 8.8, C11 9.8, C12 8.4, C13 8.4. No blockers; 4 majors. |
| 9 | 2026-12-02 | Design 10, work orders 9 | C6 8.6 | Fail. Average 9.72. C1 10, C2 10, C3 10, C4 10, C5 10, C6 8.6, C7 10, C8 10, C9 10, C10 9.8, C11 10, C12 9.2, C13 8.8. No blockers; 2 majors. |
| 10 | 2026-12-02 | Design 11, work orders 10 | C13 9.0 | Fail. Average 9.86. C1 to C5 10, C6 9.6, C7 10, C8 10, C9 10, C10 9.8, C11 10, C12 9.8, C13 9.0. No blockers; 1 major. |
| 11 | 2026-12-02 | Design 12, work orders 11 | C13 8.6 | Fail. Average 9.83. C1 to C4 10, C5 9.8, C6 9.8, C7 10, C8 10, C9 10, C10 9.8, C11 10, C12 9.8, C13 8.6. No blockers; 1 major. |
| 12 | 2026-12-02 | Design 13, work orders 12 | C5 7.6 | Fail. Average 9.46. C1 to C4 10, C5 7.6, C6 9.8, C7 to C11 10, C12 7.8, C13 7.8. No blockers; 6 majors (a regression from revision 13's map check). |
| 13 | 2026-12-02 | Design 14, work orders 13 | C13 8.8 | Fail. Average 9.78. C1 to C4 10, C5 9.0, C6 9.8, C7 to C9 10, C10 9.8, C11 10, C12 9.8, C13 8.8. No blockers; 2 majors. |
| 14 | 2026-12-02 | Design 15, work orders 14 | C5 8.6 | Fail. Average 9.78. C1 to C4 10, C5 8.6, C6 to C11 10, C12 9.8, C13 8.8. No blockers; 2 majors. |
| 15 | 2026-12-02 | Design 16, work orders 15 | C13 8.0 | Fail. Average 9.71. C1 to C4 10, C5 8.8, C6 10, C7 9.8, C8 10, C9 10, C10 9.8, C11 10, C12 9.8, C13 8.0. No blockers; 3 majors. |
| 16 | 2026-12-02 | Design 17, work orders 16 | C5 8.8 | Fail. Average 9.85. C1 to C4 10, C5 8.8, C6 10, C7 9.8, C8 to C12 10, C13 9.4. No blockers; 1 major. |
| 17 | 2026-12-02 | Design 18, work orders 17 | C5 9.0, C6 9.0 | Fail. Average 9.77. C1 to C4 10, C5 9.0, C6 9.0, C7 9.8, C8 10, C9 10, C10 9.8, C11 10, C12 9.8, C13 9.6. No blockers; 2 majors with one cause. |
| 18 | 2026-12-02 | Design 19, work orders 18 | C6 8.8 | Fail. Average 9.69. C1 to C4 10, C5 9.8, C6 8.8, C7 9.0, C8 10, C9 10, C10 9.8, C11 10, C12 9.0, C13 9.6. No blockers; 3 majors. |
| 19 | 2026-12-02 | Design 20, work orders 19 | C6 8.6 | Fail. Average 9.86. Eleven criteria at 10.0; C6 8.6 (one major), C12 9.6 (two minors). |
| 20 | 2026-12-02 | Design 21, work orders 20 | C6 8.6 | Fail. Average 9.86. Twelve criteria at or above 9.8 (ten at 10.0; C10 9.8, C12 9.8); C6 8.6 (one major). |
| 21 | 2026-12-02 | Design 22, work orders 21 | C6 7.8 | Fail. Average 9.80. Twelve criteria at or above 9.8 (ten at 10.0); C6 7.8 (two majors on rollback). |
| 22 | 2026-12-02 | Design 23, work orders 22 | C6 8.8 | Fail. Average 9.88. Twelve criteria at or above 9.8 (ten at 10.0); C6 8.8 (one major: the way forward after a rollback that left a migration). |
| 23 | 2026-12-02 | Design 24, work orders 23 | C6 9.6, C12 9.6 | Fail. Average 9.91. No blocker, no major; six minors. Eleven criteria at or above 9.8; C6 and C12 at 9.6 (two minors each). |
| 24 | 2026-12-02 | Design 25, work orders 24 | C6 8.8 | Fail. Average 9.86. Eleven criteria at or above 9.8 (ten at 10.0); C6 8.8 (one new major: a release that breaks the portal), C12 9.6. |
| 25 | 2026-12-02 | Design 26, work orders 25 | C6 9.8, C12 9.8 | **Pass.** Average 9.97. Eleven criteria at 10.0; C6 and C12 at 9.8 with one minor each. No blocker, no major. |
| 26 | 2026-12-02 | Design 27, work orders 26 (contracts first) | C12 8.4 | Fail. Average 9.78. Twelve criteria at or above 9.8; C12 8.4 (session stand-ins built by no order). |
| 27 | 2026-12-02 | Design 28, work orders 27 | C12 9.4 | Fail. Average 9.89. No blocker, no major. Twelve criteria at or above 9.8; C12 9.4 (three minors). |
| 28 | 2026-12-02 | Design 29, work orders 28 | C8 9.0 | Fail. Average 9.86. Twelve criteria at or above 9.8; C8 9.0 (the candidate's regression run could execute a loop-built set's code on the host). |
| 29 | 2026-12-02 | Design 30, work orders 29 | C5, C6, C10, C12 at 9.8 | **Pass.** Average 9.94. Nine criteria at 10.0; four at 9.8 with one minor each. No blocker, no major. The contracts-first plan (37 orders) replaces the plan passed in round 25. |
