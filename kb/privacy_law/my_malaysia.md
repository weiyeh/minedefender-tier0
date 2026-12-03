---
type: PrivacyLaw
title: "Malaysia: Personal Data Protection Act 2010"
description: "Comprehensive for commercial transactions: Personal Data Protection Act 2010 (Act 709) in force since 15 November 2013, amended by Act A1727 in three stages during 2025, enforced by the Personal Data Protection Commissioner."
jurisdiction: "Malaysia"
code: my
region: Asia-Pacific
status: comprehensive
law_name: "Personal Data Protection Act 2010 (Act 709), as amended by the Personal Data Protection (Amendment) Act 2024 (Act A1727)"
in_force: "2013-11-15"
regulator: "Personal Data Protection Commissioner (Department of Personal Data Protection, JPDP)"
gdpr_relation: none
official_source: "https://www.pdp.gov.my/wp-content/uploads/2026/10/Akta-709-cetakan-semula-2026-BI.pdf"
saved_text: [docs/privacy_law/my/my_pdpa-2010-act-709-reprint-2026_en.pdf, docs/privacy_law/my/my_pdp-regulations-2013_ms-en.pdf, docs/privacy_law/my/my_pdp-data-breach-notification-circular-2025_ms.pdf]
read_depth: targeted
breach_notice_regulator: "as soon as practicable (s 12B(1)); within 72 hours under the Commissioner's breach circular 2025 para 4(4)-(5)"
breach_notice_individuals: "without unnecessary delay where the breach causes or is likely to cause significant harm (s 12B(2)); within 7 days after notifying the Commissioner (breach circular 2025 para 5(2))"
access_request_deadline: "21 days, extendable by 14 days with written notice (s 31(1)-(3))"
erasure_right: limited
portability_right: limited
consent_withdrawal: yes
child_consent_age: "18 (consent from parent or guardian below that age; PDP Regulations 2013 reg 3(3))"
dpo_required: "yes (s 12A)"
registration_required: "conditional (s 14: classes named by ministerial order)"
data_localization: "none: transfer permitted on listed conditions"
cross_border_rule: "destination has substantially similar law or equivalent protection, or consent, contract necessity, due diligence and other listed grounds (s 129(2)-(3))"
extraterritorial: yes
max_penalty: "fine up to RM1,000,000 or imprisonment up to 3 years or both for breach of the principles (s 5(2))"
tags: [privacy-law, my, asia-pacific, comprehensive]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Malaysia: Personal Data Protection Act 2010

Back to the [privacy law index](README.md).

This note is a working summary for engineers. It is not legal advice.

## Status and authoritative source

- Status: comprehensive, but limited to personal data "in respect of commercial transactions" (s 2(1)) and not binding on the Federal and State Governments (s 3(1)).
- Law: Personal Data Protection Act 2010 (Act 709). Royal Assent 2 June 2010, gazetted 10 June 2010 (reprint, page 2). In operation 15 November 2013 (gazette notice P.U. (B) 464 of 24 October 2013, viewed as a scanned image on pdp.gov.my; not saved).
- Amendment: Personal Data Protection (Amendment) Act 2024 (Act A1727). Per the reprint's front matter it came into operation on 1 January 2025 (amending ss 7, 11, 13, 14), 1 April 2025 (ss 2, 3, 4, 5, 8, 10, 12) and 1 June 2025 (ss 6, 9). It renamed "data user" to "data controller", added the data protection officer, breach notification and portability, made processors directly liable for security, and reworked the transfer rule.
- Text saved: the official English reprint "As at 15 September 2026" published by the Commissioner of Law Revision, downloaded from the regulator's site pdp.gov.my. Also saved: Personal Data Protection Regulations 2013 (P.U. (A) 335, bilingual; it still uses the old term "data user") and the Commissioner's 2025 circular on data breach notification (Malay only; read in Malay; the PDF is headed "Bilangan 2 Tahun 2025" although the pdp.gov.my page lists it as Circular No. 1/2025).
- Regulator: the Personal Data Protection Commissioner (ss 47 to 49).

## Who and what the law covers

- Applies to any person who processes, or controls or authorises the processing of, personal data in respect of commercial transactions (s 2(1)). "Commercial transactions" means any transaction of a commercial nature, contractual or not, including supply of goods or services, but excludes credit reporting agencies (s 4).
- Territorial reach: persons established in Malaysia, and persons not established in Malaysia who use equipment in Malaysia to process the data other than for transit (s 2(2)). A LocalDefender box in a Malaysian home is plausibly "equipment in Malaysia".
- A person caught by the equipment test "shall nominate ... a representative established in Malaysia" (s 2(3)).
- The Act does not apply to data processed outside Malaysia unless it is intended to be further processed in Malaysia (s 3(2)).
- Exempt: personal data processed by an individual only for personal, family or household affairs (s 45(1)).
- Data processors must themselves comply with the Security Principle (s 5(1A), s 9) and appoint a data protection officer (s 12A(2)).

