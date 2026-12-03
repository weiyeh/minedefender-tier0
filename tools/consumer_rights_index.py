#!/usr/bin/env python3
"""Check and index kb/consumer_rights_law/.  Usage: python3 tools/consumer_rights_index.py [--check]

Checks every note (frontmatter, one H1, H2 sections, relative links, every law entry has a
pointer URL and status) and coverage against kb/privacy_law/, then writes README.md and
law-pointers.md (every law with its original-text URL). Exit 1 on any problem."""
import os, re, sys, collections
import yaml
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KB = os.path.join(ROOT, "kb", "consumer_rights_law"); PL = os.path.join(ROOT, "kb", "privacy_law")
GEN = {"README.md", "law-pointers.md"}
TOPICS = ["education-records", "unsolicited-communications", "copyright-online", "accessibility",
          "telecom-customer-privacy", "credit-reporting-data-brokers", "tracking-cookies",
          "health-biometric-financial", "children-online", "consumer-protection-ecommerce",
          "connected-device-security", "data-portability-access", "ai-automated-decisions"]
H2C = ["Summary table", "Education records", "Unsolicited communications", "Copyright online",
       "Accessibility", "Telecom customer privacy", "Credit reporting and data brokers",
       "Tracking and cookies", "Health, biometric and financial data", "Children online",
       "Consumer protection and e-commerce", "Connected device security",
       "Data portability and access", "AI and automated decisions",
       "Lesson ideas for the Tier 0 website", "Open points and uncertainty"]
H2T = ["What the law is", "Who it protects and who must comply", "What rights it gives a person",
       "How a person uses those rights", "Limits and common misunderstandings",
       "Enforcement and remedies", "Recent changes (2024 to 2026)", "State laws that go further",
       "What it means for MineDefender", "Lesson drafts for the Tier 0 website",
       "Open points and uncertainty"]
FOLDED = re.compile(r"^(us-[a-z]+|ca-[a-z]{2})_")

