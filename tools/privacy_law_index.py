#!/usr/bin/env python3
"""Check the privacy-law knowledge base and rebuild its indexes.

Reads   kb/privacy_law/<code>_<slug>.md   (one note per jurisdiction, YAML frontmatter)
        docs/privacy_law/manifest/*.json  (one entry per saved law file)
Writes  kb/privacy_law/README.md                    index of every note, by region
        kb/privacy_law/requirements-matrix.md       the build-relevant fields side by side
        docs/privacy_law/SOURCES.csv                jurisdiction, status, law, official URL, file
        docs/privacy_law/README.md                  what the directory holds
        docs/privacy_law/privacy_data.py            the requester's table, corrected and complete

Run:  python3 tools/privacy_law_index.py [--check]
With --check nothing is written; the exit code is 1 if a problem is found.
"""
import csv
import glob
import hashlib
import json
import os
import re
import sys

import yaml

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KB = os.path.join(ROOT, "kb", "privacy_law")
DOCS = os.path.join(ROOT, "docs", "privacy_law")
GENERATED = {"README.md", "requirements-matrix.md"}

# Every jurisdiction the section must cover: the 193 UN member states, the two UN observer
# states, and Taiwan, Kosovo, Hong Kong and Macau, which have their own privacy regimes.
# "eu" is the GDPR itself. Region names follow the requester's table.
J = """
Europe|eu:European Union|at:Austria|be:Belgium|bg:Bulgaria|hr:Croatia|cy:Cyprus|cz:Czechia|dk:Denmark|ee:Estonia|fi:Finland|fr:France|de:Germany|gr:Greece|hu:Hungary|ie:Ireland|it:Italy|lv:Latvia|lt:Lithuania|lu:Luxembourg|mt:Malta|nl:Netherlands|pl:Poland|pt:Portugal|ro:Romania|sk:Slovakia|si:Slovenia|es:Spain|se:Sweden|is:Iceland|no:Norway|li:Liechtenstein|ch:Switzerland|gb:United Kingdom|ad:Andorra|mc:Monaco|sm:San Marino|va:Holy See|al:Albania|ba:Bosnia and Herzegovina|xk:Kosovo|me:Montenegro|mk:North Macedonia|rs:Serbia|md:Moldova|ua:Ukraine|by:Belarus|ru:Russia|ge:Georgia|am:Armenia|az:Azerbaijan|tr:Turkey
MENA|sa:Saudi Arabia|ae:United Arab Emirates|qa:Qatar|om:Oman|bh:Bahrain|kw:Kuwait|eg:Egypt|il:Israel|jo:Jordan|lb:Lebanon|iq:Iraq|ir:Iran|sy:Syria|ye:Yemen|ps:Palestine
Asia-Pacific|cn:China|hk:Hong Kong|mo:Macau|tw:Taiwan|jp:Japan|kr:South Korea|kp:North Korea|mn:Mongolia|sg:Singapore|my:Malaysia|id:Indonesia|ph:Philippines|th:Thailand|vn:Vietnam|kh:Cambodia|la:Laos|mm:Myanmar|bn:Brunei|tl:Timor-Leste|kz:Kazakhstan|kg:Kyrgyzstan|tj:Tajikistan|tm:Turkmenistan|uz:Uzbekistan|af:Afghanistan|bd:Bangladesh|bt:Bhutan|in:India|mv:Maldives|np:Nepal|pk:Pakistan|lk:Sri Lanka|au:Australia|nz:New Zealand|fj:Fiji|pg:Papua New Guinea|sb:Solomon Islands|vu:Vanuatu|ws:Samoa|to:Tonga|ki:Kiribati|tv:Tuvalu|nr:Nauru|pw:Palau|fm:Micronesia|mh:Marshall Islands
Americas|us:United States|ca:Canada|mx:Mexico|gt:Guatemala|bz:Belize|sv:El Salvador|hn:Honduras|ni:Nicaragua|cr:Costa Rica|pa:Panama|cu:Cuba|do:Dominican Republic|ht:Haiti|ag:Antigua and Barbuda|bs:Bahamas|bb:Barbados|dm:Dominica|gd:Grenada|jm:Jamaica|kn:Saint Kitts and Nevis|lc:Saint Lucia|vc:Saint Vincent and the Grenadines|tt:Trinidad and Tobago|ar:Argentina|bo:Bolivia|br:Brazil|cl:Chile|co:Colombia|ec:Ecuador|gy:Guyana|py:Paraguay|pe:Peru|sr:Suriname|uy:Uruguay|ve:Venezuela
Africa|za:South Africa|ao:Angola|bw:Botswana|sz:Eswatini|ls:Lesotho|mw:Malawi|mz:Mozambique|na:Namibia|zm:Zambia|zw:Zimbabwe|ma:Morocco|dz:Algeria|tn:Tunisia|ly:Libya|mr:Mauritania|sn:Senegal|ml:Mali|bf:Burkina Faso|ne:Niger|td:Chad|gm:Gambia|gn:Guinea|gw:Guinea-Bissau|cv:Cabo Verde|ng:Nigeria|gh:Ghana|ci:Cote d'Ivoire|bj:Benin|tg:Togo|sl:Sierra Leone|lr:Liberia|cm:Cameroon|cf:Central African Republic|cg:Congo (Republic)|cd:Congo (Democratic Republic)|ga:Gabon|gq:Equatorial Guinea|st:Sao Tome and Principe|ke:Kenya|et:Ethiopia|ug:Uganda|tz:Tanzania|rw:Rwanda|bi:Burundi|so:Somalia|dj:Djibouti|er:Eritrea|sd:Sudan|ss:South Sudan|sc:Seychelles|mu:Mauritius|km:Comoros|mg:Madagascar
"""
REQUIRED = {}
for line in J.strip().splitlines():
    region, *items = line.split("|")
    for it in items:
        code, name = it.split(":", 1)
        REQUIRED[code] = (name, region)

