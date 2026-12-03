---
type: GovernmentAccessLaw
title: "Malta: government access to data"
description: "The Constitution (art. 38) and Criminal Code art. 355E require a Magistrate's warrant to search a home, with urgency exceptions; the Police and the Security Service can require retained traffic data from telecom providers on a written request without a judge, and interception is authorised by a Minister, not a court."
jurisdiction: "Malta"
code: mt
region: Europe
constitutional_home_protection: "yes (Constitution art. 38, with broad statutory exceptions; art. 32(c) private and family life)"
constitutional_communications_secrecy: "limited (Constitution art. 41(1): freedom from interference with correspondence, as part of freedom of expression)"
home_search_authority: "judge: Criminal Code (Cap. 9) art. 355E(1), warrant from a Magistrate"
home_search_warrantless_exceptions: "consent (Constitution art. 38(1)); imminent danger of escape or of evidence being suppressed; person caught in the act; prevention of a crime; execution of another authority's warrant; escaped prisoner (Cap. 9 arts. 355E(1)(a)-(e), 355K); premises of an arrested person (art. 355L)"
provider_content_authority: "mixed: Police may require computer-held information when lawfully on premises (Cap. 9 art. 355Q; entry needs a Magistrate's warrant under art. 355E); communications in transit only on a Minister's warrant (Cap. 391 art. 6)"
provider_metadata_authority: "police: S.L. 586.01 reg. 19 (written request by the Police or the Security Service for retained data, serious crime only); no judge required by the text"
provider_subscriber_data_authority: "police: S.L. 586.01 regs. 17 and 19 (retained 'data' includes data needed to identify the subscriber); Cap. 9 art. 355AD(3)-(4) duty to give information and documents to the Police"
hosted_service_in_scope: "unclear: retention and reg. 19 access apply to providers of publicly available electronic communications services or public communications networks (S.L. 586.01 reg. 18); a hosted metadata store is probably not one, but the general police powers (Cap. 9 arts. 355E, 355P, 355Q, 355AD) reach any person"
interception_authority: "executive: Security Service Act (Cap. 391) arts. 6 and 8, warrant under the hand of the Minister"
interception_capability_duty: "yes: authorised electronic communications undertakings, at their own expense (S.L. 399.48 reg. 112 and general authorisation condition 6)"
data_retention_mandate: "yes: 6 months for internet access and internet e-mail data, 1 year for telephony data, providers of publicly available electronic communications services or public networks (S.L. 586.01 regs. 18, 20, 21); not found struck down nationally"
intelligence_access_without_court: "yes: the Minister, not a court, issues Security Service warrants for interception and for entry on or interference with property (Cap. 391 art. 6)"
gag_order: "yes: no evidence or question may suggest that a warrant has been issued (Cap. 391 art. 18); no general statutory gag for ordinary police requests was found"
notice_to_person: "not-required (no notification duty found in Cap. 391; copy of a search warrant is handed over at the search, Cap. 9 art. 355I)"
compelled_decryption: "unknown (Cap. 9 art. 355Q requires computer information to be delivered 'visible and legible'; no express key-disclosure duty found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: interception rests on ministerial warrants with no judicial or parliamentary oversight of the Security Service (Venice Commission spyware country page for Malta)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Malta_2016?lang=en", "https://legislation.mt/eli/cap/9/eng/pdf", "https://legislation.mt/eli/cap/391/eng/pdf", "https://legislation.mt/eli/sl/586.1/eng/pdf", "https://legislation.mt/eli/sl/399.48/eng/pdf", "https://legislation.mt/eli/cap/399/eng/pdf", "https://docs-venice.coe.int/files/Spyware/MLT-E.htm"]
saved_text: [docs/government_access/mt/mt_criminal-code-cap9_en.pdf, docs/government_access/mt/mt_security-service-act-cap391_en.pdf, docs/government_access/mt/mt_sl586-01-retention-of-data_en.pdf]
tags: [government-access, mt, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Malta: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/mt_malta.md).