def main():
    check = "--check" in sys.argv
    probs, notes = [], []
    req = sorted(f for f in os.listdir(PL) if f.endswith(".md") and "_" in f and f != "README.md"
                 and not f.startswith(("findings", "requirements")) and not FOLDED.match(f))
    have = sorted(f for f in os.listdir(KB) if f.endswith(".md") and f not in GEN)
    probs += [f"MISSING note: {f}" for f in req if f not in have]
    for f in have:
        text = open(os.path.join(KB, f), encoding="utf-8").read()
        m = re.match(r"^---\n(.*?)\n---\n(.*)$", text, re.S)
        if not m: probs.append(f"{f}: no frontmatter"); continue
        try: fm = yaml.load(m.group(1), Loader=yaml.BaseLoader)
        except yaml.YAMLError as e: probs.append(f"{f}: frontmatter: {str(e)[:100]}"); continue
        body = re.sub(r"```.*?```", "", m.group(2), flags=re.S)
        topic = f.startswith("ustopic_")
        if not topic and f not in req: probs.append(f"UNEXPECTED note: {f}")
        for k in ["type", "title", "description", "jurisdiction", "code", "laws", "confidence", "tags"]:
            if k not in fm: probs.append(f"{f}: missing field {k}")
        if len(re.findall(r"^# .+$", body, re.M)) != 1: probs.append(f"{f}: H1 count")
        h2 = [h.strip() for h in re.findall(r"^## (.+)$", body, re.M)]
        want = H2T if topic else H2C
        if h2 != want: probs.append(f"{f}: H2 differ: missing {[h for h in want if h not in h2]} extra {[h for h in h2 if h not in want]}")
        for t in re.findall(r"\]\(([^)#\s]+)(?:#[^)]*)?\)", body):
            if not re.match(r"^[a-z]+:", t) and not os.path.exists(os.path.normpath(os.path.join(KB, t))):
                probs.append(f"{f}: broken link {t}")
        laws = fm.get("laws") or []
        if not isinstance(laws, list): probs.append(f"{f}: laws not a list"); laws = []
        for l in laws:
            if not isinstance(l, dict): probs.append(f"{f}: law entry not a mapping"); continue
            u = str(l.get("url", ""))
            if not (u.startswith("http") or u == "none found"): probs.append(f"{f}: law {str(l.get('name'))[:40]!r} has no pointer")
            if u.startswith("http") and l.get("url_status") not in ("opened", "blocked", "unverified"):
                probs.append(f"{f}: law {str(l.get('name'))[:40]!r} url_status {l.get('url_status')!r}")
            if not topic and l.get("topic") not in TOPICS: probs.append(f"{f}: law topic {l.get('topic')!r}")
        fm["__f"], fm["__topic"], fm["__laws"] = f, topic, [l for l in laws if isinstance(l, dict)]
        notes.append(fm)
    L = [l for n in notes for l in n["__laws"]]
    st = collections.Counter("none found" if l.get("url") == "none found" else str(l.get("url_status")) for l in L)
    conf = collections.Counter(n.get("confidence") for n in notes)
    print(f"notes: {len(notes)} required: {len(req)} missing: {sum(p.startswith('MISSING') for p in probs)} laws: {len(L)} pointers: {dict(st)} confidence: {dict(conf)}")
    for p in probs: print("PROBLEM", p)
    if check: return 1 if probs else 0
    c = lambda s, w=70: (lambda x: x if len(x) <= w else x[:w-1] + "…")(re.sub(r"\s+", " ", str(s)).replace("|", "/"))
    country = sorted((n for n in notes if not n["__topic"]), key=lambda n: (str(n.get("region")), str(n.get("jurisdiction"))))
    out = ["---", "type: Index", 'title: "Consumer-rights legislation by jurisdiction"',
           'description: "Index of consumer-rights law beyond data protection: 13 topics per jurisdiction, each law with a pointer to its original text, plus deeper United States topic notes with lesson drafts."',
           "tags: [consumer-rights, index]", "generated: { by: tools/consumer_rights_index.py }", "---", "",
           "# Consumer-rights legislation by jurisdiction", "",
           "Source material for the Tier 0 educational messages. One note per jurisdiction covers 13",
           "topics (the United States anchors are FERPA, TCPA, DMCA, ADA and nine more). Every law",
           "entry carries a pointer to the original text and whether it `opened`, was `blocked`",
           "(right address, site refuses scripts) or is `unverified`. All pointers in one place:",
           "[law pointers](law-pointers.md). Related sections: [privacy law](../privacy_law/README.md),",
           "[government access](../government_access/README.md).", "",
           "Research, not legal advice. Lesson drafts are unreviewed (counsel review pending).",
           "Generated by `tools/consumer_rights_index.py`; do not edit by hand.", "",
           "## Coverage", "",
           f"{len(notes)} notes, {len(L)} laws. Pointers: " + ", ".join(f"{k} {v}" for k, v in st.most_common()) + ". Confidence: " + ", ".join(f"{k} {v}" for k, v in conf.most_common()) + ".", "",
           "## United States topic notes", "", "| Topic | Note | Confidence |", "|---|---|---|"]
    for n in sorted((n for n in notes if n["__topic"]), key=lambda n: n["__f"]):
        out.append(f"| {n.get('topic')} | [{c(n.get('title'))}]({n['__f']}) | {n.get('confidence')} |")
    reg = None
    for n in country:
        if n.get("region") != reg:
            reg = n.get("region"); out += ["", f"## {reg}", "", "| Jurisdiction | Topics with a law | Laws | Confidence |", "|---|---|---|---|"]
        tw = n.get("topics_with_law") or []
        out.append(f"| [{n.get('jurisdiction')}]({n['__f']}) | {len(tw) if isinstance(tw, list) else '?'} of 13 | {len(n['__laws'])} | {n.get('confidence')} |")
    open(os.path.join(KB, "README.md"), "w", encoding="utf-8").write("\n".join(out) + "\n")
    p = ["---", "type: Matrix", 'title: "Consumer-rights law: pointers to the original texts"',
         'description: "Every law named in the consumer-rights section, by topic, with the URL of its original text and the result of requesting it."',
         "tags: [consumer-rights, pointers]", "generated: { by: tools/consumer_rights_index.py }", "---", "",
         "# Consumer-rights law: pointers to the original texts", "",
         "Back to the [consumer-rights law index](README.md). Generated; do not edit by hand."]
    for t in TOPICS + ["government-purchase-of-data"]:
        rows = [(n, l) for n in sorted(notes, key=lambda n: str(n.get("jurisdiction"))) for l in n["__laws"]
                if (l.get("topic") or n.get("topic")) == t]
        p += ["", f"## {t}", "", "| Jurisdiction | Law | In force | Original text | Status |", "|---|---|---|---|---|"]
        for n, l in rows:
            u = str(l.get("url")); link = f"<{u}>" if u.startswith("http") else u
            p.append(f"| [{n.get('jurisdiction')}]({n['__f']}) | {c(str(l.get('name')) + ', ' + str(l.get('citation', '')), 90)} | {c(l.get('in_force'), 12)} | {link} | {l.get('url_status', '')} |")
    open(os.path.join(KB, "law-pointers.md"), "w", encoding="utf-8").write("\n".join(p) + "\n")
    print("wrote README.md and law-pointers.md")
    return 1 if probs else 0
if __name__ == "__main__": sys.exit(main())
