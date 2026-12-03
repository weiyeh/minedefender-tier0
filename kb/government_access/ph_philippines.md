---
type: GovernmentAccessLaw
title: "Philippines: government access to data"
description: "A judge's warrant on probable cause protects the home and communications; a judge-signed cybercrime warrant is needed to make a provider disclose, but providers must keep traffic and subscriber data for six months."
jurisdiction: "Philippines"
code: ph
region: Asia-Pacific
constitutional_home_protection: "yes (1987 Constitution Art. III s 2)"
constitutional_communications_secrecy: "yes (Art. III s 3(1))"
home_search_authority: "judge: Constitution Art. III s 2; Rules of Court Rule 126 s 4; Rule on Cybercrime Warrants s 6.1"
home_search_warrantless_exceptions: "search incident to lawful arrest (Rule 126 s 13); other case-law exceptions such as consent not read today"
provider_content_authority: "judge: RA 10175 s 14, s 15; Rule on Cybercrime Warrants ss 4.2, 6.1"
provider_metadata_authority: "judge: RA 10175 s 14; Rule on Cybercrime Warrants s 4.2 (Warrant to Disclose Computer Data)"
provider_subscriber_data_authority: "judge: RA 10175 s 14 (cybercrime warrant); mixed for mobile numbers: RA 11934 s 10 (subpoena by a competent authority)"
hosted_service_in_scope: "yes: RA 10175 s 3(n) covers any entity that 'processes or stores computer data on behalf of' users of a communication service, and s 14 binds 'any person or service provider'"
interception_authority: "judge: RA 4200 s 3; Rule on Cybercrime Warrants s 5.2; Court of Appeals under RA 11479 ss 16-17"
interception_capability_duty: "unknown: RA 10175 s 12 duty to assist real-time collection was struck down; no capability mandate found"
data_retention_mandate: "yes: 6 months for traffic data and subscriber information, all service providers (RA 10175 s 13; Rule on Cybercrime Warrants s 3.1)"
intelligence_access_without_court: "no: surveillance under the Anti-Terrorism Act needs a written order of the Court of Appeals (RA 11479 ss 16-17); no separate intelligence statute found"
gag_order: "yes: a provider ordered to preserve must keep the order and its compliance confidential (RA 10175 s 13); Anti-Terrorism Act orders are classified (RA 11479 s 18)"
notice_to_person: "required-after (Rule on Cybercrime Warrants s 5.6: within 30 days after the return on an interception warrant)"
compelled_decryption: "individual (RA 10175 s 15: any person with knowledge of the system may be ordered to provide necessary information under a search warrant)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom House FOTN 2024 reports growing surveillance budgets, purchases of interception equipment and admitted wiretapping of politicians"
confidence: high
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Philippines_1987?lang=en", "https://lawphil.net/statutes/repacts/ra2012/ra_10175_2012.html", "https://lawphil.net/judjuris/juri2014/feb2014/gr_203335_2014.html", "https://lawphil.net/courts/rules/rc_110-127_crim.html", "https://limnestor.github.io/Justitia/am171103sc.html", "https://lawphil.net/statutes/repacts/ra1965/ra_4200_1965.html", "https://lawphil.net/statutes/repacts/ra2020/ra_11479_2020.html", "https://lawphil.net/statutes/repacts/ra2022/ra_11934_2022.html", "https://freedomhouse.org/country/philippines/freedom-net/2024", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ph, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Philippines: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ph_philippines.md).

## Plain summary

The Philippine Constitution requires a judge's warrant, issued on probable cause, to search a home, and protects the privacy of communications. To get the hosted copy from us, law enforcement must first obtain a cybercrime warrant signed by a judge; we then have 72 hours to disclose. The Supreme Court struck down the power to collect traffic data in real time without a warrant. The biggest caveat is a retention rule: the Cybercrime Prevention Act says service providers must preserve traffic data and subscriber information for at least six months, and must keep preservation orders confidential.

## Constitutional protection of the home and of communications

1987 Constitution, Art. III (primary):

- s 2: the right "to be secure in their persons, houses, papers, and effects against unreasonable searches and seizures of whatever nature and for any purpose shall be inviolable, and no search warrant ... shall issue except upon probable cause to be determined personally by the judge" after examination under oath, "particularly describing the place to be searched and the persons or things to be seized".
- s 3(1): "The privacy of communication and correspondence shall be inviolable except upon lawful order of the court, or when public safety or order requires otherwise as prescribed by law."

## Search and seizure in the home

Rules of Court, Rule 126 s 4 (primary): a search warrant issues only "upon probable cause in connection with one specific offense to be determined personally by the judge". Section 13 allows a search of a lawfully arrested person without a warrant. For computers, the Supreme Court's Rule on Cybercrime Warrants, A.M. No. 17-11-03-SC (read in an unofficial full-text copy), s 6.1 creates the Warrant to Search, Seize and Examine Computer Data; s 2.5 limits every cybercrime warrant to 10 days, extendable once by 10 days. Republic Act (RA) 10175 s 18: evidence "procured without a valid warrant or beyond the authority of the same shall be inadmissible".

## Access to data held by a service provider

Cybercrime Prevention Act of 2012, RA 10175 (primary):

- s 3(n): "service provider" is any entity giving users the ability to communicate by a computer system, and "any other entity that processes or stores computer data on behalf of such communication service or users of such service". A hosted metadata store fits the second limb.
- s 14: law enforcement authorities, "upon securing a court warrant, shall issue an order requiring any person or service provider to disclose or submit subscriber's information, traffic data or relevant data in his/its possession or control within seventy-two (72) hours".
- Rule on Cybercrime Warrants s 4.2: the Warrant to Disclose Computer Data is "signed by a judge". The same warrant covers subscriber information, traffic data and other relevant data.
- s 13: content data is preserved for 6 months from receipt of a preservation order from law enforcement, extendable once by 6 months; no court is involved at the preservation stage.
- s 20: non-compliance with an order is punished as obstruction of justice, with imprisonment or a fine of PHP 100,000 for each instance.
- SIM Registration Act, RA 11934 s 10: telecommunication entities disclose SIM registration data "only upon the issuance of a subpoena by a competent authority" based on a sworn complaint. This binds telecom entities, not us.

