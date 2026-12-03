# prompts

Prompts handed to reviewers outside this project's own agents.

| File | Purpose |
|---|---|
| `2026-12-03_external-plan-review.md` | Independent review and scoring of the feedback-loop plan (`plan/2026-12-02_tier0-feedback-loop-design.md` and `plan/2026-12-02_tier0-loop-work-orders.md`) by a model from a different vendor. The file is the prompt and nothing else, so it can be passed whole. |

## Running the external plan review

Use OpenAI's Codex CLI (npm package `@openai/codex`). The `codex` currently on
this machine's PATH is a different program, a comic archive web server from
pip; do not run it. The flags below were not checked against a real install:
confirm them with `codex exec --help`.

```
mkdir -p /opt/git/minedefender-tier0/tmp/external-review
codex exec --sandbox read-only \
  -C /opt/git/minedefender-tier0 \
  -o /opt/git/minedefender-tier0/tmp/external-review/codex-review-1.md \
  "$(cat /opt/git/minedefender-tier0/prompts/2026-12-03_external-plan-review.md)"
```

- The read-only sandbox, not the prompt, is what keeps files in place: the
  reviewer cannot write or reach the network, and the CLI saves its final
  message as the report.
- Whatever the reviewer reads is sent to the vendor as model context. Redact
  anything that must not leave the machine before running.
- Run it twice, to separate report files, and give more weight to findings
  that appear in both.
- If the plan files change, update the line counts in the prompt (2101 and
  482 on 2026-12-03).
