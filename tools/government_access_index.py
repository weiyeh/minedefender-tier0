#!/usr/bin/env python3
"""Check and index kb/government_access/.

Usage: python3 tools/government_access_index.py [--check]

Checks every note (frontmatter fields, required H2 sections in order, one H1,
relative links resolve, saved_text files exist), checks coverage against the
jurisdictions in kb/privacy_law/, and (unless --check) writes
kb/government_access/README.md and kb/government_access/comparison-matrix.md.
Exit status 1 if any problem is found.
"""
import os
import re
import sys

import yaml

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KB = os.path.join(ROOT, "kb", "government_access")
PL = os.path.join(ROOT, "kb", "privacy_law")
GENERATED = {"README.md", "comparison-matrix.md"}
HAND = {"findings_cross-country.md"}
# Sub-national privacy-law notes that have no separate government-access note.
FOLDED = re.compile(r"^(us-(?!states)[a-z]{2}|ca-[a-z]{2})_")

FIELDS = [
    "type", "title", "description", "jurisdiction", "code", "region",
    "constitutional_home_protection", "constitutional_communications_secrecy",
    "home_search_authority", "home_search_warrantless_exceptions",
    "provider_content_authority", "provider_metadata_authority",
    "provider_subscriber_data_authority", "hosted_service_in_scope",
    "interception_authority", "interception_capability_duty",
    "data_retention_mandate", "intelligence_access_without_court", "gag_order",
    "notice_to_person", "compelled_decryption", "budapest_convention",
    "cloud_act_agreement", "practice_gap", "confidence", "read_depth",
    "sources", "saved_text", "tags", "generated", "verified_on",
]
H2 = [
    "Plain summary",
    "Constitutional protection of the home and of communications",
    "Search and seizure in the home",
    "Access to data held by a service provider",
    "Interception and real-time collection",
    "Data retention duties",
    "Intelligence and national security access",
    "Secrecy, notice and transparency",
    "Compelled decryption and assistance",
    "Cross-border requests",
    "What MineDefender must build",
    "Draft privacy-terms wording (not reviewed by counsel)",
    "Open points and uncertainty",
]
CONF = {"high", "medium", "low"}
DEPTH = {"primary", "mixed", "secondary-only"}


def load(path):
    text = open(path, encoding="utf-8").read()
    m = re.match(r"^---\n(.*?)\n---\n(.*)$", text, re.S)
    if not m:
        return None, text
    try:
        fm = yaml.load(m.group(1), Loader=yaml.BaseLoader)  # keeps 'no' a string
    except yaml.YAMLError as e:
        return {"__error__": str(e)}, m.group(2)
    return fm, m.group(2)


def lead(value):
    """First word of a 'yes: detail' style field."""
    s = str(value).strip().lower()
    return re.split(r"[\s:;(,]", s, 1)[0] if s else "unknown"


def cell(value, width=60):
    s = re.sub(r"\s+", " ", str(value)).replace("|", "/").strip()
    return s if len(s) <= width else s[: width - 1].rstrip() + "…"