## Lawful bases and consent

- General Principle: no processing of ordinary personal data without the data subject's consent (s 6(1)(a)), except where necessary for a contract with the data subject, pre-contract steps at their request, a non-contractual legal obligation, vital interests, administration of justice, or functions conferred by law (s 6(2)).
- Processing must be for a lawful purpose directly related to the controller's activity, necessary for that purpose, and "adequate but not excessive" (s 6(3)).
- Consent must be in a form that can be recorded and maintained, must be presented distinguishably if combined with other matters, and the burden of proving consent lies on the controller (Regulations 2013 reg 3(1), (2), (5)).
- Notice and Choice Principle: written notice of the data processed, purposes, source, access and correction rights, contact point, classes of third-party recipients, the means offered to limit processing, and whether supply is obligatory (s 7(1)); given when data is first requested or collected, and before any new use or disclosure to a third party (s 7(2)).
- The notice "shall be in the national and English languages" (s 7(3)).
- Disclosure Principle: no disclosure without consent for a purpose other than the one notified, or to a party outside the notified classes (s 8), subject to the exceptions in s 39.
- Withdrawal: by written notice; the controller must then cease processing; failure is an offence (s 38).

## Rights of the individual

- Access: the individual is entitled to be told whether their data is processed and, on a written request and payment of the prescribed fee, to receive a copy in intelligible form (s 30(1), (2)).
- Deadline: comply within 21 days of receipt; if unable, give written reasons before the 21 days end, comply as far as possible, and comply in full within a further 14 days (s 31).
- Correction: right to request correction of inaccurate, incomplete, misleading or out-of-date data (s 34, s 12).
- Right to prevent processing likely to cause damage or distress (s 42) and to stop direct marketing by written notice (s 43).
- Data portability: the data subject may ask, in writing by electronic means, for their data to be transmitted directly to another controller of their choice, "subject to technical feasibility and compatibility of the data format", within a period to be prescribed (s 43A).
- No standalone erasure right; deletion follows from the Retention Principle (s 10) and from withdrawal of consent (s 38).

## Security and breach notification

- Security Principle: controllers and processors must take practical steps against loss, misuse, modification, unauthorised or accidental access or disclosure, alteration or destruction, having regard to the nature of the data, storage location, built-in security of equipment, personnel reliability and secure transfer (s 9(1)).
- A processor must give sufficient guarantees on technical and organisational measures (s 9(2)).
- The controller must develop and implement a security policy meeting the Commissioner's security standard (Regulations 2013 reg 6).
- Breach to the regulator: where the controller has reason to believe a personal data breach occurred it must notify the Commissioner as soon as practicable in the form the Commissioner determines (s 12B(1)); failing to do so is an offence with a fine up to RM250,000 or up to 2 years' imprisonment (s 12B(3)).
- The Commissioner's breach circular requires the prescribed details within 72 hours of the breach, reasons for any delay, staged completion within 30 days, and a breach record kept for at least 2 years (Circular paras 4(4) to 4(7)). It deems a breach affecting more than 1,000 data subjects "significant scale" (Circular para 3(1)(e)).
- Breach to individuals: without unnecessary delay where the breach causes or is likely to cause significant harm (s 12B(2)); within 7 days after the notification to the Commissioner (Circular para 5(2)).

## Cross-border transfers and data localization

- No localization rule. A controller may transfer personal data outside Malaysia if the destination has a law substantially similar to the Act or ensures an adequate level of protection at least equivalent to it (s 129(2)). The former ministerial whitelist mechanism was deleted by Act A1727 (s 129(1) deleted).
- Otherwise transfer is allowed with the data subject's consent, where necessary for a contract with or in the interests of the data subject, for legal proceedings, where the controller "has taken all reasonable precautions and exercised all due diligence", or for vital interests (s 129(3)).
- Unlawful transfer is an offence: fine up to RM300,000 or up to 2 years' imprisonment (s 129(5)).
- The Commissioner has published a cross-border transfer guideline (2025); it was not saved because the download from pdp.gov.my did not complete.

## Retention and deletion

- Data must not be kept longer than necessary for the purpose, and the controller must take all reasonable steps to destroy or permanently delete data no longer required (s 10).
- Retention must follow the Commissioner's retention standard (Regulations 2013 reg 7).

## Governance duties (officer, registration, records, impact assessments)

