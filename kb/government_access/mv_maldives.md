---
type: GovernmentAccessLaw
title: "Maldives: government access to data"
description: "The Constitution makes residential property inviolable except with consent, to prevent immediate serious harm, or under a court order; access to data held by providers is by court search and seizure order, with police 'special investigative' powers reported under the Police Service Act."
jurisdiction: "Maldives"
code: mv
region: Asia-Pacific
constitutional_home_protection: "yes (Art. 47(b): entry only with consent, to prevent immediate and serious harm to life or property, or under a court order)"
constitutional_communications_secrecy: "yes (Art. 24: respect for private communications)"
home_search_authority: "judge: express authorisation of an order of the Court (Constitution Art. 47(b)); Criminal Procedure Act 12/2016 not read"
home_search_warrantless_exceptions: "consent; prevention of immediate and serious harm to life or property (Constitution Art. 47(b)); exigent circumstances including risk that evidence will be destroyed (secondary: UNODC fiche, citing criminal procedure rules)"
provider_content_authority: "judge: court search and seizure order (secondary: UNODC fiche)"
provider_metadata_authority: "unknown: the law does not define categories of data (UNODC fiche); court order appears to be the route"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: no statutory definition of service provider (UNODC fiche)"
interception_authority: "mixed: police special investigative tactics (Police Service Act 34/2020 Art. 101, secondary); court order in money laundering and terrorism financing cases (Act 10/2014 Art. 49(a), secondary)"
interception_capability_duty: "unknown"
data_retention_mandate: "no (UNODC fiche: the law does not establish retention periods for service providers)"
intelligence_access_without_court: "unknown"
gag_order: "unknown"
notice_to_person: "not-required (UNODC fiche: no law requires notice; in practice providers do not notify)"
compelled_decryption: "unknown"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported (no report on practice was found or read)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Maldives_2008?lang=en", "https://sherloc.unodc.org/cld/uploads/pdf/El%20Evidence%20Hub/SOUTH_ASIA/eEvidence_Country_Fiche_MALDIVES.pdf", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://web.archive.org/web/2024id_/https://www.coe.int/en/web/octopus/-/maldives"]
saved_text: []
tags: [government-access, mv, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Maldives: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/mv_maldives.md).

This note is a working summary for engineering and drafting, not legal advice. Only the Constitution was read in primary text.

## Plain summary

The Maldives Constitution protects private communications and says a home may not be entered without the resident's consent, except to prevent immediate and serious harm to life or property or under an express court order. According to a UNODC country fiche, investigators obtain data from a provider by applying to a court for a search and seizure order, and no law requires providers to retain data or to tell the customer. The same source says criminal procedure rules allow a warrantless search where an officer suspects exigent circumstances, such as a substantial risk that evidence will be destroyed, and that the Police Service Act lets police obtain a suspect's communications as a special investigative tactic. The statutes themselves could not be read today, so the detail and currency of these rules are uncertain.

## Constitutional protection of the home and of communications

Constitution of 2008 (Constitute Project text). Art. 24: "Everyone has the right to respect for his private and family life, his home and his private communications." Art. 47(a): "No person shall be subject to search or seizure unless there is reasonable cause." Art. 47(b): "Residential property shall be inviolable, and shall not be entered without the consent of the resident, except to prevent immediate and serious harm to life or property, or under the express authorisation of an order of the Court."

## Search and seizure in the home

The Criminal Procedure Act (Law No. 12/2016) was not read. The UNODC fiche, citing the criminal procedure rules, says they grant "a wide and veritably unqualified power to law enforcement officers to search and seize 'evidence of an offence'" and authorise "warrantless searches when a law enforcement officer has reason to suspect that exigent circumstances exist", including "a substantial risk that 'evidence will be destroyed'" (secondary; the fiche's citation mixes the 2016 Act with 2005 rules, so its currency is doubtful). The Constitution's narrower exception for homes (immediate and serious harm to life or property) prevails over ordinary law in principle.

## Access to data held by a service provider

The UNODC fiche describes the practice: a request for provider data leads a law enforcement officer to "apply for a search/seizure order", and "the law enforcement officer will apply for a court order". It states that Maldivian law has no definitions of content, traffic or subscriber data and no specific definition of "service provider"; under s. 66(f) of the Evidence Act (Law No. 11/2022) a service provider is treated as the person responsible for preserving and transmitting electronic evidence and maintaining its chain of custody. "No law governs the preservation of data." Whether a hosted service is covered by any sector-specific duty was not established.

## Interception and real-time collection

Per the UNODC fiche: under Art. 101 of the Police Service Act (Law No. 34/2020) the police may carry out "special investigative tactics", surveil suspects and "obtain a suspect's communications from his communications devices (including emails and phone conversations)"; whether a court order is required is not stated in the fiche. Under Art. 49(a) of the Prevention of Money Laundering and Financing of Terrorism Act (Law No. 10/2014) a court may order access to computer systems and servers, tapping of communications and interception of correspondence for those offences (secondary; neither Act was read).

## Data retention duties

"It appears that the law of the Maldives does not establish retention periods for service providers to store data" (UNODC fiche). Telecom licence conditions were not examined.

## Intelligence and national security access

Not established. The Anti-Terrorism Act and any national security legislation were not read. No oversight body was identified.

## Secrecy, notice and transparency

The UNODC fiche: "In practice they do not notify. There is no law that specify that notifying is needed." No gag provision and no rule on transparency reports were found.

## Compelled decryption and assistance

Not established.

## Cross-border requests

The Council of Europe Octopus country page (2024 Internet Archive copy) gives the Budapest Convention status as: NA (not a party). The Maldives is not listed as a party to the Budapest Convention (Wikipedia list). No CLOUD Act agreement is listed by the US Department of Justice. Foreign requests go to the Prosecutor General under s. 6 of the Mutual Legal Assistance Act (UNODC fiche); the fiche says the law does not address direct foreign requests to providers.

## What MineDefender must build

- An intake check that requires a court search and seizure order for any hand-over of the hosted copy (Constitution Art. 47; UNODC fiche), and escalates any police request made without one to local counsel.
- A per-request audit record.
- Customer notification by default: no law forbidding notice was found, subject to counsel's confirmation.
- Transparency counters.
- No retention duty was found, so "we keep nothing unless you ask" appears compatible.
- No customer keys held by us and a minimal hosted copy.
- A check with local counsel on the Police Service Act Art. 101 powers and on any licensing requirement before deployment.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in the Maldives.** If you choose the hosted copy, your connection records are held by us in the Maldives. Investigators generally obtain data from a provider by getting a search and seizure order from a court. The police also have special investigative powers over a suspect's communications that we have not been able to describe fully. No law we found requires us to keep your data, and none forbids us from telling you about a demand; we will tell you unless a court orders otherwise.

**Your data in your home in the Maldives.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. The Constitution says your home may not be entered without your consent, except to prevent immediate and serious harm to life or property, or under a court order.

## Open points and uncertainty

- Criminal Procedure Act 12/2016, Police Service Act 34/2020, Evidence Act 11/2022 and Act 10/2014 were not read; all statements about them rest on the UNODC fiche, whose citations are partly dated.
- Whether Art. 101 of the Police Service Act requires judicial authorisation is unknown.
- Telecommunications law, any cybercrime bill enacted since, and national security legislation were not checked.
- No web search was used for this jurisdiction; changes in 2024 to 2026 are unverified.
- "None-reported" for practice means no report was found, not that practice is known to follow the law.
