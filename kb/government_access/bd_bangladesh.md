---
type: GovernmentAccessLaw
title: "Bangladesh: government access to data"
description: "Art. 43 of the Constitution protects the home and correspondence subject to reasonable restrictions by law; the telecom and cyber laws that govern access to hosted data were rewritten in 2025 and 2026 and could not be read in primary text."
jurisdiction: "Bangladesh"
code: bd
region: Asia-Pacific
constitutional_home_protection: "yes (Art. 43(a), subject to reasonable restrictions imposed by law)"
constitutional_communications_secrecy: "yes (Art. 43(b), subject to reasonable restrictions imposed by law)"
home_search_authority: "unknown: Code of Criminal Procedure 1898 search provisions could not be read today"
home_search_warrantless_exceptions: "unknown (warrantless arrest for cyber terrorism reported under the 2025 cyber ordinance s. 35(1)(d), secondary)"
provider_content_authority: "unknown: Cyber Security Ordinance 2025 and its 2026 successor not read"
provider_metadata_authority: "unknown"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: the repealed Digital Security Act 2018 defined 'service provider' to include one who preserves or processes data for a user (UNODC fiche); the current definition was not read"
interception_authority: "unknown: executive without court order under the 2010 amendments to the Telecommunication Regulation Act 2001 (Freedom House); a December 2025 amending ordinance is reported to require quasi-judicial approval (news reports, not opened in full)"
interception_capability_duty: "yes: telecom licensees, with the Commission as the authority for lawful interception technical compliance (Telecommunication Regulation Act 2001, s. 31 clause as amended, read in Bengali)"
data_retention_mandate: "unknown (Freedom House: government may ask telecom providers to retain any user's data for an unspecified time)"
intelligence_access_without_court: "unknown: yes under the pre-2025 law as reported by Freedom House; current position not confirmed"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: extensive acquisition of interception and spyware tools by security agencies and leaked phone calls (Freedom House, Freedom on the Net 2024, C5)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Bangladesh_2018?lang=en", "http://bdlaws.minlaw.gov.bd/act-print-857.html", "https://sherloc.unodc.org/cld/uploads/pdf/El%20Evidence%20Hub/SOUTH_ASIA/eEvidence_Country_Fiche_BANGLADESH.pdf", "https://freedomhouse.org/country/bangladesh/freedom-net/2024", "https://www.thedailystar.net/law-our-rights/news/cyber-security-laws-bangladesh-ties-bind-our-past-and-present-3914171", "https://www.justice.gov/criminal/cloud-act-resources", "https://web.archive.org/web/2024id_/https://www.coe.int/en/web/octopus/-/bangladesh"]
saved_text: []
tags: [government-access, bd, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Bangladesh: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/bd_bangladesh.md).

This note is a working summary for engineering and drafting, not legal advice. Its confidence is low: only the Constitution was read in full.

## Plain summary

Bangladesh's Constitution gives every citizen the right to be secure in the home against entry, search and seizure and to privacy of correspondence, but allows any reasonable restriction imposed by law for state security, public order, morality or health. For years the telecommunications law let the government intercept communications without a court order. The interim government replaced the cyber security law in May 2025 and approved a telecommunications amendment in December 2025 that is reported to tighten interception, and Parliament legislated again in 2026. None of these current texts could be read today, so this note cannot say reliably who may compel the hosted copy. Until counsel confirms the current law, assume the executive can obtain hosted data without a judge.

## Constitutional protection of the home and of communications

Art. 43 (read in the Constitute Project text): "Every citizen shall have the right, subject to any reasonable restrictions imposed by law in the interests of the security of the State, public order, public morality or public health (a) to be secured in his home against entry, search and seizure; and (b) to the privacy of his correspondence and other means of communication." The right is given to citizens, and the article does not require a judge's order.

## Search and seizure in the home

