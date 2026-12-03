---
type: GovernmentAccessLaw
title: "Haiti: government access to data"
description: "The Constitution allows house searches only as prescribed by law and limits the privacy of communications only by a well-founded judicial ruling; the procedural law in force could not be read and new criminal codes are pending."
jurisdiction: "Haiti"
code: ht
region: Americas
constitutional_home_protection: "limited (Constitution art. 43: only 'under the terms of the law and in the manner prescribed by it'; no judge named)"
constitutional_communications_secrecy: "yes (Constitution art. 49: limited only by 'a well-founded judicial ruling')"
home_search_authority: "unknown: Code d'instruction criminelle not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "judge: Constitution art. 49 (judicial ruling); no implementing statute was read"
provider_metadata_authority: "unknown"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: no statute on provider disclosure was found"
interception_authority: "judge: Constitution art. 49; no interception statute was read"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Haiti_2012?lang=en", "https://lenouvelliste.com/en/article/260079/urgent-call-to-educate-stakeholders-on-new-penal-and-criminal-procedure-codes-before-they-take-effect", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, ht, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Haiti: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ht_haiti.md).

## Plain summary

Haiti's Constitution says that a house search or seizure of papers may take place only as the law prescribes, and that the privacy of correspondence and other communications may be limited only by a well-founded judicial ruling. Beyond that we could not establish the law. The criminal procedure code in force dates from the nineteenth century and could not be read today; a new Penal Code and Code of Criminal Procedure have been adopted but their entry into force has been postponed more than once. We found no statute on interception, on data held by providers, on data retention or on cybercrime. The biggest caveat is that the ordinary functioning of courts and police in Haiti is itself in doubt, which we did not research in a named source today.

## Constitutional protection of the home and of communications

Constitution of 1987 as amended to 2012 (English text on Constitute, read today). Art. 43: "No house search or seizure of papers may take place except under the terms of the law and in the manner prescribed by it." Art. 49: "Freedom and privacy of correspondence and any other forms of communication are inviolable. They may be limited only by a well-founded judicial ruling, according to the guarantees by law." No article on personal data was found. Art. 43 leaves the authorising officer to statute; art. 49 requires a judicial ruling.

## Search and seizure in the home

Not established. The Code d'instruction criminelle could not be opened (the Organization of American States copy returned an error today). Who may order a house search, and the exceptions, are unverified.

Pending change: Le Nouvelliste reported on 19 September 2025 that "the new Penal Code and the Code of Criminal Procedure will enter into force on December 24, 2025". Search-result summaries indicate a later postponement and a January 2027 date reported by UNDP in July 2026; those pages could not be opened, so the current date is unverified.

## Access to data held by a service provider

Not established. No statute on production, preservation or disclosure of stored content, traffic data or subscriber data was found. Under art. 49 of the Constitution a limit on the privacy of communications needs a judicial ruling.

## Interception and real-time collection

Not established beyond art. 49 of the Constitution.

## Data retention duties

Not established.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

Not established.

## Compelled decryption and assistance

Not established.

## Cross-border requests

Haiti does not appear on the Council of Europe list of Parties, signatories or invited states to the Budapest Convention (archived list of 14 August 2026). No CLOUD Act agreement was found.

## What MineDefender must build

- Do not deploy a Tier 0 instance in Haiti until counsel has established the procedural law in force and the status of the new codes; nothing found today lets us describe the process a customer could rely on.
- If an instance were deployed: an intake check requiring a well-founded judicial ruling before disclosing anything touching communications (Constitution art. 49), a per-request audit record, and customer notification unless forbidden.
- No retention, interception-capability, key-disclosure or registration duty was found, but none could be ruled out.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the criminal procedure rules in force on house searches and seizures; the text and commencement date of the new Code of Criminal Procedure; any law on interception, provider disclosure, data retention or cybercrime; a reliable account of how courts and police operate in practice.

## Open points and uncertainty

- Only the Constitution was read in primary text, in an English translation of the 2012 consolidated version. Its present status under the transitional arrangements was not researched.
- Unverified: everything at statute level; the dates of promulgation and entry into force of the new codes; practice. "none-reported" in the frontmatter means no practice source was opened, not that practice matches the law.
