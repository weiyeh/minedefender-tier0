---
type: GovernmentAccessLaw
title: "India: government access to data"
description: "No express constitutional home or communications clause (privacy is read into Art. 21); police can demand records from any holder by written order and the executive, not a judge, authorises interception and decryption."
jurisdiction: "India"
code: in
region: Asia-Pacific
constitutional_home_protection: "limited (Art. 21, by case law; no express article)"
constitutional_communications_secrecy: "limited (Art. 21, by case law; no express article)"
home_search_authority: "mixed: court search warrant (BNSS 2023 s. 96) or police officer without warrant (BNSS s. 185)"
home_search_warrantless_exceptions: "police search on recorded grounds where delay is feared (BNSS s. 185); public-place search and arrest for IT Act offences (IT Act s. 80)"
provider_content_authority: "mixed: court summons or police written order (BNSS s. 94); executive direction (IT Act s. 69)"
provider_metadata_authority: "mixed: police written order (BNSS s. 94); executive (IT Act s. 69, s. 69B; CERT-In under s. 70B(6))"
provider_subscriber_data_authority: "police: written order of officer in charge of a police station (BNSS s. 94); CERT-In (IT Act s. 70B(6))"
hosted_service_in_scope: "yes: 'intermediary' expressly includes web-hosting service providers (IT Act s. 2(1)(w)); BNSS s. 94 reaches any person"
interception_authority: "executive: Home Secretary, Union or State (IT Act s. 69 and 2009 Rules r. 2(d), r. 3; Telecommunications Act 2023 s. 20(2))"
interception_capability_duty: "yes: any intermediary or person in charge of a computer resource must give facilities and technical assistance when called upon (IT Act s. 69(3), s. 69B(2))"
data_retention_mandate: "yes: ICT system logs 180 days, all service providers, intermediaries, data centres, bodies corporate; subscriber records 5 years for data centres, VPS, cloud and VPN providers (CERT-In Directions 28 Apr 2022 (iv), (v)); traffic data and logs one year (DPDP Rules 2025 r. 8(3), not yet in force)"
intelligence_access_without_court: "yes: all interception, monitoring and decryption orders are executive; no judge is involved (IT Act s. 69; Telecommunications Act s. 20)"
gag_order: "yes: strict secrecy on intermediaries (2009 Rules r. 24(3), r. 25); non-disclosure order under DPDP Rules 2025 r. 23(2)"
notice_to_person: "not-required (no notice provision found; home occupier may obtain the search record on application, BNSS s. 185(5))"
compelled_decryption: "both (IT Act s. 69(3), (4); 2009 Rules r. 13(3), r. 17)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: surveillance powers concentrated in the executive without judicial or parliamentary oversight; device searches often outside procedure (Freedom House, Freedom on the Net 2024, C5)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/India_2023?lang=en", "https://www.indiacode.nic.in/bitstream/123456789/13116/1/it_act_2000_updated.pdf", "https://www.advocatekhoj.com/library/bareacts/bharatiyanagarik2023/94.php", "https://www.advocatekhoj.com/library/bareacts/bharatiyanagarik2023/96.php", "https://www.advocatekhoj.com/library/bareacts/bharatiyanagarik2023/185.php", "https://www.advocatekhoj.com/library/bareacts/telecommunications/20.php", "https://www.advocatekhoj.com/library/bareacts/telecommunications/2.php", "https://web.archive.org/web/2025/https://www.cert-in.org.in/PDF/CERT-In_Directions_70B_28.04.2022.pdf", "https://www.meity.gov.in/static/uploads/2025/11/53450e6e5dc0bfa85ebd78686cadad39.pdf", "https://cis-india.org/internet-governance/resources/it-procedure-and-safeguards-for-interception-monitoring-and-decryption-of-information-rules-2009", "https://freedomhouse.org/country/india/freedom-net/2024", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://web.archive.org/web/2024id_/https://www.coe.int/en/web/octopus/-/india"]
saved_text: []
tags: [government-access, in, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# India: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/in_india.md).

This note is a working summary for engineering and drafting, not legal advice.

## Plain summary

In India a police officer in charge of a police station can require any person or company, by a written order and without going to a judge, to produce documents and electronic records needed for an investigation. Interception, monitoring and decryption of data are ordered by the Home Secretary of the Union or of a State, not by a court, and the company served must help and must keep the order secret. A home can be searched under a court warrant, but an investigating police officer may also search without a warrant if he records why the thing cannot otherwise be obtained without undue delay. Hosting providers are expressly within the law's definition of "intermediary". The biggest caveat is retention: a 2022 government direction obliges data centres, cloud providers and all service providers to keep system logs for 180 days inside India, and new data protection rules add a one-year minimum for traffic data and logs.

## Constitutional protection of the home and of communications

The Constitution has no article on the inviolability of the home or the secrecy of correspondence. Art. 21 says "No person shall be deprived of his life or personal liberty except according to procedure established by law", and Art. 20(3) says no person accused of an offence "shall be compelled to be a witness against himself" (both read in the Constitute Project text). Privacy as a fundamental right rests on case law: Freedom House records that an August 2017 Supreme Court ruling affirmed privacy as a fundamental right embedded in the right to life and liberty (secondary; the judgment, Justice K.S. Puttaswamy v Union of India, was not read today). The Constitution does not itself require a judge's order for a search.

## Search and seizure in the home

The Bharatiya Nagarik Suraksha Sanhita 2023 (BNSS), which replaced the Code of Criminal Procedure 1973, was read in an unofficial reproduction of the Act; the official copies were unreachable or image-only today.

- A court may issue a search warrant where it has reason to believe a person will not produce a thing summoned, where the holder is unknown, or where a general search will serve the proceeding (s. 96(1)).
- A police officer in charge of a station, or one making an investigation, may search without a warrant if he has "reasonable grounds for believing" that something necessary for the investigation may be found and "cannot in his opinion be otherwise obtained without undue delay", after recording his grounds in writing (s. 185(1)). The search "shall be recorded through audio-video electronic means" (s. 185(2) proviso). Copies of the record go to the nearest Magistrate within forty-eight hours and the occupier may obtain a copy on application (s. 185(5)).
- Under the Information Technology Act 2000 (read in the India Code text), a police officer of the rank of Inspector or above may enter any public place and search and arrest without warrant a person reasonably suspected of an offence under that Act (s. 80). This covers public places, not the home.

## Access to data held by a service provider

- **Production by written order.** "Whenever any Court or any officer in charge of a police station considers that the production of any document, electronic communication, including communication devices, which is likely to contain digital evidence or other thing is necessary or desirable" for an investigation, the court may issue a summons or the officer may "by a written order, either in physical form or in electronic form" require the person holding it to produce it (BNSS s. 94(1)). The provision does not distinguish content, metadata and subscriber data, and applies to any person, so it reaches the hosted copy without a judge.
- **Scope.** "Intermediary" means any person who on behalf of another receives, stores or transmits an electronic record or provides any service with respect to it, and "includes telecom service providers, network service providers, internet service providers, web-hosting service providers" (IT Act s. 2(1)(w)). A hosted Tier 0 service is in scope.
- **Stored data by executive direction.** An order under IT Act s. 69(1) may cover information "generated, transmitted, received or stored in any computer resource", and the intermediary must "provide information stored in computer resource" (s. 69(3)(c)).
- **Calling for information.** The Central Government may, through an authorised officer, require any data fiduciary or intermediary to furnish information for purposes including sovereignty and security of the State (Digital Personal Data Protection Rules 2025, r. 23(1) and Seventh Schedule, read in the gazette text). CERT-In may call for logs when it orders (CERT-In Directions of 28 April 2022, item (iv), under IT Act s. 70B(6)).
- No separate preservation-order procedure was found; s. 67C empowers the Central Government to prescribe what intermediaries must preserve and retain, with up to three years' imprisonment for contravention.

## Interception and real-time collection

Under IT Act s. 69(1) the Central or a State Government, or a specially authorised officer, may for reasons recorded in writing direct an agency "to intercept, monitor or decrypt" any information in any computer resource, in the interest of sovereignty, defence, security of the State, friendly relations, public order, preventing incitement to a cognizable offence, "or for investigation of any offence". The 2009 Interception Rules (read through the reproduction published by the Centre for Internet and Society) make the competent authority the Secretary in the Ministry of Home Affairs or the State Home Secretary (r. 2(d), r. 3), limit a direction to sixty days renewable to 180 (r. 11), and provide review by a committee of officials meeting every two months (r. 22). The intermediary or person in charge must "extend all facilities and technical assistance" (s. 69(3)); failure is punishable with up to seven years' imprisonment (s. 69(4)). Traffic data may be monitored and collected by a notified agency for cyber security, with a duty to give online access (s. 69B). For telecommunication, the Telecommunications Act 2023 s. 20(2) lets the Central or a State Government or an authorised officer order that messages be "intercepted or detained" or "disclosed in intelligible format" (unofficial reproduction). Interception rules under that Act were notified on 6 December 2024 according to law-firm summaries (secondary; not read).

## Data retention duties

- All "service providers, intermediaries, data centres, body corporate and Government organisations shall mandatorily enable logs of all their ICT systems and maintain them securely for a rolling period of 180 days and the same shall be maintained within the Indian jurisdiction" (CERT-In Directions, 28 April 2022, item (iv); archived official PDF read).
- Data centres, VPS, cloud service and VPN service providers must register specified subscriber information and keep it "for a period of 5 years or longer" after the registration ends (item (v)).
- A data fiduciary must retain personal data, associated traffic data and other logs "for a minimum period of one year" for the Seventh Schedule purposes (DPDP Rules 2025 r. 8(3)); the privacy law note records that the substantive duties start on 13 May 2027.
- No court decision striking these down was found.

## Intelligence and national security access

There is no separate judicial track: the s. 69 and s. 20 powers described above are the national security powers, exercised by the executive and reviewed only by a committee of officials. Freedom House reports that the framework "does not provide for meaningful oversight or review, either judicial or parliamentary" and describes centralised systems such as the Central Monitoring System (secondary, reported).

## Secrecy, notice and transparency

Intermediaries and their employees must "maintain strict secrecy and confidentiality" about interception directions (2009 Rules r. 24(3), r. 25, as reproduced by CIS). Where disclosure would prejudice sovereignty or security, the Central Government may require a data fiduciary or intermediary "to not disclose such furnishing" of information to the person concerned (DPDP Rules 2025 r. 23(2)). No provision requiring later notice to the person was found. No rule on transparency reports was found.

## Compelled decryption and assistance

IT Act s. 69(3) applies to "the subscriber or intermediary or any person in-charge of the computer resource", so the duty to decrypt or give access can fall on the provider and on the individual. Under the 2009 Rules a decryption direction to an intermediary is limited to information it encrypted or whose key it controls (r. 13(3)), and a key holder must disclose the key or give decryption assistance (r. 17) (via CIS). How Art. 20(3) limits demands for an accused person's own password was not established today.

## Cross-border requests

The Council of Europe Octopus country page (2024 Internet Archive copy) gives the Budapest Convention status as: NA (not a party). India is not a party to the Budapest Convention (Wikipedia, citing India's refusal; the Council of Europe table returned 403). No CLOUD Act executive agreement with India was found. The 180-day logs must be kept "within the Indian jurisdiction" (CERT-In item (iv)). The privacy law note records that the Government may attach conditions to disclosure to foreign States (DPDP Rules r. 15).

## What MineDefender must build

- An intake check that separates a court summons or warrant, a written order of an officer in charge of a police station (BNSS s. 94), a Home Secretary direction (IT Act s. 69; 2009 Rules r. 3), a CERT-In direction (s. 70B(6)) and a DPDP r. 23 requisition, recording the signatory's office for each.
- A point of contact for CERT-In, which the 2022 Directions require every service provider and data centre to designate (item (iii)).
- A decision before deployment on the 180-day log duty (CERT-In item (iv)) and the 5-year subscriber record duty for cloud and data centre providers (item (v)): these conflict with "we keep nothing unless you ask" and may mean an Indian instance must keep logs the customer did not ask for. Flag for counsel; consider not deploying a hosted instance.
- A retention hold so that a customer's deletion request does not remove data that r. 8(3) or the CERT-In Directions require to be kept; the customer must be told this honestly. Nothing is deleted on a timer.
- A per-request audit record, and a delayed-notice queue: notify the customer unless the request is an interception direction (r. 24(3), r. 25) or carries a r. 23(2) non-disclosure requirement.
- Transparency counters by legal basis; no prohibition on aggregate reporting was found, but publication should be cleared by counsel.
- No decryption capability for customer-held keys: a decryption direction to an intermediary reaches only keys it controls (2009 Rules r. 13(3)), so customer-side encryption reduces what can be demanded.
- Minimisation: a s. 94 order reaches whatever is held, so holding less in the hosted copy reduces exposure, subject to the mandatory logs above.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in India.** If you choose the hosted copy, your connection records are held by us in India. Indian law allows a court, and also a police officer in charge of a police station acting by written order without a judge, to require us to produce records needed for an investigation. Government officials can also direct us to give access to or monitor data, and in those cases we are generally forbidden to tell you. Indian rules may require us to keep certain system logs for 180 days and some account records for longer, even if you ask us to delete them. We check every demand for the correct legal basis and hand over only what it covers.

**Your data in your home in India.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. The police can generally search your home with a court warrant, but Indian law also lets an investigating officer search without a warrant when he records in writing that waiting would cause undue delay. The authorities may also direct a person in charge of a computer to give access or decrypt.

## Open points and uncertainty

- BNSS and the Telecommunications Act 2023 were read in an unofficial reproduction, not the gazette. BNSS s. 103 (general search rules) and s. 105 were not read.
- Unverified: the Telecommunications (Procedures and Safeguards for Lawful Interception of Messages) Rules 2024; whether the Telecommunications Act reaches internet services that are not licensed telecom operators; the commencement date of s. 20.
- Unverified: the Intermediary Guidelines Rules 2021 duty to give information to government agencies within a fixed time (not read today).
- Unverified: IT Act s. 69B rules of 2009, and telecom licence conditions on interception equipment.
- The absence of a CLOUD Act agreement and of Budapest accession rests on secondary sources.
- Whether the CERT-In Directions apply to a small hosted service's own application records, rather than only its system logs, needs counsel.
