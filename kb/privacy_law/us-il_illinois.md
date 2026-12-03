---
type: PrivacyLaw
title: "Illinois (US): Biometric Information Privacy Act and Personal Information Protection Act (no comprehensive law)"
description: "No comprehensive consumer privacy law; BIPA (740 ILCS 14) regulates biometrics with a private right of action and PIPA (815 ILCS 530) sets breach notification and security duties; enforced by private plaintiffs and the Attorney General."
jurisdiction: "Illinois (United States)"
code: us-il
region: Americas
status: sectoral
law_name: "Biometric Information Privacy Act, 740 ILCS 14; Personal Information Protection Act, 815 ILCS 530"
in_force: "2008-10-03 (BIPA); 2006-01-01 (PIPA); dates from memory"
regulator: "Illinois Attorney General (PIPA); private plaintiffs (BIPA)"
gdpr_relation: none
official_source: "https://www.ilga.gov/Legislation/ILCS/Articles?ActID=3004&ChapterID=57"
saved_text: [docs/privacy_law/us-il/us-il_bipa-740ilcs14_en.html, docs/privacy_law/us-il/us-il_pipa-815ilcs530_en.html]
read_depth: targeted
breach_notice_regulator: "Attorney General if more than 500 Illinois residents, no later than the notice to consumers (815 ILCS 530/10)"
breach_notice_individuals: "most expedient time possible and without unreasonable delay (815 ILCS 530/10)"
access_request_deadline: "none (no access right)"
erasure_right: no
portability_right: no
consent_withdrawal: no
child_consent_age: "not specified"
dpo_required: "no (no provision in the act)"
registration_required: "no (no provision)"
data_localization: "none: no localization provision in the act"
cross_border_rule: "none: the act does not restrict transfers out of the state or the United States"
extraterritorial: yes
max_penalty: "BIPA: USD 1,000 per negligent and USD 5,000 per intentional or reckless violation, or actual damages (740 ILCS 14/20); PIPA: Consumer Fraud Act remedies (815 ILCS 530/20)"
tags: [privacy-law, us-il, americas, sectoral]
generated: { by: claude-fable-5-2, at: 2026-11-18 }
verified_on: 2026-11-18
---

# Illinois (US): Biometric Information Privacy Act and Personal Information Protection Act (no comprehensive law)

Back to the [privacy law index](README.md). Federal law and the overall United States picture are in the [United States note](us_united-states.md); all states are listed in the [state coverage table](us-states_coverage.md). This note is a research summary, not legal advice.

## Status and authoritative source

- Status: sectoral. Illinois has no comprehensive consumer privacy law; the 2025 and 2026 trackers consulted list none.
- Biometric Information Privacy Act, 740 ILCS 14/1 to 14/99. The saved text shows the 2024 amendments: 'written release' now includes an 'electronic signature' (14/10), and repeated collection or disclosure of the same biometric from the same person counts as one violation for damages (14/20(b), (c)).
- Personal Information Protection Act, 815 ILCS 530/1 to 530/900.
- Authoritative source: Illinois General Assembly, Illinois Compiled Statutes, https://www.ilga.gov/Legislation/ILCS/Articles?ActID=3004&ChapterID=57 and https://www.ilga.gov/Legislation/ILCS/Articles?ActID=2702&ChapterID=67 . Both copies were saved from Internet Archive raw captures of those official URLs (2026-11-15 and 2026-11-14) because the official host could not be reached from this network; marked `source_kind: mirror`.
- Read depth: targeted (BIPA sections 10, 15, 20; PIPA sections 10 and 40 by keyword).

## Who and what the law covers

- BIPA applies to any 'private entity' in possession of biometric identifiers (retina or iris scan, fingerprint, voiceprint, hand or face geometry) or biometric information; no size threshold (740 ILCS 14/10, 14/15).
- Network connection metadata is not a biometric identifier. BIPA matters to MineDefender only if a product feature uses fingerprint, face or voice recognition (for example app unlock handled by MineDefender's own code, or voice control).
- PIPA applies to any 'data collector' that owns or licenses personal information of Illinois residents (815 ILCS 530/5, 530/10); minedefender is a small company and is covered from the first Illinois customer.

## Lawful bases and consent

- BIPA: before collecting a biometric the entity must inform the person in writing of the collection, purpose and retention period and receive a written release (740 ILCS 14/15(b)).
- BIPA: no private entity 'may sell, lease, trade, or otherwise profit from a person's or a customer's biometric identifier or biometric information' (740 ILCS 14/15(c)); consent does not lift this ban.

## Rights of the individual

- Neither act gives access, correction, deletion or portability rights.

## Security and breach notification

- PIPA: a data collector must notify Illinois residents of a breach 'in the most expedient time possible and without unreasonable delay' (815 ILCS 530/10).
- PIPA: where more than 500 Illinois residents are notified, the Attorney General must be told no later than the consumers (815 ILCS 530/10).
- PIPA: reasonable security measures (815 ILCS 530/45) and proper disposal of materials containing personal information (815 ILCS 530/40).
- BIPA: biometrics must be stored and protected with reasonable care, at least as well as other confidential data (740 ILCS 14/15(e)).

## Cross-border transfers and data localization

- No transfer restriction or data localization rule was found in the saved texts.

## Retention and deletion

- BIPA: a public written policy with a retention schedule and destruction guidelines; destruction when the purpose is satisfied or within 3 years of the last interaction, whichever is first (740 ILCS 14/15(a)).
- PIPA: disposal rules (815 ILCS 530/40).

## Governance duties (officer, registration, records, impact assessments)

- BIPA requires the written public retention policy (740 ILCS 14/15(a)). No officer, registration or assessment duties.

## Children and sensitive data

- No child-specific rule in either act. Biometrics are the protected category.

## Penalties and enforcement

- BIPA: any aggrieved person may sue for liquidated damages of USD 1,000 (negligent) or USD 5,000 (intentional or reckless) or actual damages, plus attorney fees (740 ILCS 14/20).
- PIPA: a violation is an unlawful practice under the Consumer Fraud and Deceptive Business Practices Act (815 ILCS 530/20); improper disposal carries a civil penalty of up to USD 100 per individual (815 ILCS 530/40).

## What MineDefender must build

- A product rule: no MineDefender-controlled collection of fingerprints, face geometry or voiceprints; rely on the device operating system's biometric unlock, where the template never reaches MineDefender (740 ILCS 14/15).
- A block on including any biometric data in the data marketplace (740 ILCS 14/15(c)).
- Breach detection and a notification procedure for Illinois residents, with Attorney General notice above 500 residents (815 ILCS 530/10).
- Documented reasonable security measures and secure disposal of retired LocalDefender boxes and storage media (815 ILCS 530/45, 530/40).
- A security clause in every contract under which Illinois residents' personal information is disclosed to a buyer or processor (815 ILCS 530/45(b)).

## Open points and uncertainty

- Enactment dates are from memory.
- The definition of 'personal information' in PIPA (815 ILCS 530/5) was not read; it decides whether a breach of connection metadata alone triggers notice.
- Illinois bills for a comprehensive law were pending in earlier sessions; their 2026 status was not checked.
