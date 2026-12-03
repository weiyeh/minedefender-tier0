---
type: GovernmentAccessLaw
title: "Tuvalu: government access to data"
description: "The Constitution protects the privacy of the home and correspondence subject to broad exceptions; a magistrate issues search warrants, under which police may demand computer passwords; no cybercrime or provider-access statute was found."
jurisdiction: "Tuvalu"
code: tv
region: Asia-Pacific
constitutional_home_protection: "yes (Constitution s 21)"
constitutional_communications_secrecy: "limited (Constitution s 24(2)(d): freedom from interference with correspondence, as part of freedom of expression)"
home_search_authority: "judge: Police Powers and Duties Act 2009 s 62 (magistrate); Criminal Procedure Code s 101 (magistrate or justice of the peace)"
home_search_warrantless_exceptions: "consent; vehicles and public places (Police Powers and Duties Act 2009 ss 59-60); entry to check on a person dead or needing urgent medical treatment; other urgent powers in the Act not read in full"
provider_content_authority: "unknown: no production-order statute found; a search warrant from a magistrate is the only route identified"
provider_metadata_authority: "unknown: no specific statute found"
provider_subscriber_data_authority: "unknown: no specific statute found"
hosted_service_in_scope: "unclear: no provider-specific regime found; a search warrant reaches any place and any person there with access to a computer (Police Powers and Duties Act 2009 s 61(1)(p))"
interception_authority: "unknown: no interception-warrant statute found"
interception_capability_duty: "unknown: none found"
data_retention_mandate: "unknown (none found)"
intelligence_access_without_court: "unknown: no statute located"
gag_order: "unknown: none found"
notice_to_person: "required-after (Police Powers and Duties Act 2009 s 64: copy of the search warrant must be given to the occupier; heading read only)"
compelled_decryption: "both (Police Powers and Duties Act 2009 s 61(1)(p): any person at the place with access to documents on a computer may be directed to give the password)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Tuvalu_2023?lang=en", "http://web.archive.org/web/20250130033941/http://www.paclii.org/tv/legis/num_act/ppada2009253/", "http://web.archive.org/web/20260724144956/https://www.paclii.org/tv/legis/consol_act/cpc190/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, tv, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Tuvalu: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/tv_tuvalu.md).

## Plain summary

Tuvalu's Constitution protects the privacy of the home and freedom from interference with correspondence, but lets Parliament make exceptions for declared public purposes. Police need a warrant from a magistrate to search a home, and under that warrant they can direct anyone at the place who has access to a computer to hand over the password. We found no Tuvaluan law specifically about ordering a company to produce data, about interception warrants or about data retention; a Cybercrime Bill is reported as drafted but not enacted. So for a hosted copy the only route we can point to is an ordinary search warrant. Much of this note is therefore "unknown" rather than "not allowed".

## Constitutional protection of the home and of communications

Constitution (read on Constitute, 2023 text) s 21(1): except with consent "no-one shall be subjected to the search of his person; or the search of his property; or entry by others on his property", subject to s 21(2), which saves laws providing for search or entry "for a purpose declared by or under an Act of Parliament to be a public purpose", for protecting others' rights, tax inspection and similar matters, and to the emergency and disciplined-forces sections. s 24(2): freedom of expression includes "freedom from interference with correspondence", with exceptions for defence, public safety and public order.

## Search and seizure in the home

- Police Powers and Duties Act 2009 (archived PacLII copy of the Act as made) s 62: a police officer may apply for a search warrant "to enter and search a place in order to obtain evidence of the commission of an offence"; "The application must be made to a magistrate" and be sworn. s 64 (heading): a copy must be given to the occupier.
- s 61(1): warrant powers include searching the place and persons there, seizing evidence, and (p) directing "a person at the place who has access to documents that are stored on a computer at the place" to "give a police officer any password" and access to examine and copy.
- Criminal Procedure Code s 101: a magistrate or justice of the peace may issue a search warrant on proof on oath of reasonable suspicion.
- Without warrant: persons, vehicles and public places (ss 58-60); entry to private premises where someone may be dead or need urgent treatment.

## Access to data held by a service provider

No production-order, preservation or subscriber-data provision was found in the two statutes read, and secondary material found by search (Council of Europe country page summary) says Tuvalu has no dedicated cybercrime statute, with a Bill pending as of May 2026. A hosted Tier 0 instance would be reached by a search warrant for the premises where the server is, with the s 61(1)(p) password direction.

## Interception and real-time collection

No interception-warrant law was found. A secondary summary places interception offences in the Tuvalu Telecommunications Corporation Act s 33 (not read).

## Data retention duties

None found.

## Intelligence and national security access

Not established.

## Secrecy, notice and transparency

No gag provision found. The occupier receives a copy of the warrant (s 64).

## Compelled decryption and assistance

s 61(1)(p) of the Police Powers and Duties Act 2009, quoted above, applies to any person at the searched place, with no stated exemption for a suspect. The penalty for refusing was not read.

## Cross-border requests

Tuvalu does not appear in the list of Budapest Convention parties consulted (secondary: Wikipedia, May 2026). No CLOUD Act agreement was found. Mutual assistance law was not read.

## What MineDefender must build

- Legal-process intake that checks for a search warrant issued by a magistrate (s 62) or, under the Criminal Procedure Code, a magistrate or justice of the peace (s 101).
- Staff guidance for an on-site search: a person at the place with access may be directed to give passwords (s 61(1)(p)); customer-held keys limit what staff can give.
- A per-request audit record, customer notification by default (no gag found), and transparency counters.
- A watch on the pending Cybercrime Bill, which could add production, preservation and interception powers.
- No retention conflict identified.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: any statute on compelling a service provider to hand over data, on interception, on secrecy of requests and on intelligence access; and the status of the pending Cybercrime Bill. What can be said is limited to this: police generally need a magistrate's warrant to search premises in Tuvalu, including a home, and a person at the searched place can be directed to give a computer password.

## Open points and uncertainty

- Everything about provider access, interception, retention, secrecy and intelligence is `unknown`.
- Police Powers and Duties Act read as made in 2009 from an archive copy; the 2022 consolidation was not checked.
- Budapest Convention status from a secondary list only.
