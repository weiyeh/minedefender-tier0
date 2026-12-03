---
type: GovernmentAccessLaw
title: "South Sudan: government access to data"
description: "Article 22 of the Transitional Constitution protects home and correspondence save in accordance with the law; reports describe sweeping National Security Service powers of surveillance, search and seizure and compelled hand-over of telecom user data."
jurisdiction: "South Sudan"
code: ss
region: Africa
constitutional_home_protection: "limited (Transitional Constitution 2011, Art. 22, 'save in accordance with the law')"
constitutional_communications_secrecy: "limited (Transitional Constitution 2011, Art. 22, 'save in accordance with the law')"
home_search_authority: "unknown: Code of Criminal Procedure Act 2008 not read"
home_search_warrantless_exceptions: "unknown (reported: National Security Service acts without warrants, per Human Rights Watch and US State Department)"
provider_content_authority: "unknown: no cybercrime, criminal procedure or communications text could be read"
provider_metadata_authority: "unknown: no cybercrime, criminal procedure or communications text could be read"
provider_subscriber_data_authority: "unknown: no cybercrime, criminal procedure or communications text could be read"
hosted_service_in_scope: "unclear: no provider definition could be read"
interception_authority: "unknown: National Security Service Act and communications law not read"
interception_capability_duty: "unknown: no primary text read"
data_retention_mandate: "unknown (no primary text read)"
intelligence_access_without_court: "yes: reported sweeping National Security Service powers of surveillance, search and seizure (US State Department 2023; Human Rights Watch 2024); statute not read"
gag_order: "unknown: no primary text read"
notice_to_person: "unknown (no primary text read)"
compelled_decryption: "unknown (no primary text read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: US State Department 2023 report says the NSS used surveillance tools and at times required telecommunications companies to hand over user data; Human Rights Watch (July 2024) reports the amended security law keeps warrantless arrest powers"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/South_Sudan_2013?lang=en", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/south-sudan/", "https://www.hrw.org/news/2024/07/04/south-sudan-damaging-security-law-revisions-adopted", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, ss, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# South Sudan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ss_south-sudan.md).

## Plain summary

South Sudan's Transitional Constitution says no one shall be subjected to interference with their private life, home or correspondence, save in accordance with the law. We could not read the criminal procedure, cybercrime or communications laws, so the formal rules for demanding a hosted copy are unknown. What is reported is that the National Security Service holds sweeping powers of surveillance, search and seizure and has at times required telecommunications companies to hand over user data. Parliament passed amendments to the security service law in July 2024 that, according to Human Rights Watch, keep the power to arrest without a warrant. A hosted instance should not be offered, and a customer keeping data at home should not assume that a warrant will be required in practice.

## Constitutional protection of the home and of communications

Transitional Constitution of 2011 as amended, Art. 22 (read in the Constitute Project text): "The privacy of all persons shall be inviolable; no person shall be subjected to interference with his or her private life, family, home or correspondence, save in accordance with the law." The text does not require a judicial order. The US State Department notes that apart from this provision "the law did not provide for the right to privacy" (secondary).

## Search and seizure in the home

No primary text was read. The Code of Criminal Procedure Act 2008 governs search warrants; who issues them and the exceptions are unverified. Human Rights Watch reports that the National Security Service arrests and detains people without warrants and that amendments passed on 3 July 2024 by 274 votes to 114 allow this to continue (secondary).

## Access to data held by a service provider

Not established from primary text. The US State Department reports that the National Security Service "utilized surveillance tools, at times requiring telecommunications companies to hand over user data that could be used to tap telephone numbers or make arrests" (secondary, 2023 report). We searched for a 2021 provisional order on cybercrimes and computer misuse and found no text; whether such an instrument is in force is unverified. Any law-enforcement exemption in the data protection law is described in the [privacy law note](../privacy_law/ss_south-sudan.md).

## Interception and real-time collection

Not established from primary text. See the reported practice above.

## Data retention duties

Not established. No retention rule was read, and none could be ruled out.

## Intelligence and national security access

The National Security Service Act (referred to by Human Rights Watch as the 2015 law) and its 2024 amendment were not read. The US State Department states that "the law gave the NSS sweeping powers outside the constitutional mandate of arrest, detention, surveillance, search, and seizure" (secondary). A web search summary reports conflicting accounts of whether the 2024 amendment was signed or became law by default: unverified. No independent oversight body was identified.

## Secrecy, notice and transparency

Not established. No rule on provider secrecy, on notice to the affected person or on transparency reporting was read.

## Compelled decryption and assistance

Not established. No rule on key disclosure or on licensing of encryption was read.

## Cross-border requests

South Sudan does not appear among the Parties, signatories or invited states on the Council of Europe Budapest Convention page (Internet Archive snapshot of 14 August 2026). No CLOUD Act agreement with the United States was found. Mutual legal assistance rules were not researched.

## What MineDefender must build

- Do not deploy a hosted (Tier 0) instance in South Sudan until local counsel has established the provider-access, interception, retention and licensing rules; they could not be confirmed (see Open points).
- Assume demands may come directly from the National Security Service rather than through a court; the intake must be able to record and escalate such a demand.
- If an instance were deployed: a legal-process intake that records who issued each demand, the stated legal basis and the signature, and escalates every demand to counsel.
- A preservation-hold function that freezes a named customer's data without deleting anything, consistent with the rule that we delete only on the customer's explicit request.
- A per-request audit record, transparency counters, customer notification by default and a delayed-notice queue for demands that state a secrecy requirement.
- Keep the hosted copy minimal and steer customers in South Sudan to Tier 1.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the Code of Criminal Procedure Act 2008, the National Security Service Act as amended in 2024, any cybercrime instrument and the communications law. The only confirmed points are Art. 22 of the Transitional Constitution and the reported practice of the National Security Service (US State Department; Human Rights Watch).

## Open points and uncertainty

- National Security Service Act and 2024 amendment: text not found; year of the Act (2014 or 2015) and status of the amendment unverified.
- Code of Criminal Procedure Act 2008; any cybercrime instrument; communications law: not found.
- One web search was used for South Sudan.
- This note is research, not legal advice.