# The requester's original table: country -> (status, law, url), kept to show what changed.
ORIGINAL_URLS = {"dlapiperdataprotection.com", "vaultjs.com", "unctad.org"}

FIELDS = ["type", "title", "description", "jurisdiction", "code", "region", "status",
          "law_name", "in_force", "regulator", "official_source", "saved_text", "read_depth",
          "verified_on"]
H2 = ["Status and authoritative source", "Who and what the law covers",
      "Lawful bases and consent", "Rights of the individual",
      "Security and breach notification", "Cross-border transfers and data localization",
      "Retention and deletion",
      "Governance duties (officer, registration, records, impact assessments)",
      "Children and sensitive data", "Penalties and enforcement",
      "What MineDefender must build", "Open points and uncertainty"]
STATUSES = {"comprehensive", "sectoral", "pending", "nonexistent"}


def load_notes():
    notes, problems = {}, []
    for path in sorted(glob.glob(os.path.join(KB, "*.md"))):
        name = os.path.basename(path)
        if name in GENERATED:
            continue
        text = open(path, encoding="utf-8").read()
        m = re.match(r"^---\n(.*?)\n---\n(.*)$", text, re.S)
        if not m:
            problems.append(f"{name}: no frontmatter")
            continue
        try:
            fm = yaml.load(m.group(1), Loader=yaml.BaseLoader) or {}  # BaseLoader: "no" stays a string
        except yaml.YAMLError as e:
            problems.append(f"{name}: frontmatter does not parse: {str(e).splitlines()[0]}")
            continue
        body = m.group(2)
        fm["_file"], fm["_body"] = name, body
        code = str(fm.get("code", ""))
        if not name.startswith(code + "_"):
            problems.append(f"{name}: file name does not start with its code '{code}'")
        if fm.get("type") == "PrivacyLaw":
            for f in FIELDS:
                if fm.get(f) in (None, ""):
                    problems.append(f"{name}: frontmatter field '{f}' missing")
            if fm.get("status") not in STATUSES:
                problems.append(f"{name}: status '{fm.get('status')}' not one of {sorted(STATUSES)}")
            heads = re.findall(r"^## (.+)$", body, re.M)
            for h in H2:
                if h not in heads:
                    problems.append(f"{name}: section '{h}' missing")
            if fm.get("status") == "nonexistent" and str(fm.get("law_name")) != "Nonexistent":
                problems.append(f"{name}: nonexistent but law_name is not 'Nonexistent'")
        if len(re.findall(r"^# ", body, re.M)) != 1:
            problems.append(f"{name}: needs exactly one H1")
        for link in re.findall(r"\]\(([^)#\s]+)(?:#[^)]*)?\)", body):
            if re.match(r"^[a-z]+:", link):
                continue
            target = os.path.normpath(os.path.join(KB, link))
            if not os.path.exists(target) and os.path.basename(link) not in GENERATED:
                problems.append(f"{name}: link to missing file {link}")
        for f in fm.get("saved_text") or []:
            if not os.path.exists(os.path.join(ROOT, str(f))):
                problems.append(f"{name}: saved_text {f} does not exist")
        notes[code] = fm
    return notes, problems


