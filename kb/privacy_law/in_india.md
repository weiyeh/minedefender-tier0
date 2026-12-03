---
type: PrivacyLaw
title: "India: Digital Personal Data Protection Act 2023 and Rules 2025"
description: "Comprehensive law enacted 2023; institutional provisions in force since 13 November 2025, consent-manager provisions since November 2026, the substantive duties start 13 May 2027; regulator is the Data Protection Board of India."
jurisdiction: "India"
code: in
region: Asia-Pacific
status: comprehensive
law_name: "Digital Personal Data Protection Act, 2023 (No. 22 of 2023); Digital Personal Data Protection Rules, 2025 (G.S.R. 846(E))"
in_force: "2025-11-13 (ss. 1, 2, 18-26, 35, 38-43, 44(1),(3)); 2026-11-13 (s. 6(9), s. 27(1)(d), rule 4); not yet: 2027-05-13 (all substantive duties)"
regulator: "Data Protection Board of India (policy: Ministry of Electronics and Information Technology, MeitY)"
gdpr_relation: none
official_source: "https://www.meity.gov.in/static/uploads/2024/06/2bf1f0e9f04e6fb4f8fef35e82c42aa5.pdf"
saved_text: [docs/privacy_law/in/in_dpdp-act-2023_en.pdf, docs/privacy_law/in/in_dpdp-rules-2025_hi-en.pdf]
read_depth: targeted
breach_notice_regulator: "without delay, then detailed report within 72 hours of becoming aware (Act s. 8(6); Rule 7(2))"
breach_notice_individuals: "every affected Data Principal, without delay, every breach, no risk threshold (Act s. 8(6); Rule 7(1))"
access_request_deadline: "not specified for access itself; grievances must be answered within a published period of at most 90 days (Act s. 11, s. 13; Rule 14(3))"
erasure_right: yes
portability_right: no
consent_withdrawal: yes
child_consent_age: "18 (verifiable parental consent below 18; Act s. 2(f), s. 9)"
dpo_required: "conditional (Significant Data Fiduciaries only, India-based; Act s. 10(2)(a)); everyone must publish a contact person (s. 8(9); Rule 9)"
registration_required: "no (only Consent Managers register with the Board; Act s. 6(9); Rule 4)"
data_localization: "conditional: none by default; the Government may restrict transfers to notified countries (s. 16) and may bar Significant Data Fiduciaries from exporting specified data and its traffic data (Rule 13(4))"
cross_border_rule: "allowed everywhere except countries the Central Government restricts by notification (negative list), plus Government conditions on disclosure to foreign States (s. 16; Rule 15)"
extraterritorial: yes
max_penalty: "up to INR 250 crore (2.5 billion rupees) per breach (s. 33; Schedule item 1)"
tags: [privacy-law, in, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# India: Digital Personal Data Protection Act 2023 and Rules 2025

Back to the [privacy law index](README.md).

This note is a working summary for engineering, not legal advice.

## Status and authoritative source

- The Digital Personal Data Protection Act, 2023 (Act No. 22 of 2023, "DPDP Act") received assent on 11 August 2023 and was published in the Gazette of India the same day. Section 1(2) leaves commencement to Government notification, with different dates allowed for different provisions.
- The Digital Personal Data Protection Rules, 2025 were notified as G.S.R. 846(E) in the Gazette of India Extraordinary No. 760 dated Thursday 13 November 2025 (the gazette upload identifier is dated 14 November 2025, which is why some commentators count from the 14th).
- Rules in force today (18 November 2026): rules 1, 2 and 17 to 21 (definitions and the Board) from publication (Rule 1(2)); rule 4 (Consent Manager registration) one year after publication, that is from 13 November 2026 (Rule 1(3)).
- Rules NOT yet in force: rules 3, 5 to 16, 22 and 23 (notice, security safeguards, breach intimation, retention, children, Significant Data Fiduciary duties, rights, transfers, appeals) start eighteen months after publication, that is 13 May 2027 (Rule 1(4)).
- Act provisions: the commencement notification (G.S.R. 843(E) of 13 November 2025) could not be downloaded from the official gazette (see the last section). According to secondary summaries (Taxmann, AZB, Shardul Amarchand notes), it brought sections 1, 2, 18 to 26, 35, 38 to 43 and 44(1) and (3) into force on 13 November 2025; section 6(9) and section 27(1)(d) one year later; and sections 3 to 5, 6(1) to (8) and (10), 7 to 17, 27 (rest), 28 to 34, 36, 37 and 44(2) eighteen months later. This mirrors the staggering visible in Rule 1 of the saved Rules.
- Practical position today: the Board exists and Consent Managers can register, but the duties on Data Fiduciaries and the rights of Data Principals are not enforceable until 13 May 2027. Until then section 43A of the Information Technology Act, 2000 and the 2011 "SPDI Rules" continue (section 44(2), which repeals section 43A, is in the last tranche according to the secondary summaries).
- Regulator: the Data Protection Board of India (Act ss. 18 to 26), an adjudicatory body that works as a "digital office" (Rule 20). Appeals go to the Telecom Disputes Settlement and Appellate Tribunal (Act s. 29; Rule 22).
- Authoritative text: MeitY's copies of the Gazette of India publications, saved as `docs/privacy_law/in/in_dpdp-act-2023_en.pdf` (Hindi gazette header, English text) and `docs/privacy_law/in/in_dpdp-rules-2025_hi-en.pdf` (Hindi text first, English text from the page headed G.S.R. 846(E)).

## Who and what the law covers

- Personal data in digital form, or collected on paper and later digitised, processed within India (s. 3(a)).
- Processing outside India if it is connected with offering goods or services to Data Principals within India (s. 3(b)). A foreign company selling a home box or hosted service to people in India is covered.
- Not covered: processing by an individual for a personal or domestic purpose, and personal data made publicly available by the Data Principal herself or under a legal duty (s. 3(c)).
- Roles: "Data Fiduciary" (decides purpose and means), "Data Processor", "Data Principal" (the individual; for a child, includes the parents or lawful guardian), "Consent Manager", "Significant Data Fiduciary" (s. 2).
- No category of "sensitive" personal data exists in the Act; all personal data is treated alike.
- The Central Government can exempt State instrumentalities, and startups or classes of fiduciaries from some duties (s. 17).

## Lawful bases and consent

- Only two grounds: consent of the Data Principal, or one of the listed "certain legitimate uses" (s. 4).
- Consent must be free, specific, informed, unconditional and unambiguous with a clear affirmative action, and limited to the personal data necessary for the specified purpose (s. 6(1)).
- A notice must accompany or precede every consent request: the personal data and purpose, how to exercise rights, and how to complain to the Board (s. 5(1)); the request must be available in English or any language of the Eighth Schedule to the Constitution and give the contact of the Data Protection Officer or other contact person (s. 5(3), s. 6(3)).
- The notice must be understandable independently of any other information, in clear and plain language, with an itemised description of the personal data and the specific purposes and goods or services enabled, and a link to withdraw consent and exercise rights (Rule 3).
- Withdrawal must be as easy as giving consent (s. 6(4)); on withdrawal the fiduciary and its processors must stop processing within a reasonable time (s. 6(6)).
- The Data Fiduciary carries the burden of proving that notice was given and consent obtained (s. 6(10)).
- Consent can be given, managed, reviewed and withdrawn through a Consent Manager registered with the Board (s. 6(7) to (9)); a Consent Manager must be a company incorporated in India with net worth of at least two crore rupees (Rules, First Schedule, Part A items 1 and 4).
- Legitimate uses without consent include: data voluntarily provided by the Data Principal for a specified purpose where she has not objected; State benefits and services; legal obligations; court orders; medical emergencies; employment purposes (s. 7). There is no general "legitimate interests" or "contract" ground.

## Rights of the individual

- Access: a summary of the personal data processed, the processing activities, and the identities of all other fiduciaries and processors with whom the data has been shared, with a description of the data shared (s. 11(1)). The right applies where processing was based on consent or on voluntary provision.
- Correction, completion, updating and erasure (s. 12); erasure must follow unless retention is necessary for the specified purpose or for legal compliance (s. 12(3)).
- Grievance redressal by the fiduciary or Consent Manager, which must be exhausted before going to the Board (s. 13).
- Nomination of another person to exercise rights on death or incapacity (s. 14).
- No right to data portability and no right against automated decisions appears in the Act.
- The fiduciary must publish how to make requests and which identifiers it needs (Rule 14(1)), and publish a grievance response period "not exceeding ninety days" (Rule 14(3)).
- Data Principals also have duties, for example not to file false or frivolous complaints and not to impersonate (s. 15), with a penalty of up to ten thousand rupees (Schedule item 5).

## Security and breach notification

- The fiduciary must protect personal data, including data handled by its processors, by "reasonable security safeguards" (s. 8(5)).
- Minimum safeguards: encryption, obfuscation, masking or virtual tokens; access control; logs, monitoring and review to detect unauthorised access; backups for continuity; retention of logs and personal data for one year for breach investigation; security clauses in processor contracts; technical and organisational measures (Rule 6(1)(a) to (g)).
- Processors may be engaged only under a valid contract (s. 8(2)).
- Breach: notify the Board and each affected Data Principal of every personal data breach (s. 8(6)). There is no materiality threshold.
- To each affected Data Principal "without delay", through her account or registered channel: description, likely consequences, mitigation measures, safety steps she can take, and a contact person (Rule 7(1)).
- To the Board: "without delay" a description (nature, extent, timing, location, likely impact), and "within seventy-two hours of becoming aware" (or longer if the Board allows) detailed information, causes, mitigation, findings about who caused it, remedial measures and a report on the intimations to individuals (Rule 7(2)).

## Cross-border transfers and data localization

- Transfers abroad are permitted unless the Central Government restricts transfer to a notified country or territory (s. 16(1)). No restricted-country list was found as of today.
- Stricter sectoral localisation laws remain in force and prevail (s. 16(2)), for example the Reserve Bank of India payment-data rules (not part of the saved text).
- Data may be transferred subject to any requirements the Central Government specifies about making it available to a foreign State or its agencies (Rule 15).
- Significant Data Fiduciaries must ensure that personal data specified by the Government on a committee's recommendation, and "the traffic data pertaining to its flow", is not transferred outside India (Rule 13(4)). No such specification was found as of today.

## Retention and deletion

- Erase personal data when consent is withdrawn or as soon as it is reasonable to assume the specified purpose is no longer served, whichever is earlier, unless a law requires retention; and make processors erase it too (s. 8(7)).
- For very large e-commerce, online gaming and social media fiduciaries the purpose is deemed no longer served three years after the user's last contact (Rule 8(1); Third Schedule), and the user must be warned at least 48 hours before erasure (Rule 8(2)).
- Every fiduciary must keep personal data, associated traffic data and processing logs for a minimum of one year from the processing, for the purposes in the Seventh Schedule (Government access), then erase them unless another law requires more (Rule 8(3)). The rule's own illustration says the one-year minimum applies even if the user deletes her account.

## Governance duties (officer, registration, records, impact assessments)

- Every fiduciary must publish the business contact information of a Data Protection Officer, if applicable, or of a person able to answer questions about processing (s. 8(9); Rule 9).
- Every fiduciary must have an effective grievance mechanism (s. 8(10)).
- Significant Data Fiduciaries (designated by Government notification on volume, sensitivity, risk and similar factors, s. 10(1)) must appoint a Data Protection Officer based in India who answers to the board of directors, appoint an independent data auditor, and carry out periodic Data Protection Impact Assessments and audits (s. 10(2)).
- For them the DPIA and audit are annual, with a report of significant observations to the Board (Rule 13(1), (2)), plus due diligence that algorithmic software does not pose a risk to Data Principals' rights (Rule 13(3)).
- No general registration of fiduciaries and no general record-of-processing duty appear in the Act; logs are required as a security measure (Rule 6(1)(c), (e)).
- The Government can demand information from any fiduciary or intermediary for Seventh Schedule purposes (s. 36; Rule 23).

## Children and sensitive data

- A child is anyone under 18 (s. 2(f)).
- Verifiable consent of the parent or lawful guardian is required before processing a child's data, and likewise for a person with a disability who has a lawful guardian (s. 9(1); Rules 10 and 11).
- No processing likely to cause detrimental effect on a child's well-being (s. 9(2)); no tracking or behavioural monitoring of children and no advertising targeted at children (s. 9(3)).
- Exemptions exist for listed classes (health, education, child-care, safety location tracking) and purposes (Rule 12; Fourth Schedule).
- The parent's identity and adulthood must be checked using reliable details already held or a voluntarily provided token such as one from a Digital Locker service provider (Rule 10(1)).

## Penalties and enforcement

- The Board imposes monetary penalties after inquiry (s. 33; Schedule): security safeguard failure up to INR 250 crore (item 1); failure to notify a breach up to INR 200 crore (item 2); children's obligations up to INR 200 crore (item 3); Significant Data Fiduciary obligations up to INR 150 crore (item 4); any other breach up to INR 50 crore (item 7).
- The Act gives no right to compensation for individuals; penalties go to the Consolidated Fund of India (s. 34).
- The Board can accept voluntary undertakings (s. 32) and, after repeated penalties, the Government can order blocking of a fiduciary's service (s. 37).

## What MineDefender must build

- Show, before or with every consent request, a stand-alone plain-language notice with an itemised list of the data collected (connection metadata fields) and each specific purpose, plus links to withdraw consent, exercise rights and complain to the Board (s. 5(1); Rule 3).
- Offer the notice and consent request in English and in the Eighth Schedule languages the user selects (s. 5(3), s. 6(3)).
- Capture consent as a clear affirmative action per purpose, never bundled or conditional on unnecessary data, and store proof (who, when, which notice version) because the burden of proof is on the fiduciary (s. 6(1), s. 6(10)).
- Treat "sell my data" as its own specified purpose with its own consent, since consent is limited to the purpose stated and no other ground in section 7 fits a sale (s. 4, s. 6(1), s. 7).
- Make withdrawal as easy as giving consent and propagate it to every processor and data buyer so processing stops within a reasonable time (s. 6(4), s. 6(6)).
- Be ready to interoperate with registered Consent Managers as a channel for giving, reviewing and withdrawing consent (s. 6(7) to (9); Rule 4).
- Provide an access function returning a summary of the data, the processing activities, and the identities of every processor and recipient (including buyers) with a description of what was shared (s. 11(1)).
- Provide correction, completion, update and erasure functions (s. 12).
- Publish the request channel and required identifiers, and run a grievance system with a published response time of at most 90 days (Rule 14(1), (3); s. 13).
- Let a user nominate a person to act for her after death or incapacity (s. 14; Rule 14(4)).
- Encrypt or tokenise personal data, enforce access control, and keep access logs with monitoring and review (Rule 6(1)(a) to (c)).
- Keep backups for continuity (Rule 6(1)(d)).
- Retain security logs for one year (Rule 6(1)(e)).
- Retain personal data, associated traffic data and processing logs for at least one year from processing even after account deletion, then erase; design the deletion pipeline around this floor (Rule 8(3)).
- Erase data on consent withdrawal or when the purpose is served, subject to that floor and other laws, and make processors erase too (s. 8(7)).
- Build breach detection with two clocks: immediate notice to each affected user and the Board, and a detailed report to the Board within 72 hours of awareness (s. 8(6); Rule 7).
- Put a written contract with security-safeguard clauses in place with every processor (s. 8(2); Rule 6(1)(f)).
- Publish the contact details of a person who answers data questions (s. 8(9); Rule 9).
- Gate accounts by age 18: obtain verifiable parental consent for minors and disable tracking, behavioural monitoring and targeted advertising for them (s. 9; Rule 10).
- Keep a configurable country block-list for transfers and storage so a Government restriction notice can be applied quickly (s. 16(1); Rule 15).
- If ever designated a Significant Data Fiduciary: India-based DPO, independent auditor, annual DPIA and audit, algorithm due diligence, and in-India storage of any Government-specified data and its traffic data (s. 10(2); Rule 13).

## Open points and uncertainty

- The commencement notification for the Act (G.S.R. 843(E), 13 November 2025) was not saved: egazette.gov.in presents a TLS certificate chain that curl cannot verify, and I did not disable verification; MeitY's listing page returned HTTP 403. The section-by-section commencement list above therefore rests on secondary sources, although it matches Rule 1 of the saved Rules. A person can open https://egazette.gov.in and search Extraordinary Part II Section 3(i), 13 November 2025.
- A corrigendum to the Rules (reported as G.S.R. 892(E), 10 December 2025) is mentioned by secondary sources and was not obtained; the saved Rules are the text as first published.
- Law-firm reports from January to April 2026 say MeitY proposed shortening the 18-month period (to 12 months for some duties, and to 3 months for Rule 8(3)). I found no notified amendment; if one was notified, some duties may already be in force. Check before relying on 13 May 2027.
- Whether the day count runs from 13 November 2025 (gazette issue date) or 14 November 2025 (upload date) shifts each deadline by one day.
- The interaction between a user's erasure request and the one-year minimum retention in Rule 8(3) is settled in favour of retention only by the rule's illustration; later guidance may refine it.
- The Act is silent on a Data Principal selling her own data; the analysis above treats a sale as consent-based disclosure to another fiduciary.
- No access-request deadline is set; only the 90-day grievance ceiling exists.