- Data protection officer: every controller, and every processor acting for a controller, must appoint one or more; the controller must notify the Commissioner of the appointment (s 12A).
- Registration: only classes of controllers named by ministerial order must register (s 14); a registered class member must hold a certificate (ss 15, 16).
- Records: the controller must keep a record of any application, notice, request or other information relating to personal data processed (s 44), and a list of disclosures to third parties (Regulations 2013 reg 5).
- No statutory impact assessment duty was found in the Act; the regulator's site lists a Data Protection Impact Assessment Guideline, which was not read.
- Data Integrity Principle: reasonable steps to keep data accurate, complete, not misleading and up to date (s 11).

## Children and sensitive data

- Sensitive personal data means data on physical or mental health, political opinions, religious or similar beliefs, commission or alleged commission of an offence, and biometric data (s 4). It may be processed only with explicit consent or under the listed necessity grounds (s 40(1)).
- For a data subject under 18, consent comes from the parent, guardian or person with parental responsibility (Regulations 2013 reg 3(3); s 4 definition of "relevant person").

## Penalties and enforcement

- Breach of the Personal Data Protection Principles by a controller, or of the Security Principle by a processor: fine up to RM1,000,000 or imprisonment up to 3 years or both (s 5(2)).
- Failure to stop processing after withdrawal of consent: fine up to RM100,000 or up to 1 year (s 38(4)).
- Unlawful collecting, disclosing or selling of personal data is a separate offence (s 130).
- Officers of a body corporate can be personally liable (s 133).
- Enforcement is criminal (prosecution and compounding); the Commissioner can inspect, investigate and issue enforcement notices (ss 101 to 108).

## What MineDefender must build

- Capture consent in a recordable form, keep it distinguishable from other terms, and retain proof because the burden of proof is on the controller (s 6(1)(a); Regulations 2013 reg 3(1), (2), (5)).
- Present the privacy notice and all choice controls in both Bahasa Malaysia and English (s 7(3)).
- List in the notice the classes of third parties (for example data buyers) before any disclosure, and obtain fresh consent before disclosing to a class not listed (s 7(1)(e), s 8).
- Provide written withdrawal of consent that stops processing promptly (s 38(1), (2)).
- Answer access requests with an intelligible copy within 21 days, with a tracked 14-day extension path (s 30(2), s 31).
- Provide correction of inaccurate or outdated data (s 34).
- Build direct controller-to-controller export for portability requests in a compatible format, with a configurable deadline once the period is prescribed (s 43A).
- Honour direct-marketing opt-outs (s 43).
- Keep a log of every request, notice and application, and a list of disclosures to third parties (s 44; Regulations 2013 reg 5).
- Maintain a written security policy and technical controls covering storage location, equipment security, staff access and secure transfer (s 9(1); Regulations 2013 reg 6).
- As a processor for any other controller, apply the same security measures directly (s 5(1A), s 9(2)).
- Detect breaches and notify the Commissioner as soon as practicable and within 72 hours with the listed details; keep breach records for 2 years (s 12B(1); breach circular 2025 paras 4(4), 4(7)).
- Notify affected customers of significant-harm breaches within 7 days of notifying the Commissioner (s 12B(2); breach circular 2025 para 5(2)).
- Appoint a data protection officer and notify the Commissioner (s 12A(1), (3)).
- Nominate a representative established in Malaysia if the company is not established there but uses equipment in Malaysia (s 2(3)).
- Before moving Malaysian data to hosting abroad or to a foreign buyer, record the transfer basis: equivalent law, consent, contract necessity or documented due diligence (s 129(2), (3)).
- Delete or permanently destroy data when the purpose ends, on a schedule (s 10(2)).
- Obtain parental consent for any account holder under 18 (Regulations 2013 reg 3(3)).
- Obtain explicit consent before processing any sensitive data inferred from traffic, such as health or religious interest (s 40(1)(a)).
- Never sell personal data obtained without the controller's and subject's authority; unlawful selling is an offence (s 130).

## Open points and uncertainty

- The 72-hour and 7-day clocks come from the Commissioner's circular (read in Malay), not from the Act; the detailed English guideline on breach notification (a 31 MB PDF on pdp.gov.my) could not be downloaded in time and was not read.
- The period for completing a portability transmission is "as may be prescribed" (s 43A(3)); no regulation prescribing it was found or saved.
- Whether a home device owned by the customer counts as the company "using equipment in Malaysia" (s 2(2)(b)) is an interpretation, not settled text.
- Which classes must register depends on the ministerial order under s 14, which was not saved; whether an internet or data service falls in the "communications" class needs checking.
- The Regulations 2013 text predates the amendment; a consultation on amending them (Public Consultation Paper No. 4/2025) is listed on pdp.gov.my and its outcome is unknown.
- The Act's exemptions in ss 45 and 46 and refusal grounds in ss 32 and 36 were located but not read line by line.
