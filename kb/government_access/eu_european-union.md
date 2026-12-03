---
type: GovernmentAccessLaw
title: "European Union: government access to data"
description: "The Charter protects home, communications and personal data; who may search a home or compel a hosted copy is national law, but from 18 August 2026 a judicial authority of another member state can order an in-scope provider directly under Regulation (EU) 2023/1543."
jurisdiction: "European Union"
code: eu
region: Europe
constitutional_home_protection: "yes (Charter Art. 7; ECHR Art. 8 via Charter Art. 52(3))"
constitutional_communications_secrecy: "yes (Charter Art. 7; personal data Art. 8)"
home_search_authority: "mixed: national law of each member state; no EU instrument authorises a home search"
home_search_warrantless_exceptions: "national law; for access to data on a seized device the CJEU requires prior review by a court or independent body except in duly justified urgency (C-548/21)"
provider_content_authority: "judge: Regulation (EU) 2023/1543 Art. 4(2) for cross-border orders (judge, court or investigating judge); domestic orders are national law"
provider_metadata_authority: "judge: Regulation (EU) 2023/1543 Art. 4(2) for traffic data; a prosecutor is enough only for data sought solely to identify the user (Art. 4(1))"
provider_subscriber_data_authority: "mixed: Regulation (EU) 2023/1543 Art. 4(1) (judge, court, investigating judge or public prosecutor)"
hosted_service_in_scope: "likely: Regulation (EU) 2023/1543 Art. 3(3)(c)(ii) covers information society services that store data for users where storage is a defining component"
interception_authority: "mixed: national law; cross-border via the European Investigation Order, Directive 2014/41/EU Arts. 30-31"
interception_capability_duty: "unknown: no general EU duty found; national telecom law decides"
data_retention_mandate: "struck-down (Directive 2006/24/EC annulled by CJEU, C-293/12, 8 April 2014; no EU-wide mandate today)"
intelligence_access_without_court: "unknown: national law; the CJEU requires court or independent-body review of general retention instructions for national security (C-511/18)"
gag_order: "yes: the addressee of a European Production Order must not inform the person concerned (Regulation (EU) 2023/1543 Annex I, Art. 13(4))"
notice_to_person: "required-after (Regulation (EU) 2023/1543 Art. 13(1)-(2): by the issuing authority, may be delayed, restricted or omitted)"
compelled_decryption: "no (Regulation (EU) 2023/1543 recital 20: no obligation on providers to decrypt; national law may differ)"
budapest_convention: no
cloud_act_agreement: negotiating
practice_gap: "reported: most member states had not transposed Directive (EU) 2023/1544 by mid-2026 and the Commission opened proceedings against 22 of them (Atlantic Council, August 2026)"
confidence: high
read_depth: mixed
sources: ["https://publications.europa.eu/resource/celex/32023R1543", "https://publications.europa.eu/resource/celex/32023L1544", "https://publications.europa.eu/resource/celex/32014L0041", "https://publications.europa.eu/resource/celex/32016L0680", "https://publications.europa.eu/resource/celex/32002L0058", "https://publications.europa.eu/resource/celex/12016P%2FTXT", "https://publications.europa.eu/resource/celex/62012CJ0293", "https://publications.europa.eu/resource/celex/62015CJ0203", "https://publications.europa.eu/resource/celex/62018CJ0511", "https://publications.europa.eu/resource/celex/62017CJ0623", "https://publications.europa.eu/resource/celex/62018CJ0746", "https://publications.europa.eu/resource/celex/62020CJ0140", "https://publications.europa.eu/resource/celex/62019CJ0793", "https://publications.europa.eu/resource/celex/62021CJ0470", "https://publications.europa.eu/resource/celex/62022CJ0178", "https://publications.europa.eu/resource/celex/62021CJ0548", "https://publications.europa.eu/resource/celex/32023D0436", "https://publications.europa.eu/resource/celex/22016A1210%2801%29", "https://publications.europa.eu/resource/celex/22003A0719%2802%29", "https://home-affairs.ec.europa.eu/policies/internal-security/lawful-access-data/data-retention_en", "https://home-affairs.ec.europa.eu/policies/internal-security/cybercrime/international-cooperation-against-cybercrime_en", "https://www.atlanticcouncil.org/in-depth-research-reports/issue-brief/sovereignty-without-borders-decoding-the-transatlantic-digital-relationship-at-a-time-of-change/"]
saved_text: []
tags: [government-access, eu, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# European Union: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/eu_european-union.md).

This note is the shared EU layer. The notes for each member state link here and add the
national rules. It is research, not legal advice.

## Plain summary

The EU itself does not search homes or serve orders on companies: police, prosecutors and courts of the member states do, under national law. EU law sets limits on them (the Charter of Fundamental Rights and the Court of Justice's case law) and gives them cross-border tools. The most important tool for a hosted copy is new: since 18 August 2026 a judge in one member state can order a provider in another member state to hand over stored data within 10 days, or within 8 hours in an emergency, without going through the provider's own courts. A provider that receives such an order is not allowed to tell the customer; telling the customer is the job of the authority that issued it, and that authority may delay it. None of these EU tools reaches into a home: data kept only on a box in the customer's home can be obtained only by a search under the national law of the country where the home is. The biggest caveat is that the EU layer is a floor and a set of channels, so the real answer for a given instance is always in the national note.

## Constitutional protection of the home and of communications

Read in the consolidated Charter text (primary):

- Charter Art. 7: "Everyone has the right to respect for his or her private and family life, home and communications."
- Charter Art. 8: right to protection of personal data; processing "on the basis of the consent of the person concerned or some other legitimate basis laid down by law"; control by an independent authority.
- Charter Art. 47: right to an effective remedy before an independent and impartial tribunal.
- Charter Art. 52(1): any limitation must be provided for by law, respect the essence of the right, and be necessary and proportionate. Art. 52(3): where a Charter right corresponds to a right in the European Convention on Human Rights, its meaning and scope are the same, and EU law may give more.

ECHR Art. 8 (private life, home, correspondence) is therefore the minimum content of Charter Art. 7. The ECHR text and Strasbourg case law were not opened today (the Council of Europe site refused automated access), so nothing more is stated about them here.

The Charter binds member states only when they implement EU law (Art. 51, not re-read today). A purely national home search is governed by the national constitution and the ECHR.

## Search and seizure in the home

No EU instrument authorises a home search. It is national criminal procedure. Two EU-level points matter:

- In C-548/21 (Bezirkshauptmannschaft Landeck, Grand Chamber, 4 October 2024, operative part read) the Court held that the Law Enforcement Directive (EU) 2016/680, read with Charter Arts. 7, 8 and 52(1), allows police access to data on a seized mobile phone for offences in general only if national rules define the offences with sufficient precision, respect proportionality, and make access "except in duly justified cases of urgency, subject to prior review by a judge or an independent administrative body". The person must be told the grounds once that no longer endangers the investigation (Arts. 13 and 54 of that Directive with Charter Art. 47). The same reasoning is likely to apply to a seized home device such as a LocalDefender box, but the Court has not said so in terms.
- Another member state can ask for a search through a European Investigation Order (Directive 2014/41/EU). It is executed by the authorities of the state where the home is, under that state's own procedure, which "may require a court authorisation in the executing State" (Art. 2(d), read).

## Access to data held by a service provider

**Domestic orders** (an authority ordering a provider in its own country) are national law; see each member state note.

**Cross-border orders: Regulation (EU) 2023/1543** (read in full where cited). It applies from 18 August 2026 (Art. 34(2)). Ireland takes part (recital 100); Denmark does not (recital 101).

- Who is covered (Art. 3(3)): providers of electronic communications services; domain name and IP numbering services; and "other information society services" that "enable their users to communicate with each other" or "make it possible to store or otherwise process data on behalf of the users to whom the service is provided, provided that the storage of data is a defining component of the service provided to the user". Financial services are excluded. A hosted copy of a customer's connection records is storage on behalf of the user, so Tier 0 is likely covered; this is our reading, not a ruling.
- "Offering services in the Union" needs an establishment in a member state, a significant number of users there, or targeting (Art. 3(4)).
- Data categories (Art. 3(9)-(12)): subscriber data; "data requested for the sole purpose of identifying the user" (IP address, port, time stamp); traffic data (source, destination, time, duration, size, log-in and log-off); content data. The records MineDefender holds about a customer's devices and the hosts they contacted are not subscriber or traffic data about MineDefender's own service; they are data the customer stores with us, so they fall in the residual category, content data (Art. 3(12)). Our own account and log-in records are subscriber and traffic data.
- Who may issue (Art. 4): for subscriber data and identification-only data, a judge, court, investigating judge or public prosecutor; for traffic and content data, only a judge, court or investigating judge; another investigating authority may issue only with validation by those. A preservation order may be issued or validated by a prosecutor. In an emergency a subscriber-data or preservation order may issue first and be validated within 48 hours (Art. 4(5)).
- Conditions (Art. 5): necessary and proportionate, and only if a similar order could be made in a similar domestic case. Traffic and content orders only for offences punishable by a maximum of at least three years' custody, or listed cyber, child-abuse, payment-fraud and terrorism offences. The order goes to the controller; it may go to a processor only if the controller cannot be found or addressing it would harm the investigation (Art. 5(6)).
- Deadlines (Art. 10): preserve at once; produce within 10 days; in an emergency within 8 hours. For traffic and content data the issuing authority must notify the authority of the provider's state at the same time, unless the offence and the person are both in the issuing state (Art. 8); that authority has 10 days (96 hours in an emergency) to raise a ground for refusal such as immunity, press freedom, manifest breach of a fundamental right, ne bis in idem or lack of dual criminality (Art. 12).
- Preservation (Art. 11): preserve without undue delay; the duty lapses after 60 days unless a production request is confirmed; one 30-day extension.
- Penalties (Art. 15): member states must be able to impose up to 2 % of worldwide annual turnover.
- Conflict with third-country law: reasoned objection and court review (Art. 17).

**Directive (EU) 2023/1544** (read): providers offering services in the Union must designate an establishment or appoint a legal representative to receive these orders, European Investigation Orders and national orders. Member states had to transpose by 18 February 2026 (Art. 7); providers already active on that date had to designate by 18 August 2026, and new providers within six months of starting (Art. 3(6)). It does not apply to a provider established in a single member state that offers services exclusively in that state (Art. 1(5)). Contact details go to the national central authority and are published on the European Judicial Network site (Art. 4).

## Interception and real-time collection

The Regulation covers only data already stored when the certificate arrives (Art. 3(8)); it gives no power to intercept. Cross-border interception runs through the European Investigation Order (Directive 2014/41/EU Arts. 30-31, headings read), executed under national law. Ireland and Denmark are not bound by that Directive (recitals 44 and 45, read). Whether a provider must build interception capability is national law.

## Data retention duties

There is no EU retention mandate. The Data Retention Directive 2006/24/EC was declared invalid in Digital Rights Ireland (C-293/12 and C-594/12, 8 April 2014). The ePrivacy Directive 2002/58/EC Art. 15(1) lets member states restrict confidentiality by measures that are "necessary, appropriate and proportionate", including "retention of data for a limited period". The Court of Justice has read that provision narrowly (operative parts read):

- Tele2 Sverige and Watson (C-203/15 and C-698/15, 21 December 2016): no general and indiscriminate retention of all traffic and location data for fighting crime; access only for serious crime, with prior review by a court or independent administrative authority.
- Privacy International (C-623/17, 6 October 2020): the same limits apply when a state makes providers send data in bulk to intelligence agencies.
- La Quadrature du Net (C-511/18, C-512/18 and C-520/18, 6 October 2020), confirmed in G.D. v Commissioner of An Garda Siochana (C-140/20, 5 April 2022) and SpaceNet (C-793/19 and C-794/19, 20 September 2022). Permitted: general retention for a limited, renewable period when there is a serious, genuine and present or foreseeable threat to national security, under review by a court or independent body; targeted retention by category of person or geography; general retention of IP addresses assigned to the source of a connection, for a period limited to what is strictly necessary; general retention of civil identity data; and expedited retention (a "quick freeze") of data a provider already has, by a decision subject to judicial review.
- Prokuratuur (C-746/18, 2 March 2021): a public prosecutor who directs the investigation cannot be the one who authorises access to traffic and location data. C-140/20 says the same of a police officer.
- La Quadrature du Net II, "Hadopi" (C-470/21, Full Court, 30 April 2024): access to the civil identity behind an IP address is allowed for offences in general, without prior court review, if the data are kept in a "genuinely watertight" separation from other data.
- Procura della Repubblica di Bolzano (C-178/22, 30 April 2024): a statutory threshold of offences carrying at least three years is acceptable if the court may still refuse access for an offence that is manifestly not serious.

All of these concern "publicly available electronic communications services" (ePrivacy Directive Art. 3, read). A hosted records service is not obviously such a service, so this case law protects our customers' data held by their internet provider more directly than it protects the hosted copy. The Commission began an impact assessment on new retention rules in May 2025 and its page says "no EU-wide legal framework exists in this area"; no proposal was found on that page today.

## Intelligence and national security access

National security remains the responsibility of each member state, but when a state makes a provider retain or hand over data, EU law applies (C-623/17). The oversight body is national. See the member state notes.

## Secrecy, notice and transparency

Under the Regulation the provider must keep the order confidential (Art. 13(4)) and the certificate form states: "The addressee shall in any event refrain from informing the person whose data are being requested" (Annex I, read). The issuing authority must inform the person "without undue delay" but may delay, restrict or omit this on the grounds in Art. 13(3) of Directive (EU) 2016/680 (Regulation Art. 13(1)-(2)). The person has a remedy before a court of the issuing state (Art. 18). Where we act as a processor for a business customer we must tell that controller unless the issuing authority asks us not to (Art. 5(7)). Nothing read today forbids publishing aggregate counts of orders received.

## Compelled decryption and assistance

Recital 20 of the Regulation: it "should not lay down any obligation for service providers to decrypt data"; encrypted data must be handed over as they are. National law may still contain key-disclosure duties; see the member state notes.

## Cross-border requests

- **Budapest Convention**: the EU is not a party; member states are. Council Decision (EU) 2023/436 of 14 February 2023 (read) authorised member states to ratify the Second Additional Protocol. A Council of Europe leaflet of July 2026, seen only as a search summary, reports 82 parties to the Convention and Ireland as signed but not ratified.
- **United States**: the EU-US Mutual Legal Assistance Agreement (OJ L 181, 19.7.2003) and the "Umbrella Agreement" on protection of personal information exchanged for law enforcement (OJ L 336, 10.12.2016) exist (titles read, articles not re-read). There is no EU-US agreement under the US CLOUD Act: the Commission's page says negotiations "started in September 2019", "resumed in March 2023 and are currently on hold".
- **UN Convention against Cybercrime**: the Commission's page says the EU signed on 25 October 2025 and the Council authorised conclusion on 4 June 2026.
- **Disclosure to non-EU authorities**: GDPR Art. 48 limits it; see the [privacy law note](../privacy_law/eu_european-union.md).

## What MineDefender must build

- A legal-process intake that recognises an EPOC (Annex I) and EPOC-PR (Annex II), checks that the issuing or validating authority is of the rank Art. 4 requires for the data category asked for, and starts a clock: 10 days, or 8 hours for emergencies (Regulation (EU) 2023/1543 Arts. 4, 9, 10).
- A check, for any order seeking traffic or content data, of whether the authority of our own member state was notified, and a hold on transmission until its 10 days have run or it confirms no objection (Arts. 8, 10(2)).
- A preservation function that freezes a named customer's data on receipt of an EPOC or EPOC-PR and releases the freeze after 60 days (plus one 30-day extension) unless a production request is confirmed (Arts. 10(1), 11). A freeze is not deletion, and releasing it only returns the data to the customer's control, so this does not conflict with the owner rule that we delete only on the customer's request.
- A designated establishment (or legal representative) with a notified contact point and working language, registered with the national central authority, for any deployment that serves users in more than one member state (Directive (EU) 2023/1544 Arts. 3-4); a single-state instance offered only in that state is outside the Directive (Art. 1(5)).
- A per-request audit record: certificate, authority, data category, legal basis cited, what was sent, when, and any Annex III objection raised (Regulation Art. 10(5)-(8)).
- A no-notice rule for EPOCs: the system must not notify the customer, and should log that notice is the issuing authority's duty (Annex I; Art. 13).
- Transparency counters by country and data category; nothing read forbids publishing them.
- No decryption capability is required by the Regulation (recital 20), so storing the hosted copy encrypted under a key only the customer holds lawfully limits what we can produce to ciphertext plus our own account data. National key-disclosure laws must be checked per instance.
- Because the Regulation reaches only data "stored by or on behalf of a service provider" (Art. 3(8)), records kept only on the customer's LocalDefender box are outside it.
- No EU law obliges a service like ours to retain data; a national retention law aimed at telecom operators should be checked per instance.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in the European Union.** If you choose the hosted copy, we hold your connection records for you. A court or prosecutor in the country where the instance runs can order us to hand them over under that country's law, which we describe for each country. In addition, since 18 August 2026 a judge in another EU country (not Denmark) can generally order us directly to preserve your records and to hand them over within 10 days, or within 8 hours in an emergency involving danger to life. For your stored records this needs a judge and an offence that carries at least three years in prison or one of a short list of offences. We are not allowed to tell you about such an order. The authority that issued it must tell you, but it may delay doing so while the investigation runs. We check every order, refuse those that are not valid, and count them in our transparency report.

**Your data in your home in the European Union.** If you use LocalDefender, your records stay on the box in your home and we hold no copy. None of the EU cross-border orders described above can be used against a box in your home, and we have nothing to hand over. The authorities can generally reach those records only by searching your home under the law of your country, which we describe for each country.

## Open points and uncertainty

- Unverified: whether the decentralised IT system under Regulation Arts. 19-25 is in operation, and from what date its use is mandatory (Art. 34(2) ties it to the implementing acts, not opened).
- Unverified: which member states have transposed Directive (EU) 2023/1544 as of today. The 22 infringement proceedings are reported by a think-tank paper, not checked against the Commission's register.
- Unverified: whether the Commission has tabled a data retention proposal since its web page was last updated.
- Not read today: ECHR Art. 8 and Strasbourg case law; Charter Art. 51; the articles of the EU-US agreements; GDPR Art. 48; the full reasoning (as opposed to the operative parts) of the judgments.
- Our classification of the hosted records as "content data" and of Tier 0 as a covered service is an interpretation of Art. 3 and has not been tested.
- The Budapest Convention status table could not be opened (HTTP 403).
