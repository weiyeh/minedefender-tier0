---
type: GovernmentAccessLaw
title: "Iran: government access to data"
description: "The Constitution forbids interception and covert investigation 'except as provided by law' and protects residence 'except in cases sanctioned by law'; the Computer Crimes Law is reported to make providers retain user and traffic data, and independent reports describe pervasive surveillance without warrants."
jurisdiction: "Iran"
code: ir
region: MENA
constitutional_home_protection: "limited (Constitution Art. 22)"
constitutional_communications_secrecy: "limited (Constitution Art. 25)"
home_search_authority: "unknown: Code of Criminal Procedure (2013, as amended) not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "unknown: Computer Crimes Law (2009) procedural chapter not read"
provider_metadata_authority: "unknown: Computer Crimes Law (2009) not read"
provider_subscriber_data_authority: "unknown: Computer Crimes Law (2009) not read"
hosted_service_in_scope: "likely: the Computer Crimes Law is reported to place duties on internet service providers; hosting providers are believed to be covered but the text was not read"
interception_authority: "unknown: Computer Crimes Law Art. 48 is reported to apply the telephone-interception rules to internet communications (ARTICLE 19); those rules were not read"
interception_capability_duty: "unknown"
data_retention_mandate: "yes: at least three months, internet service providers (2009 law, as reported by Freedom House 2024; text not read)"
intelligence_access_without_court: "yes: reported; authorities can intercept mobile data 'without a court ruling or warrant' and have unfettered access to national data centres (Freedom House 2024)"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom House, Freedom on the Net 2024, scores state surveillance 0 of 6 and says the online sphere is heavily monitored by the state"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Iran_1989?lang=en", "https://freedomhouse.org/country/iran/freedom-net/2024", "https://www.article19.org/data/files/medialibrary/2921/12-01-30-FINAL-iran-WEB%5B4%5D.pdf", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ir, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Iran: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ir_iran.md).

## Plain summary

Only Iran's Constitution could be read in the original today. It says that interception, the disclosure of communications and covert investigation are forbidden "except as provided by law", and that a person's residence is inviolate "except in cases sanctioned by law". The statutes that fill in those exceptions, the Code of Criminal Procedure and the Computer Crimes Law, could not be opened. Independent reports say the Computer Crimes Law makes providers keep users' data, that the state has direct access to the national data centres and mobile networks, and that surveillance happens without warrants. A hosted copy in Iran should be assumed to be accessible to the state. Sanctions law of other countries may also bar operating there.

## Constitutional protection of the home and of communications

Constitution of 1979 as amended in 1989 (English on Constitute, read).

- Art. 22: "The dignity, life, property, rights, residence, and occupation of the individual are inviolate, except in cases sanctioned by law."
- Art. 25: "The inspection of letters and the failure to deliver them, the recording and disclosure of telephone conversations, the disclosure of telegraphic and telex communications, censorship, or the wilful failure to transmit them, eaves-dropping, and all forms of covert investigation are forbidden, except as provided by law."
- Neither article requires a judge's order, and there is no data protection article. A non-binding Citizens' Rights Charter mentions online privacy (secondary: Freedom House).

## Search and seizure in the home

Governed by the Code of Criminal Procedure of 2013 as amended. The text was not read today (the English translation site refused access). Who authorises a home search, the standard and the exceptions are not stated here.

## Access to data held by a service provider

The Computer Crimes Law of 2009 has a chapter on the collection of electronic evidence. According to ARTICLE 19's 2012 legal analysis (read today), that chapter "contains provisions concerning the search and seizure of evidence" and "ISPs are required to keep records of Internet traffic data and personal information of Internet users". Who may order production or preservation, and for which categories of data, could not be confirmed from the text. Freedom House 2024 reports that legislation partly enacted since 2022 requires domestic and foreign online services to register with a supervisory board and to follow the regulator's rules, which could include handing over user data.

## Interception and real-time collection

ARTICLE 19 reports that Art. 48 of the Computer Crimes Law applies "the regulations in place for surveillance of telephone conversations" to internet communications, and that it did not have access to those regulations. Freedom House 2024, citing published investigations, reports that the communications regulator has systems able to intercept, store and analyse mobile users' data, including location, messages and usage records, "without a court ruling or warrant".

## Data retention duties

Freedom House 2024: "A 2009 law requires ISPs to retain user data for at least three months." The exact periods for traffic data, subscriber information and hosted content, and whether hosting providers are covered, were not verified against the text.

## Intelligence and national security access

Freedom House 2024 reports that authorities have "unfettered access" to national data centres, naming a mobile-user data warehouse and an interface for bulk collection of message records and IP data. Freedom House names the communications regulator and the cyber police among the bodies involved; the legal bases of the intelligence services were not read. No independent oversight body is known from the sources read.

## Secrecy, notice and transparency

Not established.

## Compelled decryption and assistance

Not established.

## Cross-border requests

Not a party to the Budapest Convention (secondary: Wikipedia). No CLOUD Act agreement (secondary). Art. 52 of the Computer Crimes Law is reported to task ministries with developing international cooperation against computer crime (ARTICLE 19).

## What MineDefender must build

- Recommendation, flagged: do not deploy a hosted instance in Iran. Reported mandatory retention conflicts with keeping nothing unless asked; reported direct state access to data centres and networks means we could not control or even observe disclosure; and the governing statutes could not be verified.
- Check sanctions and export-control rules that apply to the owner before offering any service to users in Iran.
- For Tier 1 customers nothing needs to be built, because we hold nothing. Documentation for them should not promise legal protection of the home beyond what Art. 22 says.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing are the Code of Criminal Procedure (home searches and interception), the procedural chapter of the Computer Crimes Law (production, preservation, retention periods, which providers), and the rules for the security services.

## Open points and uncertainty

- No statute was read; only the Constitution is primary. Every other statement is from Freedom House (2024) or ARTICLE 19 (2012) and is marked as reported.
- The ARTICLE 19 analysis is fourteen years old; amendments to the Computer Crimes Law and later legislation on online services were not checked.
- Retention periods I could not confirm online today are not stated beyond the Freedom House figure.
- This note is research, not legal advice.
