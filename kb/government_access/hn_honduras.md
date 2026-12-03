---
type: GovernmentAccessLaw
title: "Honduras: government access to data"
description: "Constitution arts. 99 and 100 protect the home and communications; a court authorises interception, but the interception law obliges every communication service provider to keep connection data for five years and to adapt its systems for interception."
jurisdiction: "Honduras"
code: hn
region: Americas
constitutional_home_protection: "yes (Constitution art. 99)"
constitutional_communications_secrecy: "yes (Constitution art. 100)"
home_search_authority: "unknown: Constitution art. 99 requires consent or an 'order from a competent authority'; the Código Procesal Penal was not read"
home_search_warrantless_exceptions: "urgency, to prevent the commission of or impunity for crimes, or to avoid grave injury to persons or damage to property (Constitution art. 99)"
provider_content_authority: "judge: Ley Especial sobre Intervención de las Comunicaciones Privadas (Decreto 243-2011) arts. 7, 40"
provider_metadata_authority: "judge: Decreto 243-2011 art. 40 (the judge orders information on incoming and outgoing calls and stored communications data to be supplied)"
provider_subscriber_data_authority: "unknown: not established from the text read"
hosted_service_in_scope: "likely: arts. 38 and 39 extend to 'any other company, institution or natural or legal entity' that provides communication services; whether hosting is a communication service is not defined in the text read"
interception_authority: "judge: Decreto 243-2011 arts. 7, 13 (court authorisation on request of the Ministerio Público or the Procuraduría General)"
interception_capability_duty: "yes: communication service companies must adapt their systems with the technical devices and staff needed to capture and divert communications (Decreto 243-2011 art. 38)"
data_retention_mandate: "yes: five years, telephone companies and any other entity providing communication services (Decreto 243-2011 art. 39)"
intelligence_access_without_court: "unknown: the interception unit sits under the national investigation and intelligence directorate (art. 33); the intelligence law was not read"
gag_order: "yes: the intervention procedure is reserved and confidential (Decreto 243-2011 arts. 5(3), 19)"
notice_to_person: "unknown"
compelled_decryption: "unknown (none found in the text read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Honduras_2013?lang=en", "https://camjol.info/index.php/LRD/article/download/1265/1092/4493", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://freedomhouse.org/country/honduras/freedom-world/2026"]
saved_text: [docs/government_access/hn/hn_decreto-243-2011-intervencion-comunicaciones_es.pdf]
tags: [government-access, hn, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Honduras: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/hn_honduras.md).

## Plain summary

In Honduras the Constitution protects the home and the privacy of communications, and a court must authorise the interception of communications. The interception law also places heavy duties on providers: every company that provides a communication service must keep the connection data of each user for five years and must adapt its systems so that interception can be carried out. If that duty applies to a hosting service like ours, it conflicts directly with our rule of keeping nothing unless the customer asks. The home may be searched without consent or order in urgent cases. The biggest caveats are that we could not read the criminal procedure code or the amendments made to the interception law in 2014 and 2017, and could not confirm whether the state of exception declared in December 2022 is still in force.

## Constitutional protection of the home and of communications

Art. 99: "The home is inviolable. No entrance or search may be made without the consent of the occupant or without order from a competent authority. Nevertheless, it may be searched, in case of urgency, to prevent the commission of or impunity from crimes, or to avoid grave injury to persons or damage to property"; except in urgency no search between 18:00 and 06:00. Art. 100: "Every person has the right to the inviolability and privacy of communication, specifically mail, telegrams and telephone conversations, except by judicial order" (English text on Constitute, version to 2013, read today). Note that art. 99 says "competent authority", not "judge".

## Search and seizure in the home

Not established beyond the Constitution. The Código Procesal Penal (Decreto 9-99-E) could not be opened today, so who signs a search order, the standard, and any rule for computers and stored data are unverified.

## Access to data held by a service provider

Ley Especial sobre Intervención de las Comunicaciones Privadas, Decreto 243-2011 (text as published in La Gaceta of 26 January 2012, reproduced in the Revista de Derecho of the national university, read today): for "information on incoming and outgoing calls of an identified telephone number, or information in an email or cellular device or SIM, or any other information or device in which information about communications is stored", the judge orders that it be supplied in printed and electronic form, and delivered to the interception unit (art. 40). Requests come only from the Ministerio Público or the Procuraduría General (art. 13), and an open investigation or case is a precondition (art. 14).

## Interception and real-time collection

The court may authorise interception in investigations by the Ministerio Público, the police or another competent authority (art. 7), weighing gravity, usefulness and proportionality (art. 8), for periods of up to three months, renewable. Execution belongs to the Unidad de Intervención de Comunicaciones, which "shall depend on the National Directorate of Investigation and Intelligence, a dependency of the National Defence and Security Council" (art. 33). Companies and institutions that provide communication services "or any other natural or legal entity engaged in this type of commercial activity" must give all material, technical and human facilities and "are obliged to adapt to their system the technical devices and human resources necessary for the capture and diversion of communications" (art. 38).

## Data retention duties

Art. 39: telephone companies "are obliged to keep the data of all the connections of each user for the term of five (5) years", including numbers, duration, time and, for mobiles, location. "This obligation is applicable to any other company, institution or any other natural or legal entity that provides communication service." Non-compliance is punished with fines of 5,000 to 10,000 minimum salaries and cancellation of the licence. The law also requires the regulator to keep a register of internet providers and users assigned public IP addresses.

## Intelligence and national security access

Not established. The placing of the interception unit under an intelligence directorate (art. 33) means the same body serves criminal investigation and intelligence; the intelligence law was not read.

## Secrecy, notice and transparency

The procedure is reserved and the information "strictly confidential" (arts. 5(3), 19). No notice duty or transparency rule was found.

## Compelled decryption and assistance

None found beyond art. 38.

## Cross-border requests

Honduras does not appear on the Council of Europe list of Parties, signatories or invited states to the Budapest Convention (archived list of 14 August 2026). No CLOUD Act agreement was found.

## What MineDefender must build

- Retention conflict, flagged: Decreto 243-2011 art. 39 requires any entity providing a communication service to keep every user's connection data for five years, with licence cancellation for non-compliance. Unless counsel confirms that a hosted metadata store is not a "communication service", this conflicts with "we keep nothing unless you ask" and argues against deploying an instance in Honduras.
- Capability duty, flagged: art. 38 would require adapting our systems for interception if we are covered.
- Intake check that any demand is a written, reasoned court authorisation requested by the Ministerio Público or the Procuraduría General (arts. 5, 7, 13, 40).
- A confidentiality hold and delayed-notice queue, because the procedure is reserved (art. 19).
- Per-request audit record and transparency counters, subject to counsel confirming that publishing aggregate numbers is lawful.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the criminal procedure code rules on who may order a home search and a seizure of records; the 2014 and 2017 amendments to the interception law; whether the five-year retention duty and the interception-capability duty apply to a hosting service; and whether the state of exception suspending constitutional guarantees is in force.

## Open points and uncertainty

- Decreto 243-2011 was read as originally published in 2012. A search-result summary of a La Tribuna column of 27 June 2026 (not opened) treats the law as still in force; reported amendments by Decretos 19-2014 and 71-2017 were not read.
- Unverified: Código Procesal Penal provisions; the state of exception first declared in December 2022 and its current status (the Freedom in the World 2026 page opened today did not address it); intelligence law; any cybercrime or cybersecurity law.
- The Freedom in the World 2026 page scores judicial independence 1 out of 4 without narrative; no practice report on surveillance was read, so "none-reported" means none was found in the pages opened.
