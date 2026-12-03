---
type: GovernmentAccessLaw
title: "Kyrgyzstan: government access to data"
description: "The 2021 Constitution requires a court decision for searches and for restricting communications secrecy and the Criminal Procedure Code gives that role to an investigating judge, but a SORM regime reportedly gives security bodies direct access to operators' networks and three years of stored metadata."
jurisdiction: "Kyrgyzstan"
code: kg
region: Asia-Pacific
constitutional_home_protection: "yes (Art. 30: search, seizure and entry only on the basis of a court decision; exceptional cases reviewed by a court afterwards)"
constitutional_communications_secrecy: "yes (Art. 29(3): restriction only in accordance with law and on the basis of a court decision)"
home_search_authority: "judge: investigating judge, on the investigator's motion with the prosecutor's consent (Criminal Procedure Code 2021 Art. 212(3), (4))"
home_search_warrantless_exceptions: "exceptional cases provided for by law, with later court review (Constitution Art. 30(3)); the CPC provision was not located"
provider_content_authority: "judge: investigating judge for collection of information from computers and servers (CPC Art. 220(4), Art. 221(1))"
provider_metadata_authority: "judge: investigating judge for information on connections between subscribers or device location (CPC Art. 220(3), Art. 221(1)); direct SORM access reported (Freedom House)"
provider_subscriber_data_authority: "unknown: direct access to subscriber information via SORM reported (Freedom House)"
hosted_service_in_scope: "unclear: SORM duties are reported for ISPs and mobile operators; CPC search and special investigative actions apply to any server"
interception_authority: "judge: investigating judge (CPC Art. 220(2), Art. 221(1)); security service surveillance without prior court decision reported under a 2022 law (Freedom House)"
interception_capability_duty: "yes: every ISP and mobile provider must install SORM-compliant equipment at its own expense (secondary: Freedom House, citing a 2014 government resolution)"
data_retention_mandate: "yes: subscriber metadata up to three years, ISPs and mobile providers (secondary: Freedom House, citing the 2014 resolution)"
intelligence_access_without_court: "yes: reported direct real-time access through SORM and a 2022 law on security service surveillance (Freedom House); statutes not read"
gag_order: "unknown: access 'without notification' reported (Freedom House)"
notice_to_person: "unknown"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: constitutional protections 'frequently ignored in practice'; SORM enables access without judicial oversight; admitted wiretapping in 2021 (Freedom House, Freedom on the Net 2024, C5, C6)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Kyrgyz_Republic_2021?lang=en", "https://web.archive.org/web/2022id_/http://cbd.minjust.gov.kg/act/view/ru-ru/112308", "https://freedomhouse.org/country/kyrgyzstan/freedom-net/2024", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, kg, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Kyrgyzstan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/kg_kyrgyzstan.md).

This note is a working summary for engineering and drafting, not legal advice.

## Plain summary

On paper Kyrgyzstan gives strong protection: the Constitution allows a search of a home, or a restriction on the secrecy of communications, only on the basis of a court decision, and the Criminal Procedure Code requires an investigating judge to approve searches, seizures, interception, access to connection data and the copying of data from servers. In exceptional cases a search may happen first and be reviewed by a court afterwards. The biggest caveat is the SORM regime: according to Freedom House, a government resolution obliges internet and mobile providers to install equipment giving the authorities direct, real-time access, and to store subscriber metadata for up to three years. Whether a hosted service that is not a telecom operator falls under those duties was not established. Reports say the legal safeguards are often ignored in practice.

## Constitutional protection of the home and of communications

Constitution of 2021 (Constitute Project text). Art. 29(3): "Everyone shall have the right to the privacy of correspondence, telephone and other conversations, postal, telegraphic, electronic and other communications. Restriction of these rights shall be allowed only in accordance with the law and on the basis of a court decision." Art. 29(4) forbids collection, storage and use of information about private life without consent "except in cases established by law". Art. 30(2): "Search, seizure, inspection and other actions, as well as entry by authorities into a dwelling... shall be allowed only on the basis of a court decision." Art. 30(3): "In exceptional cases provided for by law" such actions "shall be permitted without a court decision. The legality and validity of such actions shall be subject to review by a court." Art. 30(4) extends these guarantees to legal entities.

## Search and seizure in the home

Criminal Procedure Code of 28 October 2021 No. 129 (CPC; Russian text of the official Ministry of Justice database, read in a 2022 Internet Archive copy):

