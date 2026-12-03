---
type: GovernmentAccessLaw
title: "Pakistan: government access to data"
description: "The Constitution protects the privacy of the home 'subject to law'; a court warrant is needed for content and traffic data under the cybercrime Act, but police may demand documents by written order and the Federal Government may authorise interception without a court."
jurisdiction: "Pakistan"
code: pk
region: Asia-Pacific
constitutional_home_protection: "limited (Art. 14(1), 'subject to law')"
constitutional_communications_secrecy: "no (no express article; Art. 14(1) covers dignity and privacy of home only)"
home_search_authority: "mixed: court warrant (CrPC 1898 s. 96; PECA 2016 s. 33(1)) or police officer without warrant (CrPC s. 165; PECA s. 33(2))"
home_search_warrantless_exceptions: "police search on recorded grounds where undue delay is feared (CrPC s. 165); gazetted officer for cyber terrorism offences, reported to court within 24 hours (PECA s. 33(2))"
provider_content_authority: "judge: court order for content data (PECA s. 34); officer's written notice for specific data at risk of loss, reported to court within 24 hours (PECA s. 31)"
provider_metadata_authority: "judge: retained traffic data produced on a court warrant (PECA s. 32(1))"
provider_subscriber_data_authority: "mixed: no specific rule found; court summons or written order of officer in charge of a police station (CrPC s. 94)"
hosted_service_in_scope: "yes: 'service provider' includes a person who processes or stores data on behalf of an electronic communication service or its users (PECA s. 2(xxviii)(c))"
interception_authority: "mixed: court for real-time collection (PECA s. 39); High Court judge warrant under the Investigation for Fair Trial Act 2013 (secondary); Federal Government authorisation under the Telecommunication (Re-organization) Act 1996 s. 54 (secondary)"
interception_capability_duty: "yes: licensed network operators, under monitoring regulations (secondary: Telenor legal overview 2017); none found for hosting services"
data_retention_mandate: "yes: specified traffic data, minimum one year, all service providers including non-licensees (PECA s. 32)"
intelligence_access_without_court: "yes: Federal Government may authorise any person to intercept calls or messages (PTRA 1996 s. 54, secondary)"
gag_order: "yes: court may require the fact of real-time collection to be kept confidential (PECA s. 39(4)); no general gag on production orders found"
notice_to_person: "not-required (no provision found)"
compelled_decryption: "both (PECA s. 35(1)(g): any person in possession of decryption information)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: widespread wiretapping and regulator-run recording systems open to intelligence agencies (Freedom House, Freedom on the Net 2024, C5)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Pakistan_2018?lang=en", "https://sja.gos.pk/assets/Updated_Laws/The%20Prevention%20of%20Electronic%20Crimes%20Act,%20Rules%20Final%20Index%20(%20Upto%20date%202025).pdf", "https://www.fmu.gov.pk/docs/laws/Code_of_criminal_procedure_1898.pdf", "https://www.telenor.com/binaries/esg/governance/handling-access-requests-from-authorities/Authority-Request-Legal-Overview_March-2017-pakistan.pdf", "https://freedomhouse.org/country/pakistan/freedom-net/2024", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://web.archive.org/web/2024id_/https://www.coe.int/en/web/octopus/-/pakistan"]
saved_text: []
tags: [government-access, pk, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Pakistan: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/pk_pakistan.md).

This note is a working summary for engineering and drafting, not legal advice.

## Plain summary

In Pakistan the cybercrime Act requires a court warrant before investigators can make a provider hand over stored content or retained traffic data, and a court order for real-time collection. There are wide side doors: a police station chief can demand any document by written order under the criminal procedure code, an investigator can require data by written notice when it may be lost and tell the court within twenty-four hours, and the Federal Government may authorise interception without a court for national security. A home is searched under a court warrant, but an investigating police officer may search without one when he records that delay would defeat the purpose. Every service provider, including one that only stores data for users, must retain traffic data for at least one year. Credible reports describe surveillance in practice going well beyond the written safeguards.

## Constitutional protection of the home and of communications

Art. 14(1): "The dignity of man and, subject to law, the privacy of home, shall be inviolable" (read in the Constitute Project text). The qualifier "subject to law" means ordinary legislation defines when the home may be entered; the article does not require a judge's order. No article protecting the secrecy of correspondence or communications was found. Art. 13(b) protects an accused against being compelled to be a witness against himself.

## Search and seizure in the home

- Code of Criminal Procedure 1898 (read in a copy published by the Financial Monitoring Unit): a court may issue a search warrant where a person will not produce a thing, where the holder is unknown, or for a general search (s. 96). A police officer making an investigation who has "reasonable grounds for believing" that something necessary may be found and "cannot in his opinion be otherwise obtained without undue delay" may search without a warrant after recording his grounds in writing (s. 165(1)).
- Prevention of Electronic Crimes Act 2016 (PECA; consolidated text to 2025 published by the Sindh Judicial Academy): the Court may issue a warrant to enter a specified place and search and seize any information system, data or device where there are "reasonable grounds to believe" it may be required for an investigation of an identified offence (s. 33(1)). For the cyber terrorism offence (s. 10), a gazetted officer may enter and search without a warrant where it "cannot be obtained without the apprehension of destruction, alteration or loss", and must inform the Court within twenty-four hours (s. 33(2)).
- The authorised officer must act with proportionality and seize whole systems only as a last resort (s. 35(2), (3)).

## Access to data held by a service provider

