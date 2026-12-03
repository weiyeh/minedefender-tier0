---
type: GovernmentAccessLaw
title: "Lesotho: government access to data"
description: "Sections 10 and 11 of the Constitution protect against arbitrary search and guard the home, subject to wide exceptions; a judicial officer issues search warrants, a senior policeman may search without one, and no cybercrime or data-access statute has been enacted."
jurisdiction: "Lesotho"
code: ls
region: Africa
constitutional_home_protection: "limited (Constitution 1993, s 10(1) and s 11(1), with broad public-interest exceptions in ss 10(2), 11(2))"
constitutional_communications_secrecy: "limited (s 14(1): freedom from interference with correspondence, as part of freedom of expression)"
home_search_authority: "judge: judicial officer (High Court judge, magistrate or justice), Criminal Procedure and Evidence Act 1981 s 46"
home_search_warrantless_exceptions: "consent (Constitution s 10(1)); policeman of or above the rank of warrant officer who reasonably believes delay would defeat the search (CPEA s 47(1))"
provider_content_authority: "judge: search warrant under CPEA s 46, or order of the presiding judicial officer for documents required in evidence, s 49; no data-specific statute"
provider_metadata_authority: "unknown: no production-order statute found; general search warrant, CPEA s 46"
provider_subscriber_data_authority: "unknown: no specific provision found"
hosted_service_in_scope: "unclear: general search and seizure law applies to anyone holding evidence; no statute defines providers for data-access purposes"
interception_authority: "judge: interception or tracing of communications is an offence 'unless authorised by a court of competent jurisdiction', Communications Act 2012 s 44(1)(f); national security route not read"
interception_capability_duty: "unknown: none found in the Communications Act 2012 passages read"
data_retention_mandate: "unknown (none found; SIM registration rules not read)"
intelligence_access_without_court: "unknown: National Security Service Act not read"
gag_order: "unknown: none found"
notice_to_person: "unknown (none found)"
compelled_decryption: "no (none found in the laws read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Lesotho_2018?lang=en", "https://commons.laws.africa/akn/ls/act/1981/7/eng.pdf", "https://commons.laws.africa/akn/ls/act/2012/4/eng.pdf", "https://polity.org.za/article/cybercrime-across-borders-navigating-africas-fragmented-legislative-landscape-2026-09-21", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, ls, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Lesotho: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ls_lesotho.md).

## Plain summary

Lesotho's Constitution protects against arbitrary search or entry and guarantees respect for the home, but allows laws made in the interests of defence, public safety, public order and similar purposes. Lesotho has no cybercrime or electronic-evidence statute in force as far as could be established: a Computer Crime and Cybersecurity Bill has been before Parliament for years and is reported as not yet enacted. Access to a hosted copy therefore rests on the general 1981 search and seizure law, under which a judicial officer issues warrants and a policeman of the rank of warrant officer or above may search without one where delay would defeat the search. Interception requires authorisation by a court under the Communications Act 2012. Much could not be confirmed. This note is research, not legal advice.

## Constitutional protection of the home and of communications

Constitution of 1993 (Constitute Project text, read today). Section 10(1): every person "shall not (except with his own consent) be subjected to the search of his person or his property or the entry by others on his premises"; s 10(2) saves laws "in the interests of defence, public safety, public order, public morality, public health" and other purposes. Section 11(1): "Every person shall be entitled to respect for his private and family life and his home", subject to similar exceptions which, under s 11(3), must not abridge the right more than is "necessary in a practical sense in a democratic society". Section 14(1) includes "freedom from interference with his correspondence". None of these sections requires a judge's order.

## Search and seizure in the home

Criminal Procedure and Evidence Act 1981 (Act 7 of 1981; Laws.Africa copy, text as at 31 December 1981, read today). Where it appears to a judicial officer "on complaint made on oath that there are reasonable grounds for suspecting" that evidence is at any premises, "he may issue a warrant directing a policeman" to search and seize (s 46(1)); execution is by day unless night execution is specially authorised (s 46(2)). "Judicial officer" includes a High Court judge, magistrate or justice (interpretation section). Under s 47(1), "if a policeman of or above the rank of warrant officer believes on reasonable grounds that the delay in obtaining a search warrant would defeat the object of the search, he may search any person, premises" and seize; the search is as far as possible by day and before two respectable persons of the locality (s 47(2)). There is no rule specific to computers or stored data.

## Access to data held by a service provider

No statute was found that provides production orders, preservation orders or access to traffic or subscriber data. The available tools are the general search warrant (s 46) and, during proceedings, an order by the presiding judicial officer to take possession of "any book of account, document or any other thing which is necessarily required in evidence" (s 49(1)). A hosted service would be reached as any holder of evidence. The Computer Crime and Cybersecurity Bill, which would add such powers, was tabled in the National Assembly in 2024 and "has not yet been enacted" according to a law-firm article of 21 September 2026 (Werksmans on Polity, as summarised in search results); its status today was not confirmed in an official source.

## Interception and real-time collection

Communications Act 2012 (Act 4 of 2012; Laws.Africa copy, read today), s 44(1)(f): a person shall not "engage in interception or tracing of communications operations or messages unless authorised by a court of competent jurisdiction"; the penalty is a fine up to M50 000 or up to five years' imprisonment (s 44(2)). The Act does not set out the procedure for obtaining that authorisation. Under s 20 the Minister may issue an emergency suspension order against a licensee for a "substantial, direct and imminent threat to national security or public order", valid for at most 72 hours unless a court extends it; this suspends service and is not an access power.

## Data retention duties

None found in the Acts read. SIM registration regulations were not read.

## Intelligence and national security access

Unknown. The National Security Service Act was not read today.

## Secrecy, notice and transparency

No provision was found that forbids a provider to tell a customer about a warrant, requires notice, or addresses transparency reports.

## Compelled decryption and assistance

None found in the laws read.

## Cross-border requests

Lesotho is not listed as a party or signatory to the Budapest Convention (Wikipedia list as of May 2026; coe.int refused access). No CLOUD Act agreement is listed by the US Department of Justice. No law on demanding data stored abroad or blocking foreign disclosure was found.

## What MineDefender must build

- Intake check: a search warrant must be issued by a judicial officer on a sworn complaint (CPEA s 46); if police act under s 47, record the officer's name and rank (warrant officer or above) and the stated reason for urgency.
- Any interception request must be backed by a court authorisation (Communications Act s 44(1)(f)); refuse otherwise and take advice.
- Per-request audit record; customer notification by default, since no statutory gag was found, subject to the terms of any court order; transparency counters.
- Minimise what the hosted copy holds: with no data-specific law, a warrant can reach whatever is on the server.
- Watch the Computer Crime and Cybersecurity Bill: if enacted it is expected to add production, preservation and assistance duties, and this note must be redone.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: confirmation of whether the Computer Crime and Cybersecurity Bill has been enacted, the National Security Service Act and any interception procedure, SIM registration and retention rules, and amendments to the 1981 Criminal Procedure and Evidence Act. What can be said today is limited to this: police generally need a warrant from a judicial officer to search premises, and a policeman of the rank of warrant officer or above may search without one where delay would defeat the search.

## Open points and uncertainty

- Status of the Computer Crime and Cybersecurity Bill: reported as not enacted in September 2026 (secondary, via search summary); unverified in an official source.
- The CPEA copy is the 1981 text; later amendments not checked.
- National Security Service Act, SIM registration regulations, any Police Service Act search powers: not read.
- No practice source was consulted; "none-reported" means none was found.
- Budapest status from a secondary source.