This note is a working summary for engineering planning, not legal advice. Provisions marked "read" were read today in the official English consolidated text on legislation.mt.

## Plain summary

In Malta the police generally need a warrant from a Magistrate to enter and search a home, but the Criminal Code lists urgent cases in which they may enter without one. A copy of your data held on our servers in Malta can be reached in the same way: by a search of our premises under a Magistrate's warrant, or by a police demand that we deliver computer-held information. Telecom operators must keep traffic data for six months or a year and hand it to the Police or the Security Service on a written request, with no judge involved; that duty is aimed at telecom operators and probably does not cover a service like ours. The biggest caveat is the Security Service: a government Minister, not a court, issues its warrants to intercept communications or interfere with property, and the law is built to keep such warrants secret. Nothing in Maltese law that we found requires the person to be told afterwards.

## Constitutional protection of the home and of communications

- Constitution art. 38(1) (read, English text on Constitute): "Except with his own consent or by way of parental discipline, no person shall be subjected to the search of his person or his property or the entry by others on his premises." Art. 38(2) then allows any law "reasonably required" in the interest of defence, public safety, public order and similar aims, or "necessary for the purpose of preventing or detecting criminal offences", unless shown not to be reasonably justifiable in a democratic society. The Constitution itself does not require a judge's order.
- Art. 32(c) lists "respect for his private and family life" among the fundamental rights. Art. 41(1) protects "freedom from interference with his correspondence" as part of freedom of expression, again subject to laws reasonably required for public safety and similar aims.
- There is no constitutional personal-data article. The European Convention on Human Rights is part of Maltese law (European Convention Act, Cap. 319; not read today). The EU layer (Charter arts. 7 and 8) applies: see [EU layer](eu_european-union.md).

## Search and seizure in the home

- Criminal Code (Cap. 9) art. 355E(1) (read): no police officer shall "without a warrant from a Magistrate" enter any premises or house to search or arrest, unless (a) the offence is a crime and there is imminent danger of escape or that the means of proving the offence will be suppressed, (b) the person is caught in the very act, (c) entry is needed to prevent a crime, (d) another competent authority's warrant is being executed, (e) an escaped person is being apprehended, or (f)-(g) Schengen Information System alert cases. Art. 355K repeats that entry and search without warrant is allowed in cases (a) to (e). Art. 355L allows a search of premises used by a person under arrest.
- Safeguards (read): legal privilege and excluded material are outside any warrant (art. 355G(1)); a warrant lapses after one month (art. 355G(3)); no execution after sunset unless authorised or delay would frustrate the search (art. 355H); a copy of the warrant is handed to the occupier or left on the premises (art. 355I); the search is limited to its purpose (art. 355J).
- Seizure and computers (read): police lawfully on premises may seize anything they reasonably believe is evidence (art. 355P). Art. 355Q: the Police "may, in addition to the power of seizing a computer machine, require any information which is contained in a computer to be delivered in a form in which it can be taken away and in which it is visible and legible." A receipt must be issued (art. 355R). Art. 337G lets the Minister make regulations on how the Police search computers and seize data; whether such regulations exist was not checked.

## Access to data held by a service provider

