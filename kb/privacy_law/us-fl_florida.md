---
type: PrivacyLaw
title: "Florida (US): Digital Bill of Rights (applies only to very large companies)"
description: "Narrow privacy law, Fla. Stat. 501.701 to 501.722, in force since 2024-07-01: full duties only for companies with over USD 1 billion revenue, but a consent rule for selling sensitive data applies to every for-profit business; enforced by the Department of Legal Affairs."
jurisdiction: "Florida (United States)"
code: us-fl
region: Americas
status: sectoral
law_name: "Florida Digital Bill of Rights, Fla. Stat. 501.701 to 501.722 (ch. 2023-201); Florida Information Protection Act, Fla. Stat. 501.171"
in_force: "2024-07-01"
regulator: "Florida Department of Legal Affairs (Attorney General)"
gdpr_relation: none
official_source: "http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0500-0599/0501/0501.html"
saved_text: [docs/privacy_law/us-fl/us-fl_fdbr-ch501_en.html]
read_depth: targeted
breach_notice_regulator: "Department of Legal Affairs if 500 or more individuals, no later than 30 days (501.171(3)(a))"
breach_notice_individuals: "as expeditiously as practicable, no later than 30 days (501.171(4); the 30-day figure for individuals is from memory)"
access_request_deadline: "45 days for covered controllers (501.706(2))"
erasure_right: limited
portability_right: limited
consent_withdrawal: no
child_consent_age: "under 18 is a child (501.702(6))"
dpo_required: "no (no provision in the act)"
registration_required: "no (no provision)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "up to USD 50,000 per violation, which may be tripled in listed cases (501.72(1)); amount not re-read in full"
tags: [privacy-law, us-fl, americas, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Florida (US): Digital Bill of Rights (applies only to very large companies)

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: sectoral for this project. The Florida Digital Bill of Rights is Part V of Chapter 501, sections 501.701 to 501.722, created by ch. 2023-201 (history lines). Trackers disagree on whether to count it as a comprehensive law because of its narrow reach.
- In force 2024-07-01 (from memory).
- Regulator: the Department of Legal Affairs, which must also adopt implementing rules (501.72(5)).
- Authoritative source: Online Sunshine, the official site of the Florida Legislature, http://www.leg.state.fl.us/statutes/ (downloaded directly, official). The saved file is the whole Chapter 501 as displayed on 2026-11-18; Part V and the breach section 501.171 are inside it. The .txt rendering was produced with a simple tag stripper because pandoc's output was unusable for this page.
- Read depth: targeted (501.702(6) to (9), 501.703, 501.715, 501.72, 501.706 periods, 501.171 opening).

## Who and what the law covers

- The part applies to a person who conducts business in Florida or produces a product or service used by its residents and processes or sells personal data (501.703(1)), but its duties attach to a 'controller', defined as a for-profit entity that conducts business in Florida, collects personal data, determines the purposes and means of processing, 'makes in excess of $1 billion in global gross annual revenues', and either derives 50 percent or more of revenue from online advertising, operates a cloud-connected smart speaker with a virtual assistant, or operates an app store with at least 250,000 applications (501.702(9)(a)).
- MineDefender is a small company: it is NOT a controller under this part.
- One rule reaches smaller businesses: 'A person who meets the requirements of s. 501.702(9)(a)1.-3.' (for profit, does business in Florida, collects personal data about consumers) 'may not engage in the sale of personal data that is sensitive data without receiving prior consent from the consumer' (501.715(1)). MineDefender meets those three points.
- Nonprofits, state agencies, GLBA and HIPAA entities are outside the part (501.703(2)).

## Lawful bases and consent

- Consent is a clear affirmative act, freely given, specific, informed and unambiguous; acceptance of broad terms of use, hovering or closing content, and agreement obtained through dark patterns are not consent (501.702(7)).
- Sale of sensitive data needs prior consent, and for a known child the authorization required by the section (501.715(1)).
- A person selling sensitive data must post: 'NOTICE: This website may sell your sensitive personal data.' (501.715(2)).

## Rights of the individual

- For covered controllers: consumer rights (501.705), response within 45 days (501.706(2)), notice of completion within 60 days (501.706(4)), appeal answered within 60 days (501.707(3)). These do not bind MineDefender.

## Security and breach notification

- Breach: a covered entity must notify the Department of Legal Affairs of any breach affecting 500 or more individuals in Florida 'as expeditiously as practicable, but no later than 30' days (501.171(3)(a)), and must notify affected individuals (501.171(4)).
- 501.171 also requires reasonable measures to protect personal information (501.171(2); from memory).

## Cross-border transfers and data localization

- No transfer restriction or data localization rule was found in the saved texts.

## Retention and deletion

- No retention rule that binds a company of MineDefender's size was found in Part V.

## Governance duties (officer, registration, records, impact assessments)

- For covered controllers: privacy notices (501.711) and data protection assessments (501.713). Not applicable to MineDefender.

## Children and sensitive data

- A child is 'an individual younger than 18 years of age' (501.702(6)).
- Sensitive data sale rules are in 501.715; the definition of sensitive data in 501.702 was not read but follows the usual list including precise geolocation (from memory).

## Penalties and enforcement

- Enforcement is solely by the Department of Legal Affairs as an unfair and deceptive trade practice (501.72(1)); penalties may be tripled for violations involving a known child, failure to delete or correct, or continued sale after opt-out (501.72(1)(a)-(c)).
- The department may grant a 45-day cure period, which does not apply to violations involving a known child (501.72(2)).
- 'This part does not establish a private cause of action' (501.72(8)).

## What MineDefender must build

- Prior consent, with stored proof, before any sale of sensitive data of a Florida resident; this applies to MineDefender at any size (501.715(1)).
- The literal notice 'NOTICE: This website may sell your sensitive personal data.' if sensitive data is sold (501.715(2)).
- Consent screens that are not bundled into terms of use and contain no dark patterns (501.702(7)).
- Breach detection with a 30-day clock and Department of Legal Affairs notice at 500 or more Florida individuals (501.171(3)(a)).

## Open points and uncertainty

- The in-force date, the sensitive-data definition and parts of 501.171 are from memory.
- Whether a sale directed by the customer is a sale 'engaged in' by MineDefender under 501.715 is not settled by the text read.
- Florida 2026 session amendments were not checked; the saved page is the legislature's current online edition.
