---
type: PrivacyLaw
title: "European Union: GDPR and ePrivacy Directive"
description: "Comprehensive: Regulation (EU) 2016/679 (GDPR), applicable since 25 May 2018 in all EU and EEA states, enforced by national supervisory authorities coordinated in the European Data Protection Board; Directive 2002/58/EC (ePrivacy) sits beside it for terminal equipment, traffic data and electronic marketing."
jurisdiction: "European Union"
code: eu
region: Europe
status: comprehensive
law_name: "Regulation (EU) 2016/679 of the European Parliament and of the Council of 27 April 2016 (General Data Protection Regulation), OJ L 119, 4.5.2016, p. 1; Directive 2002/58/EC of 12 July 2002 (ePrivacy Directive) as amended by Directives 2006/24/EC and 2009/136/EC"
in_force: "2018-05-25"
regulator: "National supervisory authorities of each member state (Art. 51), coordinated by the European Data Protection Board (Art. 68); lead authority under the one-stop-shop (Art. 56)"
gdpr_relation: eu-member
official_source: "http://data.europa.eu/eli/reg/2016/679/oj"
saved_text: [docs/privacy_law/eu/eu_gdpr-2016-679-consolidated_en.html, docs/privacy_law/eu/eu_gdpr-2016-679-oj_en.html, docs/privacy_law/eu/eu_eprivacy-2002-58-consolidated_en.html, docs/privacy_law/eu/eu_gdpr-procedural-2025-2518_en.html]
read_depth: targeted
breach_notice_regulator: "without undue delay and, where feasible, not later than 72 hours after becoming aware, unless unlikely to result in a risk (GDPR Art. 33(1))"
breach_notice_individuals: "without undue delay when the breach is likely to result in a high risk; exceptions for unintelligible (encrypted) data, later risk removal, disproportionate effort (GDPR Art. 34)"
access_request_deadline: "one month from receipt, extendable by two further months (GDPR Art. 12(3))"
erasure_right: yes
portability_right: yes
consent_withdrawal: yes
child_consent_age: "16, member states may lower to not below 13 (GDPR Art. 8(1))"
dpo_required: "conditional (GDPR Art. 37(1))"
registration_required: "no (no general registration; prior consultation only for high residual risk, GDPR Art. 36)"
data_localization: "none: no duty to store in the EU, but transfers out of the EU/EEA are restricted (GDPR Chapter V)"
cross_border_rule: "adequacy decision (Art. 45), else appropriate safeguards such as standard contractual clauses or binding corporate rules (Arts. 46-47), else narrow derogations including explicit consent (Art. 49)"
extraterritorial: yes
max_penalty: "EUR 20 000 000 or 4 % of total worldwide annual turnover, whichever is higher (GDPR Art. 83(5)-(6)); EUR 10 000 000 or 2 % for the lower tier (Art. 83(4))"
tags: [privacy-law, eu, europe, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# European Union: GDPR and ePrivacy Directive

Back to the [privacy law index](README.md). Every EU and EEA member-state note links here; the national notes only describe what each state adds or changes.

This note is a working summary for engineering purposes and is not legal advice.

## Status and authoritative source

- Status: comprehensive. Regulation (EU) 2016/679 (GDPR) was adopted on 27 April 2016, entered into force on 24 May 2016 and applies from 25 May 2018 (Art. 99). It is directly applicable in every member state (Art. 99, final sentence) and was taken into the EEA Agreement, so it also applies in Iceland, Liechtenstein and Norway.
- Authoritative text: the Official Journal of the European Union, OJ L 119, 4.5.2016, ELI `http://data.europa.eu/eli/reg/2016/679/oj`. The EUR-Lex web front end answered HTTP 202 with an empty body to curl on 2026-11-18, so the files were taken from the Publications Office repository (Cellar, `publications.europa.eu/resource/celex/...`), which is the official store behind EUR-Lex.
- Saved files:
  - `docs/privacy_law/eu/eu_gdpr-2016-679-consolidated_en.html`: consolidated version 02016R0679-20160504 (articles only, with the corrigenda worked in; the consolidated text itself says it is a documentation tool without legal effect).
  - `docs/privacy_law/eu/eu_gdpr-2016-679-oj_en.html`: the Official Journal version with all 173 recitals (authentic text as published; does not include later corrigenda).
  - `docs/privacy_law/eu/eu_eprivacy-2002-58-consolidated_en.html`: Directive 2002/58/EC consolidated to 19.12.2009 (after Directive 2009/136/EC).
  - `docs/privacy_law/eu/eu_gdpr-procedural-2025-2518_en.html`: Regulation (EU) 2025/2518 of 26 November 2025 laying down additional procedural rules on GDPR enforcement, OJ L of 12.12.2025; it applies from 2 April 2027 (its final article, paragraph 2). It changes how authorities handle cross-border complaints, not what a controller must build.
- Amendments as of 2026-11-18: the GDPR articles have not been amended since 2016 apart from corrigenda. The Commission's "Digital Omnibus" proposal of November 2025 (COM(2025) 837) would amend parts of the GDPR and move the cookie rule into it; according to secondary reporting found by web search on 2026-11-18 (Addleshaw Goddard, EDRi, ppc.land) only the AI part was adopted (as Regulation (EU) 2026/1744), while the data/GDPR part was still in the legislative procedure. That status rests on secondary sources.
- The ePrivacy Directive is a directive: it binds through each state's transposition law (for example Germany's TDDDG section 25), which the member-state notes identify. The proposed ePrivacy Regulation was withdrawn by the Commission in 2025 (from memory of the Commission's 2025 work programme; not re-verified today).

## Who and what the law covers

- Material scope: processing of personal data wholly or partly by automated means, and manual filing systems (Art. 2(1)). Not covered: purely personal or household activity by a natural person (Art. 2(2)(c)), and law-enforcement processing by competent authorities (Art. 2(2)(d)).
- Personal data is any information relating to an identified or identifiable natural person, expressly including "an online identifier" and "location data" (Art. 4(1)). Network connection metadata (IP addresses, device identifiers, timestamps, destinations) of a household is therefore personal data, and it may relate to several people in the home, not only the paying customer.
- Territorial scope: establishments in the Union (Art. 3(1)); and controllers or processors not established in the Union that offer goods or services to data subjects in the Union, paid or free, or monitor their behaviour in the Union (Art. 3(2)).
- Roles: the controller determines purposes and means (Art. 4(7)); the processor processes on the controller's behalf (Art. 4(8)); two parties jointly determining purposes are joint controllers and need a transparent arrangement (Art. 26).
- Household exemption and the box: the customer running a box at home for their own purposes may be within Art. 2(2)(c), but recital 18 says the Regulation still applies to controllers or processors which provide the means for such processing. MineDefender as the hosted service (Tier 0) is not covered by the customer's exemption.
- Pseudonymised data remains personal data (Art. 4(5), recital 26); only truly anonymous data falls outside (recital 26).

## Lawful bases and consent

- Principles: lawfulness, fairness, transparency; purpose limitation; data minimisation; accuracy; storage limitation; integrity and confidentiality; and accountability, meaning the controller must be able to demonstrate compliance (Art. 5(1)-(2)).
- Six lawful bases: consent, contract necessity, legal obligation, vital interests, public task, legitimate interests (Art. 6(1)(a)-(f)).
- Change of purpose needs a compatibility assessment or fresh consent (Art. 6(4)).
- Consent must be freely given, specific, informed and unambiguous, by a statement or clear affirmative action (Art. 4(11)); the controller must be able to demonstrate it (Art. 7(1)); a consent request in a wider document must be clearly distinguishable (Art. 7(2)); withdrawal at any time, and "It shall be as easy to withdraw as to give consent" (Art. 7(3)); consent bundled with a contract for which the data is not necessary is presumed not free (Art. 7(4)).
- ePrivacy: storing information on, or gaining access to information stored in, a user's terminal equipment needs prior consent after clear and comprehensive information, except where strictly necessary for a service explicitly requested by the user or for the sole purpose of carrying out a transmission (Directive 2002/58/EC Art. 5(3)).
- ePrivacy: confidentiality of communications and related traffic data; interception or storage by others than the users needs the consent of the users concerned (Directive 2002/58/EC Art. 5(1)). Traffic-data rules in Art. 6 and location-data rules in Art. 9 are addressed to providers of public communications networks and publicly available electronic communications services.
- Unsolicited electronic mail for direct marketing needs prior consent, with a limited existing-customer exception and an opt-out in every message (Directive 2002/58/EC Art. 13).

## Rights of the individual

- Transparent communication, free of charge, identity verification where there are reasonable doubts, and a reply "without undue delay and in any event within one month", extendable by two months with notice inside the first month (Art. 12(1)-(6)). Manifestly unfounded or excessive requests may be refused or charged (Art. 12(5)).
- Information at collection (Art. 13) and where data are not obtained from the person, within a reasonable period and at most one month (Art. 14(3)(a)).
- Access and a copy of the data, the first copy free (Art. 15(1), (3)).
- Rectification (Art. 16). Erasure, including when consent is withdrawn, with exceptions for legal obligations and legal claims (Art. 17(1), (3)). Restriction (Art. 18). Notification of rectification/erasure/restriction to each recipient (Art. 19).
- Portability: data the person "has provided", in a "structured, commonly used and machine-readable format", including direct transmission to another controller where technically feasible, when processing rests on consent or contract and is automated (Art. 20(1)-(2)).
- Objection to processing based on legitimate interests or public task, and an absolute right to object to direct marketing (Art. 21(1)-(3)); objection may be exercised by automated means using technical specifications (Art. 21(5)).
- Not to be subject to a decision based solely on automated processing, including profiling, with legal or similarly significant effects, unless necessary for a contract, authorised by law or based on explicit consent, with human intervention safeguards (Art. 22).
- Complaint to a supervisory authority (Art. 77), judicial remedy (Arts. 78-79), compensation for material and non-material damage (Art. 82), representation by non-profit bodies (Art. 80).
- Member states may restrict these rights by law (Art. 23); the national notes list where they did.

## Security and breach notification

- Appropriate technical and organisational measures proportionate to risk, naming pseudonymisation and encryption, ongoing confidentiality, integrity, availability and resilience, timely restoration after an incident, and regular testing (Art. 32(1)).
- Staff and anyone acting under the controller or processor process only on instructions (Art. 32(4), Art. 29).
- Data protection by design and by default: only data necessary for each purpose are processed by default, and by default data are not made accessible to an indefinite number of people without the individual's intervention (Art. 25(1)-(2)).
- Breach to the supervisory authority: without undue delay and where feasible within 72 hours of becoming aware, unless unlikely to result in a risk; late notice must give reasons; content is prescribed; phased reporting allowed (Art. 33(1), (3), (4)).
- Processor to controller: without undue delay after becoming aware (Art. 33(2)).
- Every breach must be documented with facts, effects and remedial action (Art. 33(5)).
- Breach to individuals: without undue delay where a high risk is likely, in clear and plain language; not required where data were rendered unintelligible, for example by encryption (Art. 34(1)-(3)).

## Cross-border transfers and data localization

- No localisation duty inside the EU/EEA; free movement within the Union may not be restricted for data protection reasons (Art. 1(3)).
- Any transfer to a third country, including onward transfers, must comply with Chapter V (Art. 44).
- Routes: Commission adequacy decision (Art. 45); appropriate safeguards such as standard data protection clauses, binding corporate rules, approved codes or certifications, with enforceable rights and effective remedies (Arts. 46-47); derogations for specific situations, including explicit consent after being informed of the risks, and contract necessity, which are for occasional use (Art. 49(1)).
- Third-country court or authority orders to disclose data are recognised only if based on an international agreement (Art. 48).
- Remote access from outside the EU (for example support staff) counts as a transfer in the regulators' reading (EDPB guidance; secondary, not in the saved text).

## Retention and deletion

- Storage limitation: data kept in identifiable form no longer than necessary for the purposes (Art. 5(1)(e)).
- The retention period, or the criteria for it, must be told to the individual (Art. 13(2)(a), Art. 14(2)(a)) and, where possible, recorded in the record of processing (Art. 30(1)(f)).
- Erasure without undue delay when data are no longer necessary, consent is withdrawn, or an objection succeeds (Art. 17(1)); exceptions for legal obligations and legal claims (Art. 17(3)(b), (e)).
- Processors must delete or return all data at the end of the service, at the controller's choice (Art. 28(3)(g)).
- The GDPR sets no fixed retention numbers; national law (tax, accounting, telecom) supplies them.

## Governance duties (officer, registration, records, impact assessments)

- Accountability: implement and be able to demonstrate appropriate measures, including policies (Art. 24).
- Processor contracts with mandatory content; sub-processors only with the controller's authorisation (Art. 28(2)-(4)).
- Records of processing activities for controllers and processors (Art. 30(1)-(2)); exemption for organisations under 250 staff does not apply where processing is not occasional, is risky, or includes special categories (Art. 30(5)), so a service that continuously stores customers' network metadata needs the record.
- Data protection impact assessment before processing likely to result in a high risk, in particular systematic and extensive evaluation based on automated processing, large-scale special-category data, or large-scale systematic monitoring of public areas (Art. 35(1), (3)); each authority publishes its own list of operations requiring one (Art. 35(4)); prior consultation where residual risk stays high, with an eight-week reply period (Art. 36(1)-(2)).
- Data protection officer required for public bodies, for core activities that require "regular and systematic monitoring of data subjects on a large scale", or for large-scale special-category processing (Art. 37(1)); the DPO's contact details are published and sent to the authority (Art. 37(7)); independence and tasks in Arts. 38-39. Member states may require a DPO in more cases (Art. 37(4)); Germany did.
- EU representative: a controller or processor not established in the Union but caught by Art. 3(2) must designate in writing a representative in one of the member states where the data subjects are (Art. 27(1), (3)), unless processing is occasional, not large-scale special-category, and low risk (Art. 27(2)).
- No general registration or licensing with the authority exists under the GDPR.
- One-stop-shop: a controller with a main establishment in the Union deals with one lead authority for cross-border processing (Art. 56); a company without any EU establishment does not get this benefit and can face every national authority (follows from Arts. 55-56).

## Children and sensitive data

- Consent for information society services offered directly to a child is valid from 16; below that it must be given or authorised by the holder of parental responsibility; states may lower the age to no less than 13 (Art. 8(1)); the controller must make reasonable efforts to verify parental consent, taking available technology into account (Art. 8(2)).
- Special categories (racial or ethnic origin, political opinions, religious or philosophical beliefs, trade union membership, genetic data, biometric data for unique identification, health, sex life, sexual orientation) are prohibited to process unless an Art. 9(2) condition applies, most relevantly explicit consent (Art. 9(1), (2)(a)). Case law of the Court of Justice reads "revealing" widely, so browsing destinations can indirectly reveal such data (secondary: CJEU C-184/20 and C-252/21, not in the saved text).
- Criminal conviction and offence data only under official authority or where law authorises it (Art. 10).
- Member states may add conditions for genetic, biometric and health data (Art. 9(4)).

## Penalties and enforcement

- Administrative fines up to EUR 10 000 000 or 2 % of total worldwide annual turnover of the preceding year, whichever is higher, for controller/processor obligations in Arts. 8, 11, 25-39, 42, 43 (Art. 83(4)).
- Up to EUR 20 000 000 or 4 % for the principles and consent (Arts. 5, 6, 7, 9), data subjects' rights (Arts. 12-22), transfers (Arts. 44-49) and non-compliance with an authority's order (Art. 83(5)-(6)).
- Factors for the amount include intent, mitigation, technical measures in place, cooperation and whether the controller notified the infringement itself (Art. 83(2)).
- Corrective powers: warnings, orders to comply, temporary or definitive bans on processing, suspension of data flows (Art. 58(2)).
- Other penalties, including criminal ones, are for member states (Art. 84); see national notes.
- Civil liability: controller liable for damage from infringing processing, processor liable where it breached processor duties or instructions (Art. 82(1)-(2)).

## What MineDefender must build

Consent, lawful basis and proof
- A lawful-basis register that tags every data field and every processing purpose with exactly one basis from Art. 6(1), because the basis must be told to the user and determines which rights apply (Art. 6(1), Art. 13(1)(c)).
- A consent ledger that stores, per person and per purpose, the exact text shown, version, timestamp and method, so consent can be demonstrated later (Art. 7(1)).
- Separate, unticked, per-purpose consent toggles (service operation, analytics, each data sale or buyer class), never bundled into acceptance of terms (Art. 4(11), Art. 7(2), Art. 7(4)).
- A withdrawal control that takes no more steps than granting did, takes effect for future processing at once, and propagates to processors and buyers (Art. 7(3), Art. 19).
- Explicit consent capture (a distinct confirmation step) wherever network metadata could reveal health, religion, politics or sexual orientation, especially before any sale (Art. 9(2)(a)).
- Any software on the box or in a browser or app that reads or writes data on the user's device beyond what is strictly necessary for the service the user asked for must ask for consent first (Directive 2002/58/EC Art. 5(3), as transposed nationally).
- A purpose-binding check in the data pipeline that blocks reuse of data for a purpose it was not collected for unless a compatibility assessment or new consent is recorded (Art. 5(1)(b), Art. 6(4)).

Transparency
- A privacy notice shown at or before collection that states controller identity and contact, DPO contact, purposes and bases, recipients, transfers, retention, all rights, the right to withdraw consent, the right to complain, and whether automated decision-making exists (Art. 13(1)-(2)).
- A notice path for household members and guests whose traffic the box records but who are not the account holder, since they are data subjects whose data is not obtained from them (Art. 14), or a documented reason why the household exemption or Art. 14(5) applies.
- Notices in clear and plain language, which in practice means the language of each market served (Art. 12(1); national language rules are in the member-state notes).

Rights handling
- A request intake and tracking system with a one-month clock from receipt, a recorded extension notice inside that month when used, and identity verification that does not collect more data than needed (Art. 12(2)-(6)).
- A self-service "download my data" export producing a full copy (Art. 15(3)) and a structured, commonly used, machine-readable export (for example JSON or CSV with a documented schema) for portability, plus a direct transfer option to another controller where technically feasible (Art. 20(1)-(2)).
- Correction of account and profile data, and a way to annotate or dispute inaccurate records (Art. 16).
- Hard deletion across primary stores, replicas, search indexes, analytics copies and, on a defined cycle, backups, with a list of fields kept under a legal exception and the legal ground for each (Art. 17(1), (3)).
- A "restrict processing" state that freezes a record from all use except storage (Art. 18).
- A recipient log so that every party who received a person's data, including each data buyer, can be told of erasure, rectification or restriction, and so the person can be told who the recipients were (Art. 19, Art. 15(1)(c)).
- An objection switch for any processing based on legitimate interests and an unconditional stop for direct marketing (Art. 21(1)-(3)).
- No fully automated decision with legal or similarly significant effect (for example automatic account termination or pricing based on profiling) without a human review path and the right to contest (Art. 22(3)).

Data sale by the customer
- Sale of a customer's data to a buyer is a disclosure to a recipient that needs its own lawful basis, in practice specific consent per buyer or buyer category, plus explicit consent where special categories may be revealed (Art. 6(1)(a), Art. 9(2)(a)).
- The sale flow must name the buyer or buyer category, the purpose, the data scope and any non-EU destination before consent (Art. 13(1)(e)-(f)).
- The account holder's consent does not cover other people in the household; the sale pipeline must either exclude data attributable to others, anonymise it, or obtain their consent (Art. 4(1), Art. 6(1)).
- A contract with each buyer defining roles (independent controller, joint controller or processor) and a joint-controller arrangement where purposes are jointly set (Art. 26, Art. 28).
- A revocation channel to buyers so that withdrawal of consent stops further delivery and triggers the erasure notice (Art. 7(3), Art. 17(2), Art. 19).

Security and breach
- Encryption in transit and at rest, pseudonymisation of identifiers in analytics and sale datasets, tested restore, and a recurring security test programme, sized to the risk (Art. 32(1)(a)-(d)).
- Role-based access with logging of staff access to customer data, since staff may act only on instructions and the controller must demonstrate compliance (Art. 32(4), Art. 5(2)).
- Privacy-protective defaults: minimum collection, shortest retention and no sharing unless the user turns it on (Art. 25(2)).
- Breach detection and an incident runbook with a 72-hour timer that starts at awareness, a template holding the Art. 33(3) content, and a routing table of the competent authority per country (Art. 33(1), (3), Art. 55).
- A breach register recording every incident, including those not notified, with reasoning (Art. 33(5)).
- A tested mass-notification channel to affected users for high-risk breaches, and key management good enough that encrypted data counts as unintelligible (Art. 34(1), (3)(a)).
- Where MineDefender acts as processor (for example hosting on the customer's behalf), immediate breach notice to the controller (Art. 33(2)).

Storage location and transfers
- A data-location inventory per system and per sub-processor, and a transfer mechanism (adequacy decision or standard contractual clauses plus a transfer impact assessment) before any personal data leaves the EU/EEA, including remote support access (Arts. 44-46).
- The ability to pin a customer's data to an EU/EEA region, which removes most transfer work (Art. 44).
- A procedure for foreign government or court demands that refuses disclosure not grounded in an international agreement or another Chapter V route (Art. 48).

Retention
- A retention schedule per data category with automated deletion jobs and evidence that they ran (Art. 5(1)(e), Art. 5(2)).
- Deletion or return of all customer data at contract end where MineDefender is processor (Art. 28(3)(g)).

Governance
- A record of processing activities kept current, with the Art. 30(1) fields (Art. 30(1), (5)).
- A data protection impact assessment before launch, since the product systematically records household network behaviour and may involve sale; check each national authority's Art. 35(4) list (Art. 35(1), (3)-(4)).
- A decision, documented, on whether a DPO is mandatory (regular and systematic monitoring on a large scale), and DPO contact published in the notice (Art. 37(1)(b), (7)).
- An EU representative appointed in writing if the company has no EU establishment, named in the privacy notice (Art. 27(1), Art. 13(1)(a)).
- Written processor agreements with every vendor that touches personal data, and a sub-processor list with change notice (Art. 28(2)-(3)).

Children
- An age gate or account-holder attestation and a parental-consent path for users under the national digital consent age, which ranges from 13 to 16 by state (Art. 8(1)-(2)); the per-state age is in each national note.

## Open points and uncertainty

- Whether the customer operating the box is covered by the household exemption (Art. 2(2)(c)) once the data is sold is doubtful: selling data is hardly a "purely personal" activity, and the customer may then be a controller toward other household members. Needs legal advice.
- Whether MineDefender is controller, joint controller or processor for box data held under the customer's control depends on the final architecture (who holds keys, who decides purposes). The build list above assumes controller duties for Tier 0.
- Whether the box or Tier 0 is an "electronic communications service" under the ePrivacy Directive (which would bring Arts. 5, 6, 9 on traffic and location data into play) was not resolved; a home monitoring device is probably not a publicly available communications service, but recording other people's communications metadata raises Art. 5(1) confidentiality as transposed nationally.
- The Digital Omnibus GDPR/ePrivacy amendments: status taken from secondary reporting only; the proposal text was not saved or read. Recheck before launch.
- Related EU acts not saved or read here but likely relevant: the Data Act (Regulation (EU) 2023/2854, connected-product data access, applicable from 12 September 2025), the Data Governance Act (Regulation (EU) 2022/868, notification duty for "data intermediation services", which a marketplace for customers' data may be), the Cyber Resilience Act (Regulation (EU) 2024/2847, security duties for products with digital elements) and the NIS2 Directive. These statements are from memory and were not verified today.
- The statement that the ePrivacy Regulation proposal was withdrawn is from memory.
- The fine amounts in Art. 83 were confirmed by reading the article structure, and the figures are quoted from the text of Art. 83(4)-(5).
- Recitals were not read systematically; only recitals 18 and 26 are relied on.
