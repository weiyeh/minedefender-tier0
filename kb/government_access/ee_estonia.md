---
type: GovernmentAccessLaw
title: "Estonia: government access to data"
description: "The Constitution protects the home and makes exceptions to message confidentiality depend on a court; a home search generally needs a judge's warrant, traffic data from telecom companies needs a judge, and investigators' orders to any other holder of records are binding without a court."
jurisdiction: "Estonia"
code: ee
region: Europe
constitutional_home_protection: "yes (Constitution Art. 33)"
constitutional_communications_secrecy: "yes (Constitution Art. 43)"
home_search_authority: "judge: Code of Criminal Procedure s. 91(2) (pre-trial investigation judge or court, on the prosecutor's application)"
home_search_warrantless_exceptions: "prosecutor's warrant for listed offences where the suspect uses the premises (s. 91(3)); urgency on the prosecutor's authorisation (s. 91(5)); both reviewed by the judge the next working day (s. 91(6))"
provider_content_authority: "mixed: Code of Criminal Procedure s. 215 (orders of investigative authorities and the Prosecutor's Office bind everyone); search under s. 91"
provider_metadata_authority: "judge: Code of Criminal Procedure s. 90-1(2) (pre-trial investigation judge on the prosecutor's application), for electronic communications undertakings"
provider_subscriber_data_authority: "police: Code of Criminal Procedure s. 90-1(1) (any proceedings authority), for electronic communications undertakings"
hosted_service_in_scope: "likely: s. 215 binds everyone; s. 90-1 and the Electronic Communications Act address communications undertakings only"
interception_authority: "mixed: Code of Criminal Procedure chapter on covert operations (Prosecutor's Office or pre-trial investigation judge, depending on the operation); Constitution Art. 43 requires court authorisation for exceptions to message confidentiality"
interception_capability_duty: "yes: communications undertakings must give surveillance agencies and security authorities access to the network (Electronic Communications Act s. 113)"
data_retention_mandate: "yes: one year, communications undertakings (Electronic Communications Act s. 111-1(4)); compatibility with CJEU case law not confirmed"
intelligence_access_without_court: "unknown: the Security Authorities Act was not read"
gag_order: "unknown"
notice_to_person: "required-after (Code of Criminal Procedure, covert operations notification section; the Prosecutor's Office may authorise non-notification)"
compelled_decryption: "unknown"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Estonia_2015?lang=en", "https://www.riigiteataja.ee/en/tolge/xml/525062026001", "https://www.riigiteataja.ee/en/tolge/xml/509092026002", "https://publications.europa.eu/resource/celex/62018CJ0746"]
saved_text: []
tags: [government-access, ee, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Estonia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ee_estonia.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Estonia.

## Plain summary

In Estonia a search of your home generally needs a warrant from a judge, requested by the prosecutor. For a list of more serious offences the prosecutor can issue the warrant, and in urgent cases can authorise a search at once, but a judge must then review it on the next working day. If your records sit on our servers in Estonia, an order from the police or the prosecutor to hand them over is binding on us without a court; the rule that a judge must approve access to communications data is written for telephone and internet companies. Estonian telecom companies are still required by statute to keep traffic data for one year. The biggest caveat is that the intelligence law, secrecy duties and any decryption duty were not read today.

## Constitutional protection of the home and of communications

Constitution (English text on Constitute, read today):

- Art. 33: "The home is inviolable. No one's dwelling, real or personal property under his or her control, or place of employment shall be forcibly entered or searched, except in the cases and pursuant to procedure provided by law", for listed aims including combating a criminal offence.
- Art. 43: "Everyone has the right to confidentiality of messages sent or received by him or her by post, telegraph, telephone or other commonly used means. Exceptions may be made by court authorization to combat a criminal offence, or to ascertain the truth in a criminal procedure".
- Art. 26: inviolability of private and family life.

## Search and seizure in the home

Code of Criminal Procedure, official English translation on Riigi Teataja, version in force from 6 June 2026, read today:

- s. 91(1): a search needs "a reasonable suspicion that what is searched for is located at the place to be searched".
- s. 91(2): "a search may be conducted on an application of the Prosecutor's Office under a warrant from the pre-trial investigation judge or from the court."
- s. 91(3): a warrant from the Prosecutor's Office suffices, except at a notary's office, a law firm or a journalist's premises, where the suspect uses the premises and is suspected of an offence listed in s. 126-2(2).
- s. 91(5): in urgency, on the same conditions, on the prosecutor's authorisation in a form reproducible in writing.
- s. 91(6): searches under (3) and (5) must be notified to the pre-trial investigation judge "during the first working day following commencement of the search", and the judge decides whether to declare the search permissible.
- s. 91(7): the warrant is presented to the person at the start.
- Rules specific to computers and stored data were not located in the text.

## Access to data held by a service provider

- s. 90-1(1): a proceedings authority may ask "an electronic communications undertaking" for the data needed to identify an end user linked to identification tokens used in a public network. No court.
- s. 90-1(2): for the other data listed in s. 111-1(2) and (3) of the Electronic Communications Act (traffic and location data), the enquiry needs "the authorisation of the pre-trial investigation judge" on the prosecutor's application. This wording follows the Court of Justice's Prokuratuur judgment (C-746/18, 2 March 2021), which arose from Estonia and held that the prosecutor could not authorise such access.
- s. 90-1(3): only for listed offences, or where ineluctably necessary and justified by the gravity of the offence.
- s. 215(1): "Any orders or requirements issued by investigative authorities and the Prosecutor's Office in any criminal proceedings they are conducting are binding on everyone". This is the general basis for requiring a company that is not a telecom undertaking to hand over records; a search under s. 91 is the alternative.
- Electronic Communications Act s. 112 (translation in force from 18 August 2026, read): a communications undertaking must answer a request within ten hours if urgent and otherwise within ten working days.

Tier 0 is not a communications undertaking, so s. 90-1 and the Electronic Communications Act do not apply to it; s. 215 does. That means the judge requirement in s. 90-1(2) does not, on its wording, protect the hosted copy.

## Interception and real-time collection

The Code's chapter on covert operations provides that "a covert operation may be conducted when this is authorised in writing by the Prosecutor's Office or by the pre-trial investigation judge" (section on granting an authorisation, read; the translation's section numbers in this chapter did not survive conversion). Which operations need the judge was not read in detail; Constitution Art. 43 requires court authorisation for exceptions to message confidentiality. A communications undertaking "must grant a surveillance agency or security authority access to the communications network" (Electronic Communications Act s. 113(1)).

## Data retention duties

Electronic Communications Act s. 111-1 (read): a communications undertaking must preserve data needed to trace the source, destination, date, time, duration, type, equipment and location of a communication (subs. 1), and the data in subss. 2 and 3 "shall be preserved for one year from the date of the communication" (subs. 4), within the EU (subs. 5). The statute is therefore still on the books in a form the Court of Justice has held incompatible with EU law elsewhere. A search summary reports an Estonian Supreme Court ruling of 2021 on the use of such data; it was not opened. The duty does not fall on a hosting service.

## Intelligence and national security access

The Security Authorities Act was not read. The Electronic Communications Act treats "security authority" alongside "surveillance agency" as entitled to network access for restricting message confidentiality (s. 113). Authorisation and oversight are unverified.

## Secrecy, notice and transparency

After the authorisation for a covert operation expires, the authority must "without delay" notify the person concerned and anyone whose private life was materially interfered with; the Prosecutor's Office may authorise non-notification (Code, section on notification regarding a covert operation, read in part). No provision was found on whether a company served with an order may tell its customer, or on notice to the person after an ordinary production request. No rule on transparency reports was found.

## Compelled decryption and assistance

No provision on passwords or keys was found in the sections read (a text search for "password" in the Code returned nothing). Unknown.

## Cross-border requests

Estonia is bound by the e-Evidence Regulation and the European Investigation Order; the Code contains a division on European Investigation Orders, including interception (section on covert interception, seen). See [the European Union note](eu_european-union.md). National implementation of Directive (EU) 2023/1544 was not checked. Estonia is a party to the Budapest Convention according to a search summary of a Council document; the table could not be opened. No CLOUD Act agreement was found.

## What MineDefender must build

- Intake that treats a written order from an investigative authority or the Prosecutor's Office as binding (Code of Criminal Procedure s. 215) and records who issued it, the criminal matter and what was demanded; ask for a judge's warrant where the request is framed as a search (s. 91(2)).
- A challenge step: where an order seeks our own account log-in or connection logs, ask the authority whether it has the judge's authorisation that s. 90-1(2) and EU case law require for traffic data, and record the answer.
- Per-request audit record and transparency counters; customer notice unless the order forbids it, a point that must be checked per request because no secrecy rule was established.
- EPOC handling and a designated establishment under Directive (EU) 2023/1544.
- No retention or network-access duty applies to a hosting service (Electronic Communications Act ss. 111-1, 113 address communications undertakings), so there is no conflict with "we keep nothing unless you ask".
- Because a police or prosecutor order suffices for the hosted copy, state this plainly to Estonian customers and offer customer-held encryption so that what we can hand over is limited.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Estonia.** If you use the hosted copy, the Estonian police or prosecutor can order us to hand over your records, and such an order is generally binding on us without a judge's decision. The rule that a judge must approve access to communications data applies to telephone and internet companies, not to us. We check every order and keep a record of it. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Estonia.** If you use LocalDefender, your records are on the box in your home and we hold no copy. The Estonian Constitution says the home is inviolable. A search generally needs a warrant from a judge. For certain serious offences the prosecutor can issue the warrant, and in urgent cases can authorise a search immediately, but a judge must be told on the next working day and decides whether the search was permissible.

## Open points and uncertainty

- Not read: the Security Authorities Act; the detailed list of covert operations and who authorises each; the list of offences in s. 126-2(2); rules on seizure and on computer data; any secrecy duty on recipients of orders.
- Unverified: the present practical status of the one-year retention duty after national and EU case law; implementation of the e-Evidence Directive; any compelled-decryption rule.
- Section numbers with superscripts (90-1, 111-1, 126-x) are written here with a hyphen; in the covert-operations chapter the superscripts were lost in conversion and headings are cited instead.
- Budapest Convention status rests on a search summary. No practice report was consulted.
