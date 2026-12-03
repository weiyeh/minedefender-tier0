---
type: GovernmentAccessLaw
title: "San Marino: government access to data"
description: "The Declaration of Citizens' Rights Art. 6 guarantees freedom of the domicile and secrecy of communications; interception needs a reasoned decree of a second judge, but the rules on home searches and on data held by a host were not established."
jurisdiction: "San Marino"
code: sm
region: Europe
constitutional_home_protection: "limited (Declaration of Citizens' Rights, Law No. 59 of 1974, Art. 6: 'freedom of the domicile'; restrictions by law in exceptional cases)"
constitutional_communications_secrecy: "yes (Declaration of Citizens' Rights Art. 6)"
home_search_authority: "unknown: Code of Criminal Procedure not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "unknown: Code of Criminal Procedure not read; interception of content needs judicial authorisation (Law No. 98 of 2009 Art. 4)"
provider_metadata_authority: "unknown"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: no provider definition was read"
interception_authority: "judge: Investigating Judge requests, a different judge (Judge of Interceptions) authorises by reasoned decree (Law No. 98 of 21 July 2009 Art. 4)"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "unknown: no intelligence statute was found"
gag_order: "unknown: interception must be carried out so that the suspect and third parties do not learn of it (Law No. 98 of 2009 Art. 5 para. 3)"
notice_to_person: "required-after (Law No. 98 of 2009: records are deposited and defence counsel notified; deposit may be delayed to the end of the secret investigation phase)"
compelled_decryption: "unknown"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported (not checked beyond the statutes)"
confidence: low
read_depth: mixed
sources: ["https://www.consigliograndeegenerale.sm/on-line/home/listituzione/funzione/documento17019164.html", "https://www.consigliograndeegenerale.sm/on-line/home/archivio-leggi-decreti-e-regolamenti/documento17024291.html", "https://codamail.com/articles/privacy-law-directory/international/iceland.html", "https://eucrim.eu/documentation/ratifications/second-additional-protocol-to-the-convention-on-cybercrime-on-enhanced-co-operation-and-disclosure-of-electronic-evidence/"]
saved_text: []
tags: [government-access, sm, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# San Marino: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/sm_san-marino.md).

This note is research, not legal advice. Two texts were read in Italian on the site of the parliament (Consiglio Grande e Generale) today: the Declaration of Citizens' Rights and Fundamental Principles of the San Marino Legal Order (Law No. 59 of 8 July 1974, consolidated text), which serves as the constitution, and Law No. 98 of 21 July 2009 on interceptions (original text; later amendments not checked). The Code of Criminal Procedure was not read. Translations are the author's own.

## Plain summary

San Marino's constitutional declaration guarantees the freedom of the home and the secrecy of communications in whatever way they take place, and lets the law limit them only in exceptional cases for serious reasons of public order and interest. Interception of communications needs the approval of a second, independent judge. We could not read the rules on searching a home or on obtaining stored data from a company, nor any rule on data retention. The position for both the hosted copy and the home is therefore largely unknown here.

## Constitutional protection of the home and of communications

Declaration Art. 6: the Republic guarantees "the freedoms of the person, of the domicile, of residence and expatriation ...". "The secrecy of communications is protected in whatever way they take place. The law may limit the exercise of these rights only in exceptional cases for serious reasons of public order and interest" (primary). The text does not require a judge's order.

## Search and seizure in the home

Not established. The Code of Criminal Procedure (dating from 1878, as amended) was not read.

## Access to data held by a service provider

Not established. No provision on production or seizure of stored data, and no definition of the providers concerned, was read.

## Interception and real-time collection

- Interception is allowed only in criminal proceedings for listed offences, including offences "committed by means of post or telephone or in any case of radio, computer or telematic technologies" (Law No. 98 of 2009 Art. 3 para. 1 no. 9).
- The Investigating Judge, where there is serious evidence of an offence and interception is "absolutely indispensable", requests authorisation by reasoned decree; "the authorisation is given by reasoned decree by the Deciding Judge other than the one competent to decide on the merits", who acts as Judge of Interceptions. Maximum three months, exceptionally extendable by three more (Art. 4 paras 1-3).
- Urgency: the Investigating Judge may order interception himself, must inform the Judge of Interceptions within 24 hours, who decides on validation within 48 hours; without validation the results are destroyed (Art. 4 para. 4).
(Primary.)

## Data retention duties

Not established.

## Intelligence and national security access

Not established. No intelligence-service statute was found.

## Secrecy, notice and transparency

Interception is carried out "with all precautions suitable to prevent the suspect and/or third parties from learning of it" (Art. 5 para. 3). Afterwards the records are deposited with the court registry and defence counsel are notified and may examine them; the Judge of Interceptions may allow the deposit to be delayed, no later than the close of the investigation phase conducted in temporary secrecy (articles following Art. 6; exact numbers not noted) (primary). No provider-specific secrecy rule was read.

## Compelled decryption and assistance

Not established. Art. 5 para. 2 mentions decryption of intercepted communications as a technical step, not a duty on anyone.

## Cross-border requests

- Budapest Convention: party (secondary: CodaMail directory citing the Council of Europe Treaty Office chart, July 2026). Second Additional Protocol: not listed as signed (secondary: eucrim).
- CLOUD Act: no agreement found.
- San Marino is neither an EU nor an EEA member; the e-Evidence Regulation does not apply.

## What MineDefender must build

- Intake check: accept only a reasoned decree of a San Marino judge until the Code of Criminal Procedure rules are confirmed.
- Audit record per request; a delayed-notice queue holding customer notification until counsel confirms it is permitted.
- Do not deploy a San Marino instance before local counsel confirms the search and seizure rules, any provider duties, and whether any data retention duty exists that would conflict with "we keep nothing unless you ask".
- Hold no customer keys.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the Code of Criminal Procedure provisions on home searches and on seizure or production of stored data, any electronic communications or retention law, and the rules on secrecy and notification outside interception.

## Open points and uncertainty

- Unverified: everything outside the two texts read; amendments to Law No. 98 of 2009 after 2009; the Law on information and communication rights mentioned in a search result.
- One WebSearch was used. The Venice Commission country page for San Marino was listed in results but not opened.
- Budapest status rests on secondary sources because the Council of Europe site returned 403.