- A search requires sufficient grounds to believe that items relevant to the case may be found in the place or on the person (Art. 212(1)).
- "The investigator, with the consent of the prosecutor, brings the corresponding motion before the investigating judge", and "search and seizure are carried out on the basis of a decision of the investigating judge" (Art. 212(3), (4), translated).
- The judge refuses unless the investigator proves sufficient grounds that a crime was committed, that the things sought matter to the case and that they are at the stated place (Art. 212(5)).
- Searches are recorded by photo or video (Art. 212(7)).
- The CPC article implementing the constitutional "exceptional cases" was not located.

## Access to data held by a service provider

The CPC treats access to provider data as "special investigative actions" (Art. 220), which include: "(2) interception of conversations; (3) obtaining information about connections between subscribers and subscriber devices or about the location of a subscriber device; (4) collection of information from computers, servers and other devices" (translated). They are available only in opened criminal cases (Art. 219(3)); the investigator applies with the prosecutor's consent (Art. 219(2)); "the decision to carry out special investigative actions is taken by the investigating judge" (Art. 221(1)), who must rule within 24 hours (Art. 221(2)). An open seizure of documents from a company follows Art. 212 and also needs the judge's decision. No separate production or preservation order was found. Outside the CPC, Freedom House reports that SORM gives the authorities "unfettered access to internet traffic and subscribers' information" at ISPs and mobile providers (secondary).

## Interception and real-time collection

Interception in criminal proceedings is a special investigative action decided by the investigating judge (CPC Art. 220(2), Art. 221). Freedom House reports that a 2014 government resolution requires ISPs and mobile providers to make their infrastructure SORM-compliant, to buy and update the equipment at their own expense on pain of losing their licence, and to allow "direct, real-time access to their communications networks without notification and oversight, even from prosecutors"; and that in May 2022 Parliament passed a law enabling the State Committee for National Security to conduct video and audio surveillance without a prior court decision (secondary; neither text was read).

## Data retention duties

Freedom House reports that the 2014 resolution "requires providers to store subscribers' metadata for up to three years" (secondary). The duty is described for ISPs and mobile service providers. No court ruling on it was found.

## Intelligence and national security access

The Law on Operative-Search Activity and the law on national security bodies were not read. On Freedom House's account, security bodies have technical access that does not depend on a case-by-case court order. No independent oversight body was identified.

## Secrecy, notice and transparency

Not established in the texts read. Special investigative actions are by definition carried out "without informing" the persons concerned (CPC Art. 219(1)). Whether those persons are told afterwards, and whether a provider may disclose a request, were not established.

## Compelled decryption and assistance

Not established. CPC Art. 13(3) provides that no one is obliged to testify against themselves.

## Cross-border requests

Kyrgyzstan is not listed as a party to the Budapest Convention (Wikipedia list; Council of Europe table unreachable). No CLOUD Act agreement is listed by the US Department of Justice.

## What MineDefender must build

- An intake check for the investigating judge's decision on any search, seizure or special investigative action (CPC Art. 212(4), Art. 221(1)), refusing demands signed only by an investigator or prosecutor unless counsel confirms an exceptional-case basis under Constitution Art. 30(3).
- A legal opinion before deployment on whether the hosted service is an operator subject to SORM: if it is, the reported duties to install access equipment and store metadata for up to three years conflict with "we keep nothing unless you ask" and would rule out a hosted instance.
- A per-request audit record.
- A delayed-notice queue for special investigative actions, which are covert by definition (CPC Art. 219(1)); customer notification by default for open seizures, subject to counsel.
- Transparency counters kept internally.
- No customer keys held by us and a minimal hosted copy, since Art. 220(4) reaches whatever is on a server.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Kyrgyzstan.** If you choose the hosted copy, your connection records are held by us in Kyrgyzstan. The Constitution and the criminal procedure law generally require an investigating judge's decision before investigators can seize records from us or collect data from our servers. Kyrgyz rules for telecom operators are reported to give security bodies direct technical access and to require years of stored metadata; we will tell you if those rules are found to apply to us. Covert measures are carried out without telling the person concerned. We check each demand and hand over only what it covers.

**Your data in your home in Kyrgyzstan.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. A search of your home generally requires a court decision. In exceptional cases set by law the authorities may search first, and a court must then review whether that was lawful.

## Open points and uncertainty

- The CPC was read in a 2022 archive copy; later amendments are unverified, and the exceptional-case search provision was not located.
- The Law on Operative-Search Activity, the law on national security bodies, the 2014 SORM resolution, the 2022 surveillance law and the electronic communications law were not read; statements on them rest on Freedom House.
- The live official database could not be read (script-only site).
- Notice, gag, decryption and transparency rules are unknown.