def load_manifest():
    rows, problems = [], []
    for path in sorted(glob.glob(os.path.join(DOCS, "manifest", "*.json"))):
        try:
            data = json.load(open(path, encoding="utf-8"))
        except ValueError as e:
            problems.append(f"{os.path.basename(path)}: not valid JSON: {e}")
            continue
        for r in data:
            r["_batch"] = os.path.basename(path)[:-5]
            f = r.get("file")
            if r.get("saved") and f:
                full = os.path.join(ROOT, f)
                if not os.path.exists(full):
                    problems.append(f"manifest {r['_batch']}: {f} is listed but missing")
                else:
                    r["bytes"] = os.path.getsize(full)
                    digest = hashlib.sha256(open(full, "rb").read()).hexdigest()
                    if r.get("sha256") and r["sha256"] != digest:
                        problems.append(f"manifest {r['_batch']}: sha256 of {f} does not match")
                    r["sha256"] = digest
            for bad in ORIGINAL_URLS:
                if bad in str(r.get("official_url", "")):
                    problems.append(f"manifest {r['_batch']}: {r.get('code')} still cites {bad}")
            rows.append(r)
    return rows, problems


def cell(v):
    if isinstance(v, (list, tuple)):
        v = "; ".join(str(x) for x in v)
    return str(v if v not in (None, "") else "unknown").replace("|", "/").replace("\n", " ")