- **Scope.** "Service provider" includes a person who acts as a service provider for sending, receiving, storing or processing electronic communication, or who "processes or stores data on behalf of such electronic communication service or users of such service" (PECA s. 2(xxviii)). A hosted Tier 0 service is in scope.
- **Content.** On an officer's application showing reasonable grounds that "content data stored in an information system is reasonably required" for an investigation of an offence under the Act, the Court may, after recording reasons, order the person in control to provide the data or access (s. 34).
- **Traffic data.** Retained traffic data is provided "subject to production of a warrant issued by the Court" (s. 32(1)).
- **Preservation and expedited acquisition.** An authorised officer may by written notice require the person in control of an information system "to provide that data or to ensure that the data specified in the notice be preserved" for up to ninety days where it may be lost; the officer must tell the Court within twenty-four hours (s. 31(1) and proviso). This lets data be taken first and reviewed by a court afterwards.
- **General production power.** A court by summons, or an officer in charge of a police station by written order, may require any person to produce "any document or other thing" needed for an investigation (CrPC s. 94(1)). No subscriber-data rule was found, so this general power is the likely route.
- PECA powers are tied to offences under that Act; its investigation agency was changed by the 2025 amendment (Act II of 2025, noted in the consolidated text; the new agency provisions were not read).

## Interception and real-time collection

A Court may order real-time collection or recording of information "held by or passing through a service provider", carried out by a designated agency, for not more than seven days, extendable by the Court (PECA s. 39(1), (3)). Outside PECA, the Investigation for Fair Trial Act 2013 lets security agencies seek a judicial warrant to monitor communications (Freedom House; the Telenor overview cites ss. 4 to 8; Act not read). Section 54 of the Pakistan Telecommunication (Re-organization) Act 1996 lets the Federal Government "authorise any person to intercept calls or messages" in the interest of national security, and licensed operators must configure their networks to enable monitoring (Telenor Authority Request Legal Overview, March 2017, secondary; Act not read).

## Data retention duties

"A service provider shall, within its existing or required technical capability, retain its specified traffic data for a minimum period of one year or such period as the Authority may notify" (PECA s. 32(1)). An owner of an information system who is not a licensee and violates this commits an offence punishable with a fine up to ten million rupees (s. 32(3)). What counts as "specified" traffic data for a non-telecom service was not established. No court decision striking the duty down was found.

## Intelligence and national security access

The s. 54 power is executive and has no court step (secondary). Freedom House reports that telecom operators told the Islamabad High Court in March 2024 that the regulator has access to recording systems and can grant intelligence agencies access. No independent oversight body was identified.

## Secrecy, notice and transparency

The Court may require the designated agency to keep confidential the fact of real-time collection (s. 39(4)). A service provider who discloses personal data obtained while providing services, with intent to cause harm and "except when required by law", commits an offence (s. 41). No provision requiring notice to the person, and none forbidding or permitting transparency reports, was found.

## Compelled decryption and assistance

An authorised officer may "require any person who is in possession of decryption information of an information system, device or data under investigation to grant him access to such data, device or information system in unencrypted or decrypted intelligible format" (s. 35(1)(g)), and may require any person in charge of a system to give reasonable technical assistance (s. 35(1)(f)). This reaches providers and individuals.

## Cross-border requests

The Council of Europe Octopus country page (2024 Internet Archive copy) gives the Budapest Convention status as: NA (not a party). Pakistan is not listed as a party to the Budapest Convention (Wikipedia list; Council of Europe table unreachable). The US Department of Justice CLOUD Act page lists no agreement with Pakistan. PECA Chapter IV (s. 42) allows the Federal Government to cooperate with foreign governments; Freedom House reports that it permits data sharing with foreign agencies without adequate oversight.

## What MineDefender must build

- An intake check that distinguishes a court warrant or order (PECA ss. 32 to 34, 39), an authorised officer's written notice (s. 31, valid only for specified data at risk and to be reported to court within 24 hours) and a police written order (CrPC s. 94).
- A decision before deployment on the one-year traffic data retention duty (PECA s. 32), which applies to non-licensee service providers and conflicts with "we keep nothing unless you ask". Flag for counsel; it may mean no hosted instance should be deployed.
- A preservation function able to freeze specified data for up to ninety days (s. 31), which never deletes anything.
- A per-request audit record and customer notification by default, with a delayed-notice queue for real-time collection orders carrying a confidentiality direction (s. 39(4)).
- No stored customer keys: the decryption duty falls on whoever holds decryption information (s. 35(1)(g)).
- Transparency counters by legal basis.
- Minimisation of the hosted copy, since s. 34 and CrPC s. 94 reach whatever is held.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Pakistan.** If you choose the hosted copy, your connection records are held by us in Pakistan. Investigators generally need a court warrant or order to make us hand over your records, but the law also lets an investigating officer demand specific data by written notice when it might be lost, and lets a police station chief demand documents by written order. The Federal Government can authorise interception for national security without a court. Pakistani law requires service providers to keep traffic data for at least one year. We check each demand and hand over only what it covers, and we tell you unless a court forbids it.

**Your data in your home in Pakistan.** If you keep your records on a LocalDefender box at home, we hold nothing and cannot hand anything over. The police can generally search your home with a court warrant, but an investigating officer may search without one when he records in writing that waiting would cause undue delay. Anyone holding a password or key can be required to give access in readable form.

## Open points and uncertainty

- The Investigation for Fair Trial Act 2013 and the Pakistan Telecommunication (Re-organization) Act 1996 s. 54 were not read; statements rest on the Telenor 2017 overview and Freedom House. A reported 2024 notification authorising an intelligence agency under s. 54 is unverified.
- The Prevention of Electronic Crimes (Amendment) Act 2025 was seen only as footnotes in the consolidated text; the new investigation agency and authorities were not read.
- Whether metadata-only records of a hosted service are "specified traffic data" under s. 32 is not established.
- The CrPC copy is an unofficial consolidation; currency of s. 94, s. 96 and s. 165 was not separately confirmed.