The Code of Criminal Procedure 1898 governs searches. The official legislation site delivered only the opening sections today, so the search warrant and police search provisions were not read (unverified). A Daily Star legal commentary reports that the Cyber Security Act 2023 s. 42 allowed search, seizure and arrest without warrant and that the 2025 ordinance keeps, in s. 35(1)(d), warrantless arrest for cyber terrorism threats to national security, subject to post-arrest judicial review (secondary).

## Access to data held by a service provider

Not established. The UNODC electronic evidence fiche describes the repealed Digital Security Act 2018: its "service provider" definition covered any person who enables users to communicate and any entity that "preserves or process data in favour of the service user", and s. 44 let the head of the Digital Security Agency order data preserved for 90 days, extendable to 180 by the Cyber Tribunal. The fiche states that the law does not define subscriber, traffic or content data. Whether the Cyber Security Ordinance 2025 or the Act reported to have replaced it in 2026 keeps these rules was not confirmed.

## Interception and real-time collection

Freedom House reports that under 2010 amendments to the Bangladesh Telecommunication Regulation Act 2001 the government may "intercept electronic voice or data communications from any individual or institution without a court order" and authorise intelligence and security agencies to do so, and that providers must assist. News reports found by search say the Bangladesh Telecommunication (Amendment) Ordinance 2025, approved on 24 December 2025, abolishes the National Telecommunication Monitoring Centre, limits interception to defined purposes and requires quasi-judicial approval with parliamentary reporting; those pages could not be opened and the text was not read. The partial Bengali text of the 2001 Act that was retrieved shows an added function of the Commission as the sole authority ensuring licensees' lawful interception technical compliance, which is consistent with a recent amendment.

## Data retention duties

Freedom House reports that the 2001 Act "empowers the government to request that telecommunications providers retain the data of any user for an unspecified amount of time". No retention rule for hosting services was found. Current position unverified.

## Intelligence and national security access

Under the pre-2025 law the executive authorised interception without a court (Freedom House). Whether the reported 2025 and 2026 reforms now require independent approval is unverified.

## Secrecy, notice and transparency

The UNODC fiche states that notification of data subjects "does not seem to be provided by the law". No gag or transparency rule was established.

## Compelled decryption and assistance

Not established. Freedom House reports that service providers "are required to aid the government in monitoring the communications of their users".

## Cross-border requests

The Council of Europe Octopus country page (2024 Internet Archive copy) gives the Budapest Convention status as: NA (not a party). Bangladesh "is not part of the Budapest Convention" (UNODC fiche). The US Department of Justice page lists no CLOUD Act agreement. Foreign requests go through the central authority under the Mutual Legal Assistance in Criminal Matters Act 2012 (UNODC fiche).

## What MineDefender must build

- Before any deployment, obtain from local counsel the current text of the telecommunications law as amended in 2025 and 2026 and of the cyber security law in force; this note cannot specify who must sign a valid demand.
- A generic intake record capturing the issuing authority, signatory, legal basis cited and scope, so the validity rule can be configured once known.
- A per-request audit record and a delayed-notice queue, since it is unknown whether notifying the customer is permitted.
- Transparency counters kept internally.
- No customer keys held by us, and a minimal hosted copy, because the reach of assistance duties is unknown.
- Check whether the service needs a licence or registration under the telecommunications law, which is reported to be widening to online services (Freedom House on the 2024 draft).

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the current interception and data access provisions of the Bangladesh Telecommunication Regulation Act 2001 as amended in 2025 and 2026; the search, seizure, preservation and disclosure provisions of the cyber security law now in force; and the search provisions of the Code of Criminal Procedure 1898.

## Open points and uncertainty

- Everything except Art. 43 is unverified against primary text.
- The official legislation site was too slow to deliver full texts; the 2001 Act page was cut off before the interception sections.
- Names, dates and section numbers of the 2026 cyber law and its amendment differ between reports.
- The data protection law's national security exemption is recorded in the privacy law note and was not re-read.