- Traffic, location and subscriber-identifying data (read): under the Processing of Personal Data (Electronic Communications Sector) Regulations, S.L. 586.01, reg. 19, retained data "shall be disclosed only to the Police or to the Security Service ... where such data is required for the purpose of the investigation, detection or prosecution of serious crime" (a crime punishable by at least one year's imprisonment, reg. 17). The request must be written, "clear and specific", may be oral in urgent cases, and must be answered without undue delay. The text requires no Magistrate. "Police" means the Commissioner of Police or an officer designated by him.
- Preservation (read): the Police may serve a "conservation order" making the provider keep the data for six further months, and up to two years in total without a Magistrate's or court order (reg. 22).
- Who is covered: regs. 18-22 bind a "service provider of publicly available electronic communications services or of a public communications network". A hosting or online service that only stores a customer's own connection metadata is not obviously such a provider; this is our reading, not a ruling.
- Any holder of data: the general powers apply to everyone. The Police may require any person to attend and "produce such documents as the Police may require", and a person believed to hold relevant information "has a legal obligation to comply", except for self-incriminating material (Cap. 9 art. 355AD(3)-(5), read). Stored data on our servers can be taken by search and seizure under arts. 355E, 355P and 355Q.
- Stored content: no separate production-order regime for stored content at a provider was found in the Criminal Code; in practice it would be search and seizure, or an inquiring Magistrate's order (not read).

## Interception and real-time collection

- Security Service Act (Cap. 391) art. 15 (read) makes intentional interception of a communication in transmission an offence unless done "in obedience to a warrant issued by the Minister under article 6" or with reasonably believed consent.
- Art. 6 (read): the Minister may, on the Security Service's application, issue a warrant for interception of communications or for entry on or interference with property, if he thinks it "likely to be of substantial value" to the Service's functions and that the aim cannot reasonably be achieved otherwise. The Service's functions include national security and "the prevention or detection of serious crime" (art. 3). A warrant lasts six months and is renewable; in urgent cases a senior official may sign on the Minister's express authority, for two working days (art. 8). No judge is involved.
- Capability duty (read): the Malta Communications Authority defines "the technical and operational requirements necessary to enable legal interception", and an undertaking "shall, at its expense, comply" (S.L. 399.48 reg. 112). This binds authorised electronic communications undertakings, not ordinary hosting services.

## Data retention duties

S.L. 586.01 reg. 18 (read) obliges providers of publicly available electronic communications services or public communications networks to retain the traffic, location and subscriber data listed in reg. 20: six months for internet access and internet e-mail data, one year for fixed, mobile and internet telephony (reg. 21). Content may not be retained (reg. 18(3)). These rules implemented Directive 2006/24/EC, which the CJEU annulled in 2014; they remain in the consolidated text read today and no Maltese judgment striking them down was found. Their compatibility with the CJEU case law is discussed in the [EU layer](eu_european-union.md).

## Intelligence and national security access

The Security Service obtains interception and property-interference powers by ministerial warrant (Cap. 391 art. 6) and may request retained telecom data directly (S.L. 586.01 reg. 19). Oversight is by a Commissioner appointed by the Prime Minister, who reviews the Minister's use of the powers, reports annually to the Prime Minister and investigates complaints (arts. 12, 13, Schedule 1), and by a Security Committee chaired by the Prime Minister (Schedule 2). Art. 18(5) bars any court order restraining the exercise of powers under the Act.

## Secrecy, notice and transparency

- Cap. 391 art. 18(1) (read) forbids any evidence or cross-examination tending to suggest that a warrant "has been or is to be issued". Art. 16 makes it an offence for a person providing a telecommunication service to disclose intercepted content or information about another person's use of the service, except, among others, for the prevention or detection of crime, in the interests of national security, or under a court order.
- No duty to notify the person after interception or after a data request was found. A complainant to the Commissioner is told only whether a determination was made in his favour (Schedule 1 para. 4).
- For an ordinary search, the occupier receives a copy of the warrant (Cap. 9 art. 355I). No general statutory ban on a provider telling a customer about an ordinary police request was found, and none on publishing aggregate transparency figures; neither point was confirmed.

## Compelled decryption and assistance

No express duty to hand over encryption keys or passwords was found in the Criminal Code, Cap. 391, Cap. 399 or Cap. 426, and no licensing or registration of encryption. Art. 355Q (information to be delivered "visible and legible") and S.L. 586.01 reg. 19(2) (retained data in "an intelligible form") could be used to require readable output. A suspect is not bound to supply self-incriminating information (art. 355AD(4) proviso).

## Cross-border requests

- Budapest Convention: Malta is a party according to secondary sources; the Council of Europe treaty table could not be opened today (HTTP 403). Status under the Second Additional Protocol was not confirmed.
- No CLOUD Act executive agreement with the United States was found.
- EU instruments: the European Investigation Order and, since 18 August 2026, the e-Evidence Regulation (EU) 2023/1543 apply; see [EU layer](eu_european-union.md). A law-firm survey found by search reports Malta among the states sent Commission notices for incomplete transposition of the companion Directive; the Maltese implementing measure was not found.
- European Delegated Prosecutors may ask the Police to obtain "stored computer data, encrypted or decrypted ... including ... traffic data" (Cap. 9 art. 628E, read).

## What MineDefender must build

- An intake check that tells apart the three instruments: a Magistrate's search warrant (Cap. 9 art. 355E, valid one month, art. 355G(3)), a written police or Security Service data request (S.L. 586.01 reg. 19), and a ministerial warrant (Cap. 391 art. 6).
- A scope rule: we hold connection metadata only, so the most that can be demanded is that metadata plus account records; minimising what the hosted copy holds reduces what art. 355Q can reach.
- A legal assessment, before deployment, of whether the instance is a "publicly available electronic communications service" (S.L. 586.01 reg. 18). If it were, the six-month and one-year retention duty would conflict with "we keep nothing unless you ask" and with customer-requested deletion; that would be a reason not to deploy in Malta without counsel's advice.
- A legal-hold function for conservation orders (reg. 22), which suspends deletion for the named data even on customer request, for up to two years or longer by court order.
- A per-request audit record: instrument, issuing authority, signatory, offence, data delivered, date.
- Customer notification by default for ordinary police requests, since no statutory ban was found, with a delayed-notice queue and a hard block for anything touching a Cap. 391 warrant (arts. 16, 18).
- Transparency counters by instrument type, excluding Security Service warrants until counsel confirms they may be counted.
- No interception interface: reg. 112 of S.L. 399.48 binds authorised undertakings only; confirm we need no general authorisation from the Malta Communications Authority.
- An export of requested data in readable form (art. 355Q, reg. 19(2)); no key-escrow feature is required by any text found.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Malta.** We hold only your connection metadata, never the content of your traffic. Maltese police generally need a warrant from a Magistrate to search our premises and take data, but the law lets them enter without one in urgent cases, and they can require any person to produce documents relevant to an investigation. The Security Service can act on a warrant signed by a government Minister rather than a court, and the law restricts what anyone may reveal about such a warrant. Where the law allows it we will tell you about a request for your data; in some cases we may be forbidden to, and Maltese law does not guarantee that you will be told later.

**Your data in your home in Malta.** If you use LocalDefender, we hold nothing and cannot hand anything over. To get the data from your home, the police generally need a Magistrate's warrant, and must give you a copy of it. The Criminal Code allows entry without a warrant in listed urgent cases, for example where evidence is about to be destroyed or a crime is being committed. Police who are lawfully in your home may seize a device or require the information on it in readable form.

## Open points and uncertainty

- Unverified: Budapest Convention ratification date and Second Additional Protocol status (Council of Europe pages returned 403).
- Unverified: the Maltese measures implementing the e-Evidence Regulation and Directive (EU) 2023/1544.
- Not read: the inquiring Magistrate's powers (Cap. 9, Title on inquiries "in genere"), the European Convention Act (Cap. 319), the Police Act provisions, any regulations made under Cap. 9 art. 337G, and the MCA legal-interception directive.
- Whether a hosted metadata service is an "electronic communications service" in Malta is our reading only.
- Maltese case law on the validity of the S.L. 586.01 retention rules after the CJEU judgments was not searched.
- Compelled decryption: absence of an express duty is based on keyword searches of four acts, not a full reading.
