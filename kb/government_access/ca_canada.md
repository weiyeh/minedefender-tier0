---
type: GovernmentAccessLaw
title: "Canada: government access to data"
description: "Charter s. 8 protects home and data against unreasonable search; a justice or judge can order any person holding data, including a hosting service, to produce it, and a pending 2026 bill would add warrantless confirmation-of-service demands and provider capability duties."
jurisdiction: "Canada"
code: ca
region: Americas
constitutional_home_protection: "yes (Canadian Charter of Rights and Freedoms s. 8)"
constitutional_communications_secrecy: "limited (no separate article; covered by Charter s. 8 as interpreted in R v Spencer and R v Bykovets)"
home_search_authority: "judge: Criminal Code s. 487(1) (justice, on information on oath, reasonable grounds to believe)"
home_search_warrantless_exceptions: "exigent circumstances (Criminal Code s. 487.11); entry to arrest in exigent circumstances (s. 529.3); consent (case law, not read today)"
provider_content_authority: "judge: Criminal Code s. 487.014 general production order (reasonable grounds to believe) or s. 487 warrant"
provider_metadata_authority: "judge: Criminal Code s. 487.016 transmission data production order (reasonable grounds to suspect)"
provider_subscriber_data_authority: "judge: Criminal Code s. 487.014 today (R v Spencer; R v Bykovets for IP addresses); Bill C-22 would add s. 487.0142 order and a non-judicial confirmation-of-service demand (not in force)"
hosted_service_in_scope: "yes: production and preservation orders bind any 'person' in possession or control of the data, not only telecom carriers"
interception_authority: "judge: Criminal Code ss. 185-186 (superior court judge, application signed by Attorney General or Minister's agent); CSIS Act s. 21 (Federal Court judge)"
interception_capability_duty: "no: none in force for a hosting service; Bill C-22 Part 2 (Senate committee stage) would let regulations and ministerial orders impose capability duties on electronic service providers"
data_retention_mandate: "no (none in force; Bill C-22 Part 2 s. 5(2)(d) would allow regulations requiring core providers to keep metadata up to six months)"
intelligence_access_without_court: "unknown: CSIS needs a Federal Court warrant or production order (CSIS Act ss. 20.4, 21); the Communications Security Establishment regime was not read today"
gag_order: "yes: judge may prohibit disclosure of a production or preservation order (Criminal Code s. 487.0191); officers may attach secrecy conditions to a preservation demand (s. 487.012(5))"
notice_to_person: "required-after (Criminal Code s. 196, interception only, 90 days extendable); no notice duty found for production orders"
compelled_decryption: "no (no key-disclosure statute found; assistance orders under Criminal Code s. 487.02 bind third parties; Bill C-22 Part 2 s. 2(4) would not compel decryption of customer-applied encryption)"
budapest_convention: party
cloud_act_agreement: negotiating
practice_gap: "none-reported"
confidence: high
read_depth: primary
sources: ["https://laws-lois.justice.gc.ca/eng/acts/C-46/FullText.html", "https://laws-lois.justice.gc.ca/eng/acts/C-23/FullText.html", "https://laws-lois.justice.gc.ca/eng/const/page-12.html", "https://www.parl.ca/DocumentViewer/en/45-1/bill/C-22/third-reading", "https://www.parl.ca/legisinfo/en/bill/45-1/c-22/json", "https://www.parl.ca/legisinfo/en/bill/45-1/c-2/json", "https://www.parl.ca/legisinfo/en/bill/45-1/c-12/json", "https://decisions.scc-csc.ca/scc-csc/scc-csc/en/14233/1/document.do", "https://decisions.scc-csc.ca/scc-csc/scc-csc/en/20302/1/document.do", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://www.lawfaremedia.org/article/chasing-surveillance-powers--canada-risks-the-cloud-act-deal-it-needs"]
saved_text: [docs/government_access/ca/ca_bill-c-22_as-passed-by-house_en.html]
tags: [government-access, ca, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Canada: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ca_canada.md).

## Plain summary

In Canada the police generally need an order from a justice or judge before they can make us hand over a customer's hosted records, and the same is true for searching a home. The order can be made against any person who holds the data, so a hosting service such as ours is covered, and the court can forbid us from telling the customer. Connection metadata ("transmission data") can be ordered on the lower standard of reasonable suspicion. In an emergency the police may search without a warrant. The biggest caveat is a bill now before the Senate (Bill C-22, the Lawful Access Act, 2026): if it becomes law it will add demands that need no judge, and could let the government require some providers to keep metadata for up to six months.

## Constitutional protection of the home and of communications

Section 8 of the Canadian Charter of Rights and Freedoms reads: "Everyone has the right to be secure against unreasonable search or seizure" (read today on the Justice Laws site). There is no separate article on the home or on correspondence; both are protected through s. 8. In R v Spencer, 2014 SCC 43, the Supreme Court held that a police request to an internet provider for the subscriber identity behind particular internet usage engages a reasonable expectation of privacy (headnote read today). In R v Bykovets, 2024 SCC 6, the majority held that "an IP address attracts a reasonable expectation of privacy" and that "a request by the state for an IP address is a search under s. 8 of the Charter" (headnote read today). The rule that a warrantless search is presumed unreasonable comes from case law (Hunter v Southam, not read today).

## Search and seizure in the home

Criminal Code s. 487(1): a justice who is satisfied by information on oath that there are reasonable grounds to believe that a building, receptacle or place contains evidence of an offence may issue a warrant to search and seize (primary). Section 487(2.1) lets the searcher use any computer system on the premises to search "any data contained in or available to the computer system", and s. 487(2.2) obliges the person in control of the place to permit that use (primary). Section 487.11 allows a peace officer to exercise the s. 487(1) powers without a warrant "if the conditions for obtaining a warrant exist but by reason of exigent circumstances it would be impracticable to obtain a warrant" (primary). Entry into a dwelling to arrest needs judicial authorisation (s. 529) except in exigent circumstances (s. 529.3) (primary).

Provincial differences: criminal law and procedure are federal and uniform, but each province runs its own police, prosecutors and courts, and each has its own statute for provincial-offence search warrants and its own public-sector privacy law. These provincial statutes (for example the Ontario Provincial Offences Act and the Quebec Charter of Human Rights and Freedoms) could not be opened today and are unverified.

## Access to data held by a service provider

All of the following are in Criminal Code Part XV and were read today. They apply to "a person" in possession or control of the data, not only to telecommunications carriers, and have effect throughout Canada (s. 487.019(2)).

- Preservation demand, s. 487.012: made by a peace officer without a judge, on reasonable grounds to suspect; lasts 21 days (90 for a foreign offence).
- Preservation order, s. 487.013: justice or judge, 90 days.
- General production order, s. 487.014: justice or judge, reasonable grounds to believe an offence has been or will be committed and the document or data "will afford evidence". This is the route to stored content and, after Spencer, to subscriber identity.
- Transmission data production order, s. 487.016: justice or judge, reasonable grounds to suspect. "Transmission data" (s. 487.011) covers data identifying "the type, direction, date, time, duration, size, origin, destination or termination of the communication" and not its substance. This describes the hosted copy.
- Tracing order s. 487.015; tracking data s. 487.017.
- Review: the recipient may apply to revoke or vary within 30 days and need not produce until decided (s. 487.0193).
- Voluntary disclosure is not prohibited by the Code (s. 487.0195); PIPEDA s. 7(3)(c) and (c.1) govern whether an organisation may disclose without consent (primary, from the saved PIPEDA text).

Bill C-22 (Lawful Access Act, 2026) was introduced on 12 March 2026, passed the House of Commons on 18 June 2026, received Senate second reading on 22 October 2026 and is in Senate committee (LEGISinfo, read today). It is not law. As passed by the House it would add a confirmation-of-service demand made by an officer without a judge to a telecommunications service provider (new s. 487.0121), a subscriber-information production order (new s. 487.0142), warrantless seizure of subscriber information and transmission data in exigent circumstances, and requests to foreign providers. Bill C-2 (Strong Borders Act, June 2025), which first carried similar proposals, is stalled at second reading; Bill C-12, which received royal assent on 26 March 2026, is the border and immigration bill split from it.

## Interception and real-time collection

Criminal Code Part VI: an authorisation is given by a superior court judge on an application signed by the provincial Attorney General, the Minister of Public Safety or a specially designated agent (s. 185), where it is in the best interests of the administration of justice and other procedures have failed or are unlikely to succeed (s. 186). Emergency authorisations last up to 36 hours (s. 188), and a police officer may intercept without authorisation to prevent serious imminent harm (s. 184.4). A transmission data recorder warrant issues on reasonable suspicion (s. 492.2). A judge may order any person to assist (s. 487.02). No statute in force obliges a hosting service to build interception capability. Part 2 of Bill C-22 (the Supporting Authorized Access to Information Act) would let regulations bind "core providers" and let the Minister, with the Intelligence Commissioner's approval, order any "electronic service provider" to develop capabilities, subject to a "systemic vulnerability" exception.

## Data retention duties

None in force was found. Bill C-22 Part 2 s. 5(2)(d) would authorise regulations requiring core providers to retain "categories of metadata — including transmission data ... for reasonable periods of time not exceeding six months", excluding content, web browsing history and social media activities (s. 5(4)). Which providers are "core providers" is left to a schedule and regulations.

## Intelligence and national security access

The Canadian Security Intelligence Service needs a Federal Court warrant, with the Minister's prior approval, to intercept or obtain information (CSIS Act s. 21) and may obtain judicial preservation and production orders (ss. 20.3, 20.4, added in 2024), which may cover data located outside Canada and may carry confidentiality terms (primary). Bill C-22 would add CSIS confirmation-of-service demands without a judge. The Communications Security Establishment Act and the review bodies (NSIRA, the Intelligence Commissioner) were not read today.

## Secrecy, notice and transparency

A justice or judge may prohibit disclosure of the existence or contents of a preservation demand or production order where disclosure would jeopardise the investigation (s. 487.0191); the recipient may apply to vary it. Persons targeted by an interception must be notified within 90 days after it ends, extendable by a judge (s. 196). No provision requiring notice to the person whose records are produced was found. No prohibition on aggregate transparency reporting was found.

## Compelled decryption and assistance

No key-disclosure statute was found. Assistance orders (s. 487.02) can require a third party to help give effect to a warrant. Bill C-22 Part 2 s. 2(4) states that it does not compel a provider to decrypt information encrypted by its customer "unless the encryption was provided by the electronic service provider and the provider possesses the information necessary to decrypt". Whether an individual can be ordered to give up a password is a contested Charter question in case law that was not read today.

## Cross-border requests

Canada is a Party to the Budapest Convention (Council of Europe list, archived copy of 14 August 2026). Its status under the Second Additional Protocol is unverified. Canada and the United States began CLOUD Act agreement negotiations in 2022 and no agreement had been reached as of August 2026 (secondary: R. Salgado, Lawfare, 17 August 2026). CSIS orders may reach data abroad (CSIS Act ss. 20.3(4), 20.4(4)).

## What MineDefender must build

- Intake check that a production demand is an order in Form 5.005 or 5.007 signed by a justice or judge and names us (Criminal Code ss. 487.014(3), 487.016(3)); a bare police request is voluntary (s. 487.0195) and PIPEDA s. 7(3)(c.1) then governs.
- A preservation workflow that freezes named records on a s. 487.012 demand (21 days) or s. 487.013 order (90 days). Section 487.0194 orders destruction only of data "that would not be retained in the ordinary course of business"; data we keep at the customer's wish stays, consistent with the owner rule.
- A 30-day clock for a review application under s. 487.0193.
- A per-request audit record and a delayed-notice queue keyed to any s. 487.0191 order; notify the customer when no such order exists or when it expires.
- Transparency counters by order type.
- Because we hold only transmission-type data, the reasonable-suspicion order (s. 487.016) is the likely instrument; holding less reduces what can be produced.
- Watch Bill C-22: if enacted, Part 1 takes effect 180 days after royal assent and Part 2 on a day fixed by order. A metadata retention regulation applying to us would conflict with "we keep nothing unless you ask" and must be re-assessed before continuing a Canadian instance.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Canada.** If you use our hosted service in Canada, the police and other federal investigators can generally obtain your records from us only with an order signed by a justice or a judge. For connection records of the kind we hold, the judge needs reasonable grounds to suspect an offence. The police may ask us without a judge to preserve records for a short time, and a court may forbid us from telling you about an order. Where the law allows, we will tell you. Parliament is considering a bill that would widen these powers; we will update these terms if it becomes law.

**Your data in your home in Canada.** Records kept on your own device at home are protected by the Charter right against unreasonable search. The police generally need a warrant from a justice to enter your home and search your devices. They may act without a warrant in urgent circumstances where a warrant could have been obtained but there was no time, or with your consent.

## Open points and uncertainty

- Bill C-22 may be amended or enacted after today; status checked on LEGISinfo on 2026-11-19.
- Unverified: Canada's signature or ratification of the Second Additional Protocol to the Budapest Convention (Council of Europe treaty pages returned 403).
- Unverified: provincial statutes (provincial-offence warrants, Quebec Charter ss. 5 to 8, provincial public-sector data residency rules); the sites did not respond today.
- Not read: Communications Security Establishment Act; Hunter v Southam; case law on compelled passwords; the effect of Bill C-8 (cyber security, royal assent 15 June 2026) on telecommunications providers.
- The official Justice Canada page on the CLOUD Act negotiations could not be located; the negotiation status rests on a secondary source.
