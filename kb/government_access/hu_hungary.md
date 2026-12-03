---
type: GovernmentAccessLaw
title: "Hungary: government access to data"
description: "The Fundamental Law protects home and communications in general terms; a home search or a data request to a hosting provider can be ordered by the police investigating authority without a judge, and national security surveillance can be permitted by the Minister of Justice."
jurisdiction: "Hungary"
code: hu
region: Europe
constitutional_home_protection: "limited (Fundamental Law Art. VI(1): right to respect for the home; no warrant requirement in the text)"
constitutional_communications_secrecy: "limited (Fundamental Law Art. VI(1) communications; Art. VI(2) personal data; no judicial-order requirement in the text)"
home_search_authority: "mixed: Code of Criminal Procedure (Act XC of 2017) s. 303(1) (court, prosecution service or investigating authority); a court only for notary and law offices (s. 303(2))"
home_search_warrantless_exceptions: "no judge is required for an ordinary home; where a court decision is required, urgency allows a search with ex-post court permission (s. 303(3))"
provider_content_authority: "mixed: Code of Criminal Procedure ss. 261(1), 309(1), 315 (court, prosecution service or investigating authority)"
provider_metadata_authority: "mixed: s. 261(1) for a host (investigating authority alone); prosecutor's permission needed for requests to electronic communications service providers (s. 262(1)(c))"
provider_subscriber_data_authority: "police: s. 262(4)(a) (identity data of a contracting party, without the prosecutor's permission); s. 261(1) for other organisations"
hosted_service_in_scope: "yes: s. 261(1) covers 'any organ, legal person, or other organisation'; s. 316 covers any possessor, processor or controller of electronic data"
interception_authority: "mixed: judge for criminal cases (ss. 231, 236; prosecutor for up to 120 hours in urgency, s. 238); judge or Minister of Justice for national security (Act CXXV of 1995 s. 58(1)-(2))"
interception_capability_duty: "yes: electronic communications service providers must cooperate and not make covert collection impossible (Act C of 2003 s. 92(1)); application providers offering encrypted user-to-user communication must hand over content on request (Act CVIII of 2001 s. 3/B)"
data_retention_mandate: "yes: one year (six months for unsuccessful calls), electronic communications networks and services (Act C of 2003 s. 159/A(1), (3)); one year of metadata for application providers of encrypted communication (Act CVIII of 2001 s. 13/B(1))"
intelligence_access_without_court: "yes: the Minister of Justice permits secret information gathering for tasks outside s. 58(1) (Act CXXV of 1995 s. 58(2)); held insufficient by the ECtHR in Szabo and Vissy v. Hungary (2016)"
gag_order: "yes: Code of Criminal Procedure s. 264(7)-(8) (on instruction; includes answering the customer's own data access request without revealing the transfer); fine under s. 265(1)"
notice_to_person: "required-after (s. 251(1), covert means only, and only if the person was not made a suspect; none for data requests; none for national security, Act CXXV of 1995 s. 58(6))"
compelled_decryption: "both (s. 264(3): requested organisation must restore encrypted data or render it accessible; s. 312(1)-(2): possessor must make electronic data accessible, fine, not the suspect; Act CVIII of 2001 s. 3/B)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Pegasus spyware used against journalists (Media Defence, Hungarian Civil Liberties Union); Freedom House Freedom on the Net 2025 scores surveillance 2 of 6"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Hungary_2016?lang=en", "https://njt.jog.gov.hu/jogszabaly/en/2017-90-00-00", "https://njt.jog.gov.hu/jogszabaly/2017-90-00-00", "https://njt.jog.gov.hu/jogszabaly/en/1995-125-00-00", "https://njt.jog.gov.hu/jogszabaly/2001-108-00-00", "https://net.jogtar.hu/jogszabaly?docid=a0300100.tv", "https://njt.jog.gov.hu/jogszabaly/2025-118-00-00", "https://hudoc.echr.coe.int/app/conversion/docx/html/body?library=ECHR&id=001-160020", "https://freedomhouse.org/country/hungary/freedom-net/2025", "https://www.mediadefence.org/news/spotlight-on-hungary-fighting-back-against-pegasus/"]
saved_text: []
tags: [government-access, hu, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Hungary: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/hu_hungary.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Hungary.

## Plain summary

In Hungary the written law does not require a judge for a search of an ordinary home: a court, a prosecutor or the investigating authority (the police) can order it. If your records sit on our servers in Hungary, the same authorities can request them from us, we must comply free of charge, and if the data are encrypted in a way we can undo we must undo it. They can instruct us to keep the request secret from you, even if you ask us what we did with your data. Wiretaps in criminal cases need a judge, but national security surveillance can be permitted by the Minister of Justice instead of a judge, which the European Court of Human Rights found inadequate. The biggest caveat is that Hungary offers the weakest procedural protection of the three countries in this batch, for the home as well as for the hosted copy.

## Constitutional protection of the home and of communications

Fundamental Law, English text of the 2016 consolidation read today (later amendments not checked):

- Art. VI(1): "Everyone shall have the right to have his or her private and family life, home, communications and good reputation respected."
- Art. VI(2)-(3): right to protection of personal data, supervised by an independent authority.

The text contains no requirement of a judicial warrant for a search or for interception.

## Search and seizure in the home

Code of Criminal Procedure (Act XC of 2017), official English translation "as in force on 28 October 2025", read today:

- s. 302(1)-(2): a search covers a home and "may also include searching an information system or a data-storage medium"; it may be ordered if it is reasonable to assume it leads to a perpetrator, traces, evidence or the examination of an information system.
- s. 303(1): "A search may be ordered by the court, prosecution service, or investigating authority." Only searches of notary and law offices are reserved to a court (s. 303(2)), with ex-post permission in urgency (s. 303(3)).
- s. 304: the decision states the purpose and supporting facts. s. 305(1): generally in the presence of the owner, possessor or user.
- s. 309(1): seizure is ordered by the same three authorities. s. 315(1): electronic data are seized by copying, moving, imaging the whole system or taking the device.
- s. 312(1)-(2): the possessor or processor must "make accessible the electronic data sought"; a disciplinary fine may follow refusal, except for a defendant or suspect and persons who may refuse testimony.
- Secret search and secret surveillance of an information system need a judge (s. 231(a)-(b)).

## Access to data held by a service provider

- **Data request** (s. 261(1), (3)): the court, the prosecution service and the investigating authority may request "any organ, legal person, or other organisation" to transfer data, electronic data or documents in its possession. Compliance is free of charge and within the time limit (s. 264(1)-(2)); a disciplinary fine may be imposed (s. 265(1)).
- **Prosecutor's permission** is needed when the investigating authority requests data from an electronic communications service provider, a postal provider, or holders of bank or health data (s. 262(1)); not for the identity data of a contracting party (s. 262(4)(a)); in urgency the request may precede the permission (s. 262(3)). The Hungarian text in force today confirms s. 262(1).
- **Preservation order** (s. 316(1)-(4)): by court, prosecution or investigating authority, addressed to the "possessor, processor, or controller" of electronic data, who must keep them unaltered and secure.
- Tier 0 is an "organisation" and a possessor of electronic data, so ss. 261, 309, 315 and 316 reach it. It is not an electronic communications service provider, so even the prosecutor's-permission safeguard of s. 262(1)(c) does not apply to it.

## Interception and real-time collection

Interception of communications and secret surveillance of an information system are covert means "subject to permission of a judge" (s. 231), for intentional offences punishable by five years or more and listed three-year offences (s. 234), on the prosecution's motion (s. 236(1)); in urgency the prosecution may order them for up to 120 hours pending the court's decision (s. 238(1)-(2)). Electronic communications service providers must cooperate with the authorised bodies and operate so as not to exclude covert collection (Act C of 2003 s. 92(1), read in Hungarian on the private database net.jogtar.hu, text in force 1 October to 19 November 2026).

## Data retention duties

- Act C of 2003 s. 159/A(1), (3): operators of electronic communications networks and services retain subscriber and traffic data for one year, and data on unsuccessful calls for six months (same source). No ruling striking it down was found; none was searched for specifically.
- Act CVIII of 2001 on electronic commerce services (read in Hungarian on the official database): an application provider whose service gives users encrypted communication with each other must retain the related metadata for one year (s. 13/B(1)) and hand over content and metadata to bodies entitled to externally permitted secret information gathering (ss. 3/B, 13/B(2)).
- Tier 0 stores a customer's records and offers no communication between users, so on our reading neither duty applies. Adding any user-to-user messaging or sharing feature to a Hungarian instance could bring it under ss. 3/B and 13/B.

## Intelligence and national security access

Act CXXV of 1995 on national security services (official English translation as in force on 1 January 2022): with "external permission" the services may secretly search a home, intercept communications and "secretly gain knowledge of data processed in an information system" (s. 56). Permission comes from a designated judge of the Budapest-Capital Regional Court for listed tasks, and otherwise from "the Minister responsible for justice" (s. 58(1)-(2)); 90 days, renewable; no appeal (s. 58(3)-(4)). Parliamentary monitoring is by the Committee on National Security, chaired by an opposition member (s. 14(1)). In Szabo and Vissy v. Hungary (application 37138/14, 12 January 2016, read) the European Court of Human Rights held that "supervision by a politically responsible member of the executive, such as the Minister of Justice, does not provide the necessary guarantees" (para. 75 and following). The text read does not show that the ministerial permission has since been replaced.

## Secrecy, notice and transparency

- On instruction, the requested organisation "may not provide any information to any other person" about a data request, and must answer the person's own data-access request without revealing the transfer; this lasts until the investigation is completed (s. 264(7)-(8)).
- A person named in a judge's permission for covert means is informed afterwards only if not made a suspect, and gets no other detail (s. 251(1)-(2)). The permitting judge or minister in national security cases "shall not inform the persons concerned" (Act CXXV of 1995 s. 58(6)).
- No notice duty for data requests and no rule on transparency reports was found.

## Compelled decryption and assistance

s. 264(3): "If the data has been encrypted or otherwise rendered inaccessible, it shall be restored by the organ requested to provide data into its original condition, or it shall be rendered accessible" (confirmed in the current Hungarian text). This binds a provider that holds the key. With s. 312 and Act CVIII of 2001 s. 3/B, Hungary has the most explicit decryption duties in this batch. No licensing of encryption was found.

## Cross-border requests

Hungary is bound by the e-Evidence Regulation and the European Investigation Order; see [the European Union note](eu_european-union.md). Act CXVIII of 2025 (preamble read on the official database) states that it creates the framework for applying Regulation (EU) 2023/1543 and amends related laws to implement the Second Additional Protocol to the Convention on Cybercrime. No CLOUD Act agreement was found.

## What MineDefender must build

- Decide first whether to deploy an instance in Hungary at all: police can request the hosted copy without a judge or prosecutor (s. 261(1)) and can impose secrecy that extends to misleading-by-omission answers to the customer (s. 264(7)).
- If deployed: hold no decryption key. s. 264(3) obliges us to decrypt what we can decrypt; customer-held keys mean we can only hand over ciphertext.
- An intake check that the request names its legal conditions, purpose, data scope and time limit, as s. 261(5) requires.
- A secrecy flag set only when the request expressly instructs it (s. 264(7)), with a delayed-notice queue released when the authority notifies the lifting (s. 264(8)); customer notification by default otherwise.
- A preservation function for s. 316 orders, with separate secure storage and no deletion.
- A per-request audit record and transparency counters.
- No user-to-user communication feature in a Hungarian instance, to stay outside the one-year metadata retention and hand-over duties of Act CVIII of 2001 ss. 3/B and 13/B; no retention duty otherwise applies to a host (Act C of 2003 s. 159/A).
- A designated establishment under the Hungarian e-evidence rules of Act CXVIII of 2025.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Hungary.** If you use the hosted copy, a Hungarian court, prosecutor or police investigating authority can request your stored connection records and account details from us for a criminal case. This generally does not need a judge. They can order us to preserve your records, and they can instruct us not to tell you, in which case we are also not allowed to reveal it when you ask what happened to your data. If we were able to decrypt your records we would have to; we design the service so that we cannot. National security services can act under a permission from a judge or, in some cases, from the Minister of Justice. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Hungary.** If you use LocalDefender, your records are on the box in your home and we hold no copy. Hungarian law lets a court, a prosecutor or the investigating authority order a search of a home, so a judge is generally not required. A search may include computers and storage devices, and a person who is not a suspect can be fined for refusing to make the data accessible.

## Open points and uncertainty

- The English Code of Criminal Procedure is dated 28 October 2025; the official Hungarian page loaded only up to s. 273, so ss. 302-316 were not checked against today's text. Act CXVIII of 2025 may have amended them.
- The National Security Services Act was read as in force on 1 January 2022; later changes to ss. 56-58 are unverified.
- Unverified: the operative articles of Act CXVIII of 2025 and which body registers designated establishments; whether Hungary has ratified the Second Additional Protocol (a Council of Europe news title seen by a colleague says 5 February 2026); the Council of Europe table could not be opened (HTTP 403).
- Unverified: any Constitutional Court or EU-law challenge to Act C of 2003 s. 159/A; the Police Act's own secret information gathering rules; amendments to Fundamental Law Art. VI after 2016.
- Act C of 2003 was read on a private database because the official page was truncated.
- Freedom House's 2025 country page is abridged and gives scores only; the Pegasus statement rests on the Media Defence article.