def main():
    check_only = "--check" in sys.argv
    problems, notes = [], []
    required = sorted(
        f for f in os.listdir(PL)
        if f.endswith(".md") and "_" in f and not f.startswith(("findings", "requirements"))
        and f != "README.md" and not FOLDED.match(f)
    )
    present = sorted(
        f for f in os.listdir(KB) if f.endswith(".md") and f not in GENERATED | HAND
    ) if os.path.isdir(KB) else []
    for f in required:
        if f not in present:
            problems.append(f"MISSING note: {f}")
    for f in present:
        if f not in required:
            problems.append(f"UNEXPECTED note (no privacy_law twin): {f}")
        path = os.path.join(KB, f)
        fm, body = load(path)
        if fm is None:
            problems.append(f"{f}: no frontmatter")
            continue
        if "__error__" in fm:
            problems.append(f"{f}: frontmatter does not parse: {fm['__error__'][:120]}")
            continue
        for k in FIELDS:
            if k not in fm or fm[k] in ("", None):
                problems.append(f"{f}: missing field {k}")
        if fm.get("code") != f.split("_")[0]:
            problems.append(f"{f}: code {fm.get('code')!r} does not match file name")
        if fm.get("confidence") not in CONF:
            problems.append(f"{f}: confidence {fm.get('confidence')!r}")
        if fm.get("read_depth") not in DEPTH:
            problems.append(f"{f}: read_depth {fm.get('read_depth')!r}")
        nofence = re.sub(r"```.*?```", "", body, flags=re.S)
        h1 = re.findall(r"^# .+$", nofence, re.M)
        if len(h1) != 1:
            problems.append(f"{f}: {len(h1)} H1 headings")
        h2 = [h.strip() for h in re.findall(r"^## (.+)$", nofence, re.M)]
        if h2 != H2:
            miss = [h for h in H2 if h not in h2]
            extra = [h for h in h2 if h not in H2]
            problems.append(f"{f}: H2 sections differ (missing {miss}, extra {extra}"
                            f"{'' if miss or extra else ', order'})")
        for target in re.findall(r"\]\(([^)#\s]+)(?:#[^)]*)?\)", nofence):
            if re.match(r"^[a-z]+:", target):
                continue
            if not os.path.exists(os.path.normpath(os.path.join(KB, target))):
                problems.append(f"{f}: broken link {target}")
        saved = fm.get("saved_text") or []
        if isinstance(saved, str):
            saved = [saved]
        for s in saved:
            if s and not os.path.exists(os.path.join(ROOT, s)):
                problems.append(f"{f}: saved_text missing on disk: {s}")
        if not fm.get("sources"):
            problems.append(f"{f}: no sources listed")
        fm["__file__"] = f
        fm["__words__"] = len(body.split())
        notes.append(fm)

    by_conf = {}
    for n in notes:
        by_conf[n.get("confidence")] = by_conf.get(n.get("confidence"), 0) + 1
    print(f"notes: {len(notes)} required: {len(required)} "
          f"missing: {sum(p.startswith('MISSING') for p in problems)} confidence: {by_conf}")
    for p in problems:
        print("PROBLEM", p)

    if not check_only:
        notes.sort(key=lambda n: (str(n.get("region")), str(n.get("jurisdiction"))))
        out = [
            "---", "type: Index", 'title: "Government access law by jurisdiction"',
            'description: "Index of one note per jurisdiction on what the government may search, '
            'seize or compel: the hosted copy (Tier 0) versus data in the home (LocalDefender)."',
            "tags: [government-access, index]",
            "generated: { by: tools/government_access_index.py }", "---", "",
            "# Government access law by jurisdiction", "",
            "One note per jurisdiction on what the state may do to obtain data held by a hosting",
            "provider (the Tier 0 hosted copy) and data kept in a person's home (LocalDefender).",
            "It is the research basis for the per-jurisdiction privacy terms; see the",
            "[principle](../2026-11-19_042221_tier0-privacy-terms-ownership-and-law-of-the-land.md).",
            "Data protection law is a separate section: [privacy law](../privacy_law/README.md).",
            "", "This is research, not legal advice. Every draft wording in these notes is unreviewed.",
            "This file is generated by `tools/government_access_index.py`; do not edit it by hand.",
            "", "## How to read a note", "",
            "- `confidence`: high = key provisions read in primary text; medium = part primary, "
            "part named secondary; low = mostly secondary or currency not confirmed.",
            "- `read_depth`: primary, mixed or secondary-only.",
            "- Each note ends with requirements for an instance deployed there, a draft wording "
            "and the open points.", "",
            "## Cross-country views", "",
            "- [Comparison matrix](comparison-matrix.md)",
        ]
        if os.path.exists(os.path.join(KB, "findings_cross-country.md")):
            out.append("- [Cross-country findings](findings_cross-country.md)")
        out += ["", f"## Coverage", "",
                f"{len(notes)} notes. Confidence: " +
                ", ".join(f"{k} {v}" for k, v in sorted(by_conf.items(), key=lambda x: str(x[0]))) + ".", ""]
        region = None
        for n in notes:
            if n.get("region") != region:
                region = n.get("region")
                out += ["", f"## {region}", "",
                        "| Jurisdiction | Home search authorised by | Hosted metadata obtained by | "
                        "Retention mandate | Confidence |", "|---|---|---|---|---|"]
            out.append(f"| [{n.get('jurisdiction')}]({n['__file__']}) | "
                       f"{cell(n.get('home_search_authority'), 40)} | "
                       f"{cell(n.get('provider_metadata_authority'), 40)} | "
                       f"{cell(n.get('data_retention_mandate'), 40)} | {n.get('confidence')} |")
        open(os.path.join(KB, "README.md"), "w", encoding="utf-8").write("\n".join(out) + "\n")

        m = [
            "---", "type: Matrix", 'title: "Government access: comparison matrix"',
            'description: "One row per jurisdiction: constitutional protection, who authorises '
            'access to the home and to hosted data, retention, secrecy, decryption, treaties."',
            "tags: [government-access, matrix]",
            "generated: { by: tools/government_access_index.py }", "---", "",
            "# Government access: comparison matrix", "",
            "Back to the [government access index](README.md). Generated; do not edit by hand.",
            "Cells are shortened from each note's frontmatter; open the note for citations.", "",
            "## Home and constitution", "",
            "| Jurisdiction | Home protected | Communications secret | Home search by | "
            "Warrantless exceptions |", "|---|---|---|---|---|",
        ]
        for n in notes:
            m.append(f"| [{n.get('jurisdiction')}]({n['__file__']}) | "
                     f"{cell(n.get('constitutional_home_protection'), 30)} | "
                     f"{cell(n.get('constitutional_communications_secrecy'), 30)} | "
                     f"{cell(n.get('home_search_authority'), 45)} | "
                     f"{cell(n.get('home_search_warrantless_exceptions'), 60)} |")
        m += ["", "## Hosted copy", "",
              "| Jurisdiction | Content by | Metadata by | Subscriber data by | Hosting in scope | "
              "Retention mandate |", "|---|---|---|---|---|---|"]
        for n in notes:
            m.append(f"| [{n.get('jurisdiction')}]({n['__file__']}) | "
                     f"{cell(n.get('provider_content_authority'), 35)} | "
                     f"{cell(n.get('provider_metadata_authority'), 35)} | "
                     f"{cell(n.get('provider_subscriber_data_authority'), 35)} | "
                     f"{cell(n.get('hosted_service_in_scope'), 40)} | "
                     f"{cell(n.get('data_retention_mandate'), 45)} |")
        m += ["", "## Secrecy, intelligence, decryption and treaties", "",
              "| Jurisdiction | Access without court | Gag order | Notice to person | "
              "Compelled decryption | Capability duty | Budapest | CLOUD Act | Practice gap |",
              "|---|---|---|---|---|---|---|---|---|"]
        for n in notes:
            m.append(f"| [{n.get('jurisdiction')}]({n['__file__']}) | "
                     f"{cell(n.get('intelligence_access_without_court'), 35)} | "
                     f"{cell(n.get('gag_order'), 30)} | {cell(n.get('notice_to_person'), 25)} | "
                     f"{cell(n.get('compelled_decryption'), 30)} | "
                     f"{cell(n.get('interception_capability_duty'), 30)} | "
                     f"{n.get('budapest_convention')} | {n.get('cloud_act_agreement')} | "
                     f"{cell(n.get('practice_gap'), 45)} |")
        open(os.path.join(KB, "comparison-matrix.md"), "w", encoding="utf-8").write("\n".join(m) + "\n")
        print("wrote README.md and comparison-matrix.md")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