## Interception and real-time collection

RA 10175 s 12 let law enforcement collect traffic data in real time "with due cause". In Disini v. Secretary of Justice, G.R. No. 203335 (11 February 2014) the Supreme Court declared s 12 "VOID for being UNCONSTITUTIONAL" (primary: dispositive portion read). Interception of computer data now needs a Warrant to Intercept Computer Data (Rule on Cybercrime Warrants s 5.2). The Anti-Wiretapping Law, RA 4200 s 3, allows wiretapping only by a peace officer "authorized by a written order of the Court" for listed offences. The Anti-Terrorism Act of 2020, RA 11479 ss 16-17, 19, allows surveillance and interception "upon a written order of the Court of Appeals" for up to 60 days.

## Data retention duties

RA 10175 s 13 (primary): "The integrity of traffic data and subscriber information relating to communication services provided by a service provider shall be preserved for a minimum period of six (6) months from the date of the transaction." Rule on Cybercrime Warrants s 3.1 restates it as "kept, retained, and preserved". Section 17 (and Rule s 8.1) adds that on expiry of the periods providers "shall immediately and completely destroy the computer data subject of a preservation and examination". The Supreme Court upheld s 13 and s 17 in Disini (secondary for the reasoning: the list of valid provisions was not read line by line). This is a direct tension with a service that keeps nothing unless the customer asks, and s 17 is in tension with the owner rule that we never delete on a timer.

## Intelligence and national security access

No statute giving an intelligence service access without a court was found. The Anti-Terrorism Act route runs through the Court of Appeals (RA 11479 s 17), and the order and application are "classified information" (s 18).

## Secrecy, notice and transparency

RA 10175 s 13: "The service provider ordered to preserve computer data shall keep confidential the order and its compliance." No equivalent clause was read for a disclosure warrant. Rule on Cybercrime Warrants s 5.6: within 30 days of the return on an interception warrant the officer must notify the person whose communications or data were intercepted, who may challenge it within 10 days. Nothing found prohibits transparency reporting.

## Compelled decryption and assistance

RA 10175 s 15: under a search warrant, law enforcement "may order any person who has knowledge about the functioning of the computer system and the measures to protect and preserve the computer data therein to provide, as is reasonable, the necessary information". No general key-disclosure or encryption-licensing rule was found.

## Cross-border requests

The Philippines is listed among the parties to the Budapest Convention (secondary: Wikipedia list as of May 2026; the Council of Europe page refused access). Status under the Second Additional Protocol was not established. No CLOUD Act agreement (US Department of Justice page). Rule on Cybercrime Warrants s 2.8: warrants for providers outside the Philippines are served through the Department of Justice Office of Cybercrime. RA 10175 s 21 claims jurisdiction where any element is committed with a computer system in the country.

## What MineDefender must build

- An intake check that a disclosure order from law enforcement is accompanied by a Warrant to Disclose Computer Data signed by a judge and still within its 10-day life (RA 10175 s 14; Rule ss 2.5, 4.2).
- A 72-hour response clock (RA 10175 s 14).
- A preservation-order workflow: freeze the named data for 6 months, extendable once, and keep the order confidential (RA 10175 s 13), with a delayed-notice queue for the customer.
- Legal review before deployment of the 6-month minimum preservation of traffic data and subscriber information (s 13) and the destruction duty (s 17): on its face s 13 conflicts with "we keep nothing unless you ask", and s 17 conflicts with the owner rule against deleting on a timer. This may mean an instance should not be deployed here until counsel confirms whether Tier 0 is a "service provider" for s 13.
- Customer notification for disclosure warrants by default, since no gag was found for them; counsel to confirm.
- A per-request audit record and transparency counters by warrant type.
- No interception capability is required; refuse any real-time collection request without a judge's warrant (Disini; Rule s 5.2).
- Minimising the hosted copy reduces what a warrant can reach, but does not remove the s 13 question.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in the Philippines.** Philippine law generally requires law enforcement to obtain a warrant signed by a judge before we can be ordered to disclose your connection records or account details. When we receive a valid order we must respond within 72 hours. Law enforcement may also order us to preserve specified data for six months and to keep that order confidential, so we may not be able to tell you at that stage. The Cybercrime Prevention Act also contains a rule that service providers preserve traffic data and subscriber information for at least six months; we will tell you clearly how that rule applies to this service before you use it.

**Your data in your home in the Philippines.** The Constitution protects your home and your communications. A search of your home or your computer generally requires a warrant issued by a judge on probable cause, describing what is to be searched. Exceptions exist, for example a search of a person lawfully arrested. Evidence taken without a valid warrant is generally inadmissible.

## Open points and uncertainty

- Whether Tier 0 is a "service provider" bound by the 6-month rule in RA 10175 s 13: needs counsel.
- The Rule on Cybercrime Warrants was read in an unofficial copy; the Supreme Court PDF could not be downloaded today. Any amendment after 2018 is unverified.
- Implementing Rules and Regulations of RA 10175 (2015) not read.
- Case-law exceptions to the warrant requirement (consent, plain view, exigency) not read today.
- Second Additional Protocol status; date of accession to the Budapest Convention: unverified.
- No search confirmed legislative changes in 2025-2026.
