#!/usr/bin/env python3
"""Validate the OKF v0.2 knowledge base for completeness and graphify-friendliness.

Checks every note under kb/ (except index.md and log.md):
  frontmatter has type, title, description, status, generated, sources (with id, resource, title, author);
  at least one H2; no H1 other than the first line after frontmatter; every markdown link to a .md
  file resolves relative to the note; every note is linked from index.md; a note over the word
  budget is reported; an entry marked 'pending review' is counted (not an error) so the ARB can find it.
Exit 0 clean, 1 findings, 2 malformed tree. Prints the population beside every count.
"""
import re, sys
from pathlib import Path

REQUIRED = ["type", "title", "description", "status", "generated", "sources"]
WORD_BUDGET = 500
BUDGET_EXEMPT_PREFIX = "source-"   # summaries of the 150k-token source documents are allowed to be longer

def frontmatter(text):
    if not text.startswith("---\n"):
        return None, text
    end = text.find("\n---\n", 4)
    if end < 0:
        return None, text
    return text[4:end], text[end + 5:]

def main(argv=None):
    root = Path(argv[0]) if argv else Path(__file__).resolve().parent.parent / "kb"
    if not (root / "index.md").is_file():
        print(f"MALFORMED — no index.md under {root} (rc=2)"); return 2
    notes = sorted(p for p in root.glob("*.md") if p.name not in ("index.md", "log.md"))
    index = (root / "index.md").read_text(encoding="utf-8")
    findings, pending = [], []
    for p in notes:
        text = p.read_text(encoding="utf-8")
        fm, body = frontmatter(text)
        if fm is None:
            findings.append(f"{p.name}: no frontmatter"); continue
        for k in REQUIRED:
            if not re.search(rf"^{k}:", fm, re.M):
                findings.append(f"{p.name}: frontmatter lacks `{k}`")
        if "sources:" in fm:
            for k in ("id:", "resource:", "title:", "author:"):
                if k not in fm:
                    findings.append(f"{p.name}: sources entry lacks `{k.rstrip(':')}`")
        lines = body.strip("\n").splitlines()
        if not lines or not lines[0].startswith("# "):
            findings.append(f"{p.name}: body must start with one H1 title")
        if sum(1 for l in lines if l.startswith("# ")) > 1:
            findings.append(f"{p.name}: more than one H1")
        if not any(l.startswith("## ") for l in lines):
            findings.append(f"{p.name}: no H2 (one idea per H2 is what graphify indexes)")
        for m in re.finditer(r"\]\(([^)#]+\.md)(#[^)]*)?\)", body):
            target = (p.parent / m.group(1)).resolve()
            if not target.is_file():
                findings.append(f"{p.name}: dangling link {m.group(1)}")
        if re.search(r"\[\[[^\]]+\]\]", body):
            findings.append(f"{p.name}: wikilink found; use relative markdown links so graphify builds edges")
        if f"({p.name})" not in index:
            findings.append(f"{p.name}: not linked from index.md")
        words = len(re.findall(r"\w+", body))
        if words > WORD_BUDGET and not p.name.startswith(BUDGET_EXEMPT_PREFIX):
            findings.append(f"{p.name}: {words} words > budget {WORD_BUDGET}; split into two notes")
        #: "pending ARB review" and "pending review" both count; the first version matched only the
        #: second and reported 0 of 6 marked notes (ARB, 2026-11-02).
        if re.search(r"pending (arb )?review", text, re.I):
            pending.append(p.name)
    links = re.findall(r"\]\(([a-z0-9\-]+\.md)\)", index)
    for name in sorted({l for l in links if links.count(l) > 1}):
        findings.append(f"index.md: {name} listed {links.count(name)} times; one entry per note")
    print(f"population: {len(notes)} notes + index.md + log.md under {root}")
    print(f"pending ARB review: {len(pending)} of {len(notes)}" + (f" — {', '.join(pending)}" if pending else ""))
    if findings:
        print(f"FINDINGS {len(findings)}:"); [print("  - " + f) for f in findings]; return 1
    print(f"CLEAN — 0 findings across {len(notes)} notes (rc=0)"); return 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
