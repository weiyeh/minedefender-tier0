---
type: PrivacyLawSynthesis
title: "Privacy law: cross-country findings for the product, and what is not yet verified"
description: "Where selling personal data is restricted, where data must stay in the country, where the breach clock is shorter than 72 hours, what was wrong in the original country table, and which notes rest on unverified sources."
jurisdiction: "Cross-country findings"
code: findings
status: research
tags: [privacy-law, synthesis, data-sale, data-localization, breach-notification, gaps]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Privacy law: cross-country findings

Back to the [privacy law index](README.md); field-by-field comparison in the
[requirements matrix](requirements-matrix.md). Every point below is taken from a jurisdiction
note, where the article citation and its caveats are. Research, not legal advice: each of
these needs counsel before it is relied on.

## The original country table was not sourced

The table this section started from gave three URLs for 75 countries:
`dlapiperdataprotection.com` (a law-firm guide), `vaultjs.com` (a vendor) and `unctad.org`
(a UN agency home page). None is the authoritative source of any country's law. Every row
now carries the official gazette, legislation database or regulator page in the note's
`official_source` field and in `docs/privacy_law/SOURCES.csv`. The table also covered 75
countries; this section covers 200 jurisdictions.

Rows whose law or status had changed:

| Country | Table said | Found |
|---|---|---|
| [Albania](al_albania.md) | Law No. 9887 | Repealed by Law 124/2024 |
| [Vietnam](vn_vietnam.md) | Pending, Decree 13/2023 | Law 91/2025 in force 2026-01-01; Decree 356/2025 repeals Decree 13 |
| [Ethiopia](et_ethiopia.md) | Draft pending | Proclamation 1321/2024 in force 2024-07-24 |
| [Bangladesh](bd_bangladesh.md) | Act / Ordinance | 2025 Ordinance replaced by the Personal Data Protection Act 2026 |
| [Mexico](mx_mexico.md) | 2010 federal law | New law in force 2025-03-21; the INAI regulator abolished |
| [Chile](cl_chile.md) | Law 19.628 | Still governs; rewritten by Law 21.719 from 2026-12-01 |
| [Guatemala](gt_guatemala.md) | No framework | No enacted law; classed pending because a bill exists (unverified) |
| [Lebanon](lb_lebanon.md) | Sectoral, Law 81/2018 | Classed comprehensive, but the text was not obtained |
| [India](in_india.md) | DPDP Act | Enacted; substantive duties start 2027-05-13 |
| [Israel](il_israel.md) | Protection of Privacy Law | Amendment 13 in force 2025 |
| [United Kingdom](gb_united-kingdom.md) | DPA 2018 / UK GDPR | Amended by the Data (Use and Access) Act 2025 |
| [Australia](au_australia.md), [Malaysia](my_malaysia.md), [Oman](om_oman.md) | Base acts | Amended 2024-2026; see notes |
| [United States](us_united-states.md) | 20+ state frameworks | 23 states by this section's count; see [state coverage](us-states_coverage.md) |

## Where the customer-sells-their-data feature is restricted

The product's thesis is that the customer may sell their own data. These laws restrict the
sale of personal data on their face, some with no stated consent exception:

| Jurisdiction | Rule as read |
|---|---|
| [Uganda](ug_uganda.md) | Selling or offering for sale personal data of any person is an offence (s.37) |
| [Ethiopia](et_ethiopia.md) | Selling or offering to sell personal data is a criminal act (Art.64(3)(c)) |
| [Botswana](bw_botswana.md) | Selling personal data is an offence (s 84(2)) |
| [Gambia](gm_gambia.md) | Bill s. 17 criminalises selling personal data; the enacted wording was not obtained |
| [Vietnam](vn_vietnam.md) | Buying and selling prohibited (Law Art. 7(6)); a consent-based transfer, even for a fee, is treated as not a sale, with consent for each transfer (Art. 17; Decree Art. 7(3)) |
| [Ghana](gh_ghana.md) | Selling, or buying, the personal data of another person is a crime; the data subject must be the seller |
| [New Jersey](us-nj_new-jersey.md) | Sale of sensitive data banned for every entity regardless of size; sellers to data brokers must register |
| [Maryland](us-md_maryland.md) | Sale of sensitive data prohibited with no consent exception |
| [Connecticut](us-ct_connecticut.md), [Minnesota](us-mn_minnesota.md), [Texas](us-tx_texas.md), [Nebraska](us-ne_nebraska.md) | Small-company exemptions do not cover selling personal or sensitive data |
| [Australia](au_australia.md) | The small-business exemption is lost by trading in personal information without consent (s 6D) |
| [Israel](il_israel.md) | Databases over 10,000 persons kept mainly to supply data for payment must register and appoint a privacy officer |
| [United States, federal](us_united-states.md) | Sales to countries of concern restricted (28 CFR 202; the 2024 foreign adversaries act) |

