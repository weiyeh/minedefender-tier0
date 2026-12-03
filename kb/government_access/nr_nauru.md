---
type: GovernmentAccessLaw
title: "Nauru: government access to data"
description: "The Constitution forbids search or entry without consent except under listed kinds of law; a judge, magistrate or registrar orders production and interception under the Cybercrime Act 2015, which also imposes a monitoring-and-storage duty on service providers."
jurisdiction: "Nauru"
code: nr
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution Art 9)"
constitutional_communications_secrecy: "limited (Art 3 preamble mentions respect for private and family life; no specific communications clause found)"
home_search_authority: "judge: Cybercrime Act 2015 s 24 (judge, magistrate or registrar); general criminal procedure law not read"
home_search_warrantless_exceptions: "unknown (general criminal procedure law not read); Constitution Art 9(2) permits laws reasonably required for public safety, public order and similar purposes"
provider_content_authority: "judge: Cybercrime Act 2015 s 26 (Court production order), s 30"
provider_metadata_authority: "judge: Cybercrime Act 2015 ss 28-29 (judge, magistrate or registrar); police alone may require 7 days' preservation (s 27)"
provider_subscriber_data_authority: "judge: Cybercrime Act 2015 s 26(b)"
hosted_service_in_scope: "yes: 'hosting provider' (storing information provided by a user) is one of the 'internet service provider' types (ss 3, 33); s 26(a) reaches any person in control of a device"
interception_authority: "judge: Cybercrime Act 2015 s 30 (judge, magistrate or registrar)"
interception_capability_duty: "unknown: none express; s 30(a) orders providers to collect or assist"
data_retention_mandate: "yes: 'up to 12 months', service providers (Cybercrime Act 2015 s 37, a general obligation to monitor and store)"
intelligence_access_without_court: "unknown: no statute located"
gag_order: "yes: Cybercrime Act 2015 s 19 (where the Court order stipulates confidentiality)"
notice_to_person: "unknown (seizure list to the occupier and the DPP, s 24(2))"
compelled_decryption: "provider (Cybercrime Act 2015 s 25: a person 'who is not a suspect' must assist and give 'intelligible output')"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Nauru_2025?lang=en", "http://web.archive.org/web/20241227074745/http://www.paclii.org/nr/legis/num_act/ca2015112/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, nr, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Nauru: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/nr_nauru.md).

## Plain summary

Nauru's Constitution says nobody's person, property or premises may be searched or entered without consent, except under certain kinds of law. Under the Cybercrime Act 2015 a judge, magistrate or court registrar issues warrants and orders for searches, production of data, traffic-data collection and interception. Police can on their own require data to be preserved for 7 days. The biggest caveat is section 37 of that Act: it puts a "general obligation to monitor and store" on service providers and to keep that information for up to 12 months, which conflicts with a service that keeps nothing unless the customer asks. We read only the 2015 text as made, and did not read the general criminal procedure law.

## Constitutional protection of the home and of communications

Constitution Art 9(1) (read on Constitute, text as amended to 2025): "No person shall without his consent be subject to the search of his person or property or the entry on his premises by other persons." Art 9(2) saves laws reasonably required in the interests of defence, public safety, public order, public morality and public health, for protecting the rights of others, for tax and public-property inspections, and for enforcing court orders. Art 3 lists "respect for his private and family life" among the protected freedoms. No judicial-warrant requirement and no specific communications clause appear in the text.

## Search and seizure in the home

Cybercrime Act 2015 s 24 (archived PacLII copy of the Act as made): on a police application showing reasonable grounds to suspect that a system or data in a place may be material evidence, "a judge, magistrate or registrar may issue a warrant" to enter, search and seize, including data on another device lawfully accessible from the first (s 24(5)). A list of what is seized goes to the Director of Public Prosecutions and the occupier (s 24(2)). The general search-warrant law (Criminal Procedure Act) was not read.

## Access to data held by a service provider

- s 26 production order: a Court may order a person in control of a device to produce specified data, and "an Internet service provider to produce information about persons who subscribe to or use their services".
- s 27 expedited preservation: a police officer may by written notice require preservation for up to 7 days; a judge, magistrate or registrar may extend by up to 14 days.
- s 28 partial disclosure of traffic data: by a judge, magistrate or registrar.
- Scope: "internet service provider" means a person providing the services in ss 32-36, which include a "hosting provider", defined as a person "storing of information provided by a user of the service" (s 3). Tier 0 is in scope.

## Interception and real-time collection

s 29: a judge, magistrate or registrar may request a person in control of traffic data to collect it, or authorise police to do so. s 30: the same officers may order an internet service provider "whose service is available in Nauru" to collect or record content, or authorise police to. s 31: remote forensic tools on a suspect's system, up to 3 months.

## Data retention duties

s 37(1): "Service providers have a general obligation to monitor and store the information which they transmit or store on behalf of another, as well as a general obligation to actively seek facts or circumstances indicating illegal activity to avoid criminal liability." s 37(2): the information "shall be kept for a period of up to 12 months before service providers can delete or destroy it". s 37(3): it is confidential and accessible only by Court order. The drafting is unusual and its practical operation is unknown; no case law was found.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

s 19: an internet service provider that discloses a Court order which "explicitly stipulates that confidentiality is to be maintained", or anything done under it, commits an offence. No notice-to-person or transparency rule was found.

## Compelled decryption and assistance

s 25: a person "who is not a suspect of a crime" but controls a device or data under search must permit and assist access, copying and "an intelligible output"; s 20 makes failure an offence (heading read; penalty not noted). No key-disclosure duty on suspects.

## Cross-border requests

Nauru does not appear in the list of Budapest Convention parties consulted (secondary: Wikipedia, as of May 2026). No CLOUD Act agreement was found. Mutual assistance law was not read.

## What MineDefender must build

- A decision before any deployment: s 37 appears to require a service provider to monitor and store what it carries or hosts and keep it up to 12 months. This conflicts with "we keep nothing unless you ask" and with not inspecting customer data. Take local legal advice; it may mean no Tier 0 instance should be deployed in Nauru. (Keeping data longer never conflicts with the owner rule against deleting on our own initiative, but compulsory monitoring does conflict with the product promise.)
- Legal-process intake checking for a judge, magistrate or registrar (ss 24, 26, 28-30) or a police preservation notice of 7 days or less (s 27).
- A confidentiality flag and delayed-notice queue keyed to each order (s 19).
- A per-request audit record and transparency counters.
- A statement of what readable output we can provide (s 25).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Nauru.** Police generally need an order from a judge, magistrate or court registrar before we must hand over your records or help collect data about your connections. Police can require us to preserve records for up to 7 days without a court. A court can order us to keep a request confidential. Nauru's Cybercrime Act also places a general duty on service providers to monitor and store the information they hold for others and keep it for up to 12 months; until we have advice on how that applies, we do not offer a hosted copy in Nauru.

**Your data in your home in Nauru.** The Constitution generally forbids searching your home without your consent unless a law allows it for purposes such as public order. Under the Cybercrime Act a judge, magistrate or registrar issues warrants to search for electronic data. We did not review the general police search law, so there may be other powers. We hold no copy of data kept only on your LocalDefender box.

## Open points and uncertainty

- The Cybercrime Act text is the 2015 Act as made; amendments since 2015 were not checked (the official site ronlaw.gov.nr was reachable but not searched).
- Criminal Procedure Act, telecommunications law, intelligence powers, mutual assistance: not read.
- How s 37 is applied in practice: unknown.
- Budapest Convention status from a secondary list only.