def main():
    check = "--check" in sys.argv
    notes, problems = load_notes()
    rows, p2 = load_manifest()
    problems += p2
    missing = [c for c in REQUIRED if c not in notes]
    for c in missing:
        problems.append(f"coverage: no note for {c} ({REQUIRED[c][0]})")

    counts = {}
    for n in notes.values():
        if n.get("type") == "PrivacyLaw":
            counts[n.get("status")] = counts.get(n.get("status"), 0) + 1
    print(f"notes: {len(notes)}  required: {len(REQUIRED)}  missing: {len(missing)}  "
          f"law files: {sum(1 for r in rows if r.get('saved'))}  by status: {counts}")
    for p in problems:
        print("PROBLEM", p)
    if check:
        return 1 if problems else 0

    extra = sorted(c for c in notes if c not in REQUIRED)
    regions = ["Europe", "MENA", "Asia-Pacific", "Americas", "Africa"]

    def law(n):
        return "Nonexistent" if n.get("status") == "nonexistent" else cell(n.get("law_name"))

    def url(n):
        return "Nonexistent" if n.get("status") == "nonexistent" else cell(n.get("official_source"))

    # --- kb/privacy_law/README.md
    out = [
        "# Privacy law by jurisdiction", "",
        "Back to the [knowledge base README](../README.md).", "",
        "One note per jurisdiction: what privacy or data protection law exists, where its",
        "authoritative text is published, where the saved copy is in `docs/privacy_law/`, and",
        "what the law requires MineDefender to build. Verified on the date in each note's",
        "`verified_on` field. **This is research, not legal advice; counsel reviews anything",
        "that is acted on.**", "",
        "## How this section is organised", "",
        "- File name: `<code>_<slug>.md`, where `<code>` is the lower-case ISO 3166-1 alpha-2",
        "  code (`de`), a sub-national code (`us-ca`), `eu` for the GDPR, or `xk` for Kosovo.",
        "  Unlike the dated notes in `kb/`, these are reference notes keyed by jurisdiction;",
        "  when a law changes, the note is rewritten and its `verified_on` date moves.",
        "- Every note has the same frontmatter fields and the same twelve H2 sections, so a",
        "  search for one heading (for example `## What MineDefender must build`) finds the",
        "  same kind of knowledge in every country.",
        "- `status` is one of `comprehensive`, `sectoral`, `pending`, `nonexistent`.",
        "  A jurisdiction with no privacy statute has `law_name: \"Nonexistent\"`.",
        "- `read_depth` says how the saved text was read: `full`, `targeted` (the operative",
        "  parts were found and read), `original-language-targeted`, or `not-read`.",
        "- This file and [the requirements matrix](requirements-matrix.md) are generated by",
        "  `tools/privacy_law_index.py`; do not edit them by hand.", "",
        "## Coverage", "",
        f"{len(REQUIRED)} jurisdictions are required (193 UN member states, the Holy See,",
        "Palestine, Taiwan, Kosovo, Hong Kong, Macau, and the European Union itself); "
        f"{len(REQUIRED) - len(missing)} have a note.",
        "", "| Status | Notes |", "|---|---|"]
    for s in sorted(counts):
        out.append(f"| {s} | {counts[s]} |")
    if missing:
        out += ["", "Not yet written: " + ", ".join(f"{REQUIRED[c][0]} (`{c}`)" for c in missing) + "."]
    for region in regions:
        out += ["", f"## {region}", "",
                "| Jurisdiction | Status | Law | In force | Regulator | Note |", "|---|---|---|---|---|---|"]
        for code, (name, reg) in REQUIRED.items():
            if reg != region:
                continue
            n = notes.get(code)
            if not n:
                out.append(f"| {name} | not written | | | | |")
                continue
            out.append(f"| {name} | {cell(n.get('status'))} | {law(n)} | {cell(n.get('in_force'))} | "
                       f"{cell(n.get('regulator'))} | [{code}]({n['_file']}) |")
    if extra:
        out += ["", "## Sub-national and additional notes", "",
                "| Jurisdiction | Status | Law | In force | Note |", "|---|---|---|---|---|"]
        for code in extra:
            n = notes[code]
            out.append(f"| {cell(n.get('jurisdiction') or n.get('title'))} | {cell(n.get('status'))} | "
                       f"{law(n)} | {cell(n.get('in_force'))} | [{code}]({n['_file']}) |")
    open(os.path.join(KB, "README.md"), "w", encoding="utf-8").write("\n".join(out) + "\n")

    # --- kb/privacy_law/requirements-matrix.md
    cols = [("breach_notice_regulator", "Breach notice to regulator"),
            ("breach_notice_individuals", "Breach notice to people"),
            ("access_request_deadline", "Access request deadline"),
            ("erasure_right", "Erasure"), ("portability_right", "Portability"),
            ("child_consent_age", "Child consent age"), ("dpo_required", "Officer required"),
            ("registration_required", "Registration"), ("data_localization", "Localization"),
            ("cross_border_rule", "Cross-border rule"), ("extraterritorial", "Reaches abroad"),
            ("max_penalty", "Maximum penalty")]
    out = ["---", "type: PrivacyLawMatrix",
           'title: "Privacy law requirements matrix"',
           'description: "The build-relevant fields of every jurisdiction note side by side: breach clocks, request deadlines, rights, localization, transfers, penalties."',
           "tags: [privacy-law, matrix, requirements]", "---", "",
           "# Privacy law requirements matrix", "",
           "Back to the [privacy law index](README.md). Generated from the frontmatter of the",
           "jurisdiction notes; the citation for each cell is in the note itself. Research, not",
           "legal advice.", ""]
    for region in regions + ["Sub-national and additional"]:
        codes = [c for c, (_, r) in REQUIRED.items() if r == region] if region in regions else extra
        codes = [c for c in codes if c in notes and notes[c].get("type") == "PrivacyLaw"
                 and notes[c].get("status") != "nonexistent"]
        if not codes:
            continue
        out += [f"## {region}", "", "| Jurisdiction | " + " | ".join(t for _, t in cols) + " |",
                "|---|" + "---|" * len(cols)]
        for c in codes:
            n = notes[c]
            out.append(f"| [{cell(n.get('jurisdiction'))}]({n['_file']}) | "
                       + " | ".join(cell(n.get(k)) for k, _ in cols) + " |")
        out.append("")
    open(os.path.join(KB, "requirements-matrix.md"), "w", encoding="utf-8").write("\n".join(out))

    # --- docs/privacy_law/SOURCES.csv
    by_code = {}
    for r in rows:
        by_code.setdefault(str(r.get("code")), []).append(r)
    with open(os.path.join(DOCS, "SOURCES.csv"), "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["code", "jurisdiction", "region", "status", "law", "official_url", "source_kind",
                    "saved_file", "language", "text_extracted", "bytes", "sha256", "in_force",
                    "regulator", "kb_note", "remarks"])
        for code in list(REQUIRED) + extra:
            n = notes.get(code, {})
            name, region = REQUIRED.get(code, (n.get("jurisdiction", code), n.get("region", "")))
            entries = by_code.get(code) or [{}]
            for r in entries:
                non = n.get("status") == "nonexistent"
                w.writerow([code, name, region, n.get("status", "not written"),
                            "Nonexistent" if non else (r.get("law") or n.get("law_name", "")),
                            "Nonexistent" if non else (r.get("official_url") or n.get("official_source", "")),
                            r.get("source_kind", ""), r.get("file", "") if r.get("saved") else "",
                            r.get("language", ""), r.get("text_extracted", ""), r.get("bytes", ""),
                            r.get("sha256", ""), n.get("in_force", ""), n.get("regulator", ""),
                            "kb/privacy_law/" + n["_file"] if n else "", r.get("remarks", "")])

    # --- docs/privacy_law/privacy_data.py  (the requester's table, corrected and complete)
    lines = ['"""Privacy law by country: status, law and the authoritative source of its text.',
             "", "Generated by tools/privacy_law_index.py from kb/privacy_law/. Do not edit by hand.",
             'Status: Y = comprehensive law enacted, Sectoral, Pending, N = none ("Nonexistent").',
             '"""', "", "privacy_data = ["]
    smap = {"comprehensive": "Y", "sectoral": "Sectoral", "pending": "Pending", "nonexistent": "N"}
    for region in regions:
        lines.append(f"    # --- {region.upper()} ---")
        for code, (name, reg) in REQUIRED.items():
            if reg != region or code not in notes:
                continue
            n = notes[code]
            lines.append("    " + json.dumps({"Country": name, "Code": code, "Region": region,
                                               "Status": smap.get(n.get("status"), "?"),
                                               "Law": law(n), "URL": url(n)}, ensure_ascii=False) + ",")
    lines += ["]", "", 'if __name__ == "__main__":', "    import csv, sys",
              "    w = csv.DictWriter(sys.stdout, fieldnames=list(privacy_data[0]))",
              "    w.writeheader()", "    w.writerows(privacy_data)", ""]
    open(os.path.join(DOCS, "privacy_data.py"), "w", encoding="utf-8").write("\n".join(lines))

    # --- docs/privacy_law/README.md
    saved = [r for r in rows if r.get("saved")]
    out = ["# Privacy law: saved full texts", "",
           "The full text of each jurisdiction's privacy or data protection law, downloaded from",
           "the source named in `SOURCES.csv`. One directory per jurisdiction code. Each saved file",
           "has a plain-text rendering beside it (`<file>.txt`) for searching.", "",
           f"- {len(saved)} law files saved, {sum(r.get('bytes') or 0 for r in saved) // 1024} KiB.",
           "- `SOURCES.csv`: jurisdiction, status, law, authoritative URL, saved file, SHA-256.",
           "- `privacy_data.py`: the original country table, corrected and extended to every country.",
           "- `manifest/`: the per-batch records the two files above are built from.",
           "- The knowledge extracted from these texts is in `kb/privacy_law/`.", "",
           "The texts are copies taken on the date in the manifest; the law in force is whatever",
           "the official source publishes today. Files marked `mirror` in `SOURCES.csv` did not come",
           "from the state's own site.", ""]
    open(os.path.join(DOCS, "README.md"), "w", encoding="utf-8").write("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