Under the GDPR and the laws modelled on it there is no "data sale" rule: each buyer and
purpose needs its own separate, revocable consent, never a condition of the service
([EU](eu_european-union.md)).

## Where data must stay in the country

Strict, as recorded in the notes: [Russia](ru_russia.md), [Kazakhstan](kz_kazakhstan.md)
(unverified), [Ethiopia](et_ethiopia.md), [Rwanda](rw_rwanda.md), [Zambia](zm_zambia.md),
[Cuba](cu_cuba.md). [Botswana](bw_botswana.md) requires a copy to remain in the country.
Conditional rules (permit, approval, category of data) apply in about 35 more, among them
[China](cn_china.md), [India](in_india.md), [Vietnam](vn_vietnam.md),
[Uzbekistan](uz_uzbekistan.md), [Tanzania](tz_tanzania.md), [Kenya](ke_kenya.md),
[Vanuatu](vu_vanuatu.md) and [Algeria](dz_algeria.md); the matrix lists them all. A
LocalDefender in the customer's home keeps the data in the country by construction; the
hosted Tier 0 service does not, so hosting location is a per-country launch question.

## Where the breach clock is shorter than 72 hours

| Clock | Jurisdictions |
|---|---|
| 24 hours | [Zambia](zm_zambia.md), [Zimbabwe](zw_zimbabwe.md), [Russia](ru_russia.md) (initial notice), [Kuwait](kw_kuwait.md) |
| 48 hours | [Peru](pe_peru.md), [Rwanda](rw_rwanda.md) |
| "Immediately" | [Uganda](ug_uganda.md), [Armenia](am_armenia.md), [China](cn_china.md), [Belarus](by_belarus.md) (at most 3 working days), [Israel](il_israel.md) (severe incidents) |

A system built to detect, decide and notify within 24 hours satisfies every clock found.

## Laws that change soon

[Chile](cl_chile.md) 2026-12-01; [Sri Lanka](lk_sri-lanka.md) 2027-01-01 (press reports);
[Delaware](us-de_delaware.md) thresholds, [Oklahoma](us-ok_oklahoma.md) and
[Louisiana](us-la_louisiana.md) 2027-01-01; [Montenegro](me_montenegro.md) about 2027-03-19;
[Alabama](us-al_alabama.md) 2027-05-01; [India](in_india.md) 2027-05-13;
[Paraguay](py_paraguay.md) 2027-11-27; [Vermont](us-vt_vermont.md) 2028-01-01. Enacted with
no date yet: [Taiwan](tw_taiwan.md) 2025 amendments, [Japan](jp_japan.md) Act 56 of 2026,
[Bahamas](bs_bahamas.md) 2025 Act. Passed but not commenced: [Grenada](gd_grenada.md),
[Saint Kitts and Nevis](kn_saint-kitts-and-nevis.md), [Belize](bz_belize.md),
[Guyana](gy_guyana.md).

## What is not verified

How the texts were read: 10 notes from a full read, 173 from a targeted read of the
operative parts (67 of those in the original language without an official translation),
48 with no read of a primary text (11 of them jurisdictions with no law). No translation was compared with its original.

- **A law exists but no text was saved** (sites refused scripted downloads, were down, or
  no official copy is online): Burundi, Quebec, DR Congo, France, Equatorial Guinea,
  Kyrgyzstan, Kazakhstan, Lebanon, Liberia, Lithuania, Madagascar, Macau, Niger, New Zealand,
  Syria, Tajikistan, Turkmenistan, Ukraine, Kentucky. These notes rest on secondary sources
  or the model's memory and say so; treat their citations as provisional.
- **Status itself is uncertain:** Afghanistan, Eritrea, Iraq, North Korea (absence not
  proven); Comoros, Liberia, Sierra Leone, Syria, Haiti, Maldives, Laos, Lebanon.
- **Web search ran out** partway through most batches, so checks for amendments after
  about mid-2026 are incomplete; each note's last section says what was not checked.
- **31 saved files are mirrors**, not the state's own copy (13 US states are Internet
  Archive captures of the official pages); `SOURCES.csv` marks them `mirror`.
- **25 saved files are scans with no text layer** and cannot be searched; none was OCRed.
- **Commencement** of several Caribbean, Pacific and African acts rests on secondary
  sources.
