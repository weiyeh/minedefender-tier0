---
type: GovernmentAccessLaw
title: "Malaysia: government access to data"
description: "No express constitutional protection of the home or communications; a police officer's written order can compel production from any person, and the Public Prosecutor, not a judge, authorises interception."
jurisdiction: "Malaysia"
code: my
region: Asia-Pacific
constitutional_home_protection: "no (Federal Constitution Part II has no home or privacy clause; Art. 5 liberty of the person, Art. 13 property)"
constitutional_communications_secrecy: "no (no such article)"
home_search_authority: "mixed: court search warrant under Criminal Procedure Code s 54; police inspector without warrant under ss 62, 116A and Communications and Multimedia Act 1998 s 248"
home_search_warrantless_exceptions: "stolen property likely to be removed (CPC s 62); security or organised-crime offence where delay would frustrate the search (CPC s 116A); delay would harm a communications-offence investigation (CMA s 248)"
provider_content_authority: "police: Criminal Procedure Code s 51 (written order to produce); s 116B (access to computerised data during a search)"
provider_metadata_authority: "police: Criminal Procedure Code s 51; Communications and Multimedia Act 1998 s 252B as proposed in the 2024 amendment Bill (written notice, commencement unverified)"
provider_subscriber_data_authority: "police: Criminal Procedure Code s 51; Communications and Multimedia Act 1998 s 263(2) for licensees"
hosted_service_in_scope: "yes: CPC s 51 binds 'the person in whose possession or power' the document is; CMA ss 252A-252B (Bill text) bind 'a person in control of the communications system', not only licensees"
interception_authority: "prosecutor: Criminal Procedure Code s 116C; Communications and Multimedia Act 1998 s 252 (Public Prosecutor, orally or in writing)"
interception_capability_duty: "yes: licensees, if the Minister so determines (Communications and Multimedia Act 1998 s 265)"
data_retention_mandate: "unknown (Minister may make retention rules for 'any licensee or person': CMA s 268, and s 268A per the 2024 Bill; no rules read)"
intelligence_access_without_court: "yes: reported that under the Security Offences (Special Measures) Act 2012 a police superintendent may intercept without the Public Prosecutor in urgent cases (Freedom House; not read)"
gag_order: "yes: recipient of a preservation or disclosure notice must not disclose its existence (CMA ss 252A(2)(b), 252B(2)(b), Bill text; commencement unverified)"
notice_to_person: "not-required (none found in CPC ss 51, 116B, 116C or CMA s 252)"
compelled_decryption: "both (Criminal Procedure Code s 116B(3); Communications and Multimedia Act 1998 s 249(2): passwords, encryption and decryption codes)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom House FOTN 2024 calls privacy protections 'poor' and says providers are expected to assist surveillance 'even where clear procedures are lacking'"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Malaysia_2025?lang=en", "https://www.rightofassembly.info/assets/downloads/1935_Criminal_Procedure_Code_(as_amended)_(Malaysia).pdf", "https://www.mcmc.gov.my/skmmgovmy/media/General/pdf/Act588bi_3.pdf", "https://christopherleeong.com/wp-content/uploads/2024/12/DR-51-BI.pdf", "https://freedomhouse.org/country/malaysia/freedom-net/2024", "https://freedomhouse.org/country/malaysia/freedom-net/2025", "https://www.justice.gov/criminal/cloud-act-resources", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, my, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Malaysia: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/my_malaysia.md).

## Plain summary

Malaysia's Federal Constitution has no article protecting the home, correspondence or privacy. A home is normally searched under a court warrant, but a police inspector may search without one in several situations, and anyone searched must give access to computer data including passwords and decryption codes. The hosted copy can be demanded by a police officer's written order to produce, with no court involved. Interception is authorised by the Public Prosecutor, not by a judge. A 2025 amendment to the communications law added preservation and disclosure notices that the recipient must keep secret; whether those sections are in force yet could not be confirmed.

## Constitutional protection of the home and of communications

The text of the Federal Constitution read today (Constitute Project, version marked 2025) contains no provision on the inviolability of the home, secrecy of communications or privacy (primary: searched for those terms). Part II protects liberty of the person (Art. 5) and property (Art. 13). Whether the courts read a privacy right into Art. 5 was not checked today.

## Search and seizure in the home

Criminal Procedure Code, Act 593 (primary: Commissioner of Law Revision reprint "As at 1 November 2012"; later amendments not checked):

- s 54(1): a court may issue a search warrant where a person would not produce a document under s 51, the possessor is unknown, or "the purposes of justice ... will be served by a general search or inspection".
- s 62(1): a police officer not below Inspector may search without warrant for stolen property where delay means it "is likely to be removed".
- s 116A(1): for a security offence or organised crime, an Inspector with reasonable grounds to believe that delay in obtaining a warrant would frustrate the search may enter any premises, seize and copy any "book, document, record, account or data", and use force.
- s 116B: an Inspector "conducting a search under this Code shall be given access to computerized data whether stored in a computer or otherwise"; "access" includes "the necessary password, encryption code, decryption code, software or hardware".
- Communications and Multimedia Act 1998, Act 588 (CMA) (primary: text on the regulator's site incorporating amendments to 2004), ss 247-248: magistrate's warrant for offences under that Act, or an Inspector without warrant where delay would harm the investigation or evidence is likely to be destroyed.

## Access to data held by a service provider

- CPC s 51(1) (primary): a court by summons, "or such officer a written order", may require "the person in whose possession or power such property or document is believed to be" to produce it, where a police officer making an investigation considers it "necessary or desirable". No judicial approval is needed for the police order and it is not limited to telecom licensees.
- CMA s 263(2): a licensee must, "upon written request by the Commission or any other authority", assist "as far as reasonably necessary" in enforcing the laws of Malaysia, including "preservation of national security". This binds licensees only.
- Communications and Multimedia (Amendment) Act 2025 (Act A1743). Read only as Bill D.R. 51/2024 (primary for the Bill, not the gazetted Act): new s 252A lets a police or authorised officer, by written notice to "a person in control of the communications system", require preservation of specified communications data; new s 252B lets the officer require disclosure of stored communications data for an investigation under the Act. Both forbid the recipient to "disclose the existence and content of the written notice". Law-firm summaries found by search say the Act commenced on 11 February 2025 except some sections, and that ss 252A and 252B were not yet in force in 2025 (secondary); current status unverified.

## Interception and real-time collection

- CPC s 116C(1)-(2) (primary): "the Public Prosecutor, if he considers that it is likely to contain any information relating to the commission of an offence, may authorize a police officer" to intercept messages and conversations, may "require a communications service provider to intercept and retain a specified communication", and may authorise entry to premises to install an interception device. s 116C(4): authorisation may be oral.
- CMA s 252: the Public Prosecutor may authorise interception for offences under that Act; s 252(5) shields the method from disclosure in proceedings.
- CMA s 265: "The Minister may determine that a licensee or class of licensees shall implement the capability to allow authorised interception of communications."
- No judge is involved in any of these.

## Data retention duties

CMA s 268: the Minister may make rules "to require one or more licensees or persons to keep and retain records". The 2024 Bill adds s 268A, rules requiring "any licensee or person to keep and retain communications data to facilitate the investigation of offences"; a search summary says s 268A came into force in February 2025 (secondary). No rules made under either section were found or read, so whether any retention period applies to a hosting service is unknown.

## Intelligence and national security access

Not read in primary text. Freedom House reports that under the Security Offences (Special Measures) Act 2012 "a police officer with the rank of superintendent of police or above may intercept communications without the authorization of the public prosecutor in urgent cases", and that under the Cyber Security Act 2024 authorities can collect information "including by searching and seizing any relevant properties without a warrant", with fines up to RM 200,000 or up to three years' imprisonment for non-compliance (secondary: FOTN 2024, C5). CMA s 266 gives special powers in an emergency. No independent oversight body was identified.

## Secrecy, notice and transparency

Bill ss 252A(2)(b) and 252B(2)(b) make it an offence for the recipient to disclose the notice "without lawful authority". No gag clause was read in CPC s 51. No provision requiring notice to the person concerned was found. Freedom House cites published platform transparency figures for Malaysia.

## Compelled decryption and assistance

CPC s 116B(3) and CMA s 249(2): access during a search includes being given passwords, encryption and decryption codes. These apply to whoever is searched, provider or individual.

## Cross-border requests

Malaysia is not among the parties to the Budapest Convention (secondary: Wikipedia list as of May 2026; whether it has been invited to accede was not established). No CLOUD Act agreement. Mutual assistance law not read.

## What MineDefender must build

- An intake check for a written order under CPC s 51 from a police officer making an investigation, or a court summons; and for CMA notices, that the signer is a police or authorised officer (ss 252A, 252B once in force).
- A preservation workflow that freezes named data for the period in the notice (s 252A) without deleting anything else.
- A gag flag per request and a delayed-notice queue: CMA notices forbid telling the customer; for CPC s 51 orders notify by default unless counsel advises otherwise.
- An on-site search procedure: staff must give access including passwords and decryption codes to an Inspector conducting a search (CPC s 116B; CMA s 249); customer-held keys limit what we can give.
- A per-request audit record and transparency counters that can be published without revealing individual notices.
- A check before deployment on whether Tier 0 needs a licence under the CMA: ss 263 and 265 (assistance, interception capability) bind licensees.
- A watch on rules under CMA ss 268 and 268A: a retention rule applying to "any ... person" would conflict with keeping nothing unless the customer asks.
- Minimising the hosted copy reduces what s 51 and s 252B can reach.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Malaysia.** Malaysian law lets a police officer investigating an offence order us in writing to produce records we hold; no judge has to approve this. The Public Prosecutor, not a court, may authorise interception of communications. Under the communications law, officers may also require us to preserve or disclose communications data and may forbid us to tell anyone, including you. We check and record every request and will generally tell you unless the law forbids it.

**Your data in your home in Malaysia.** The Federal Constitution contains no express right to privacy of the home. A search of your home generally requires a warrant from a court, but a police officer of the rank of Inspector or above may search without one in situations the law lists, for example security offences where delay would defeat the search. During a search you must give access to data on your computers, including passwords and decryption codes.

## Open points and uncertainty

- Act A1743 was read as a Bill, not as gazetted; commencement of ss 252A and 252B is unverified.
- CPC read in a 2012 reprint and CMA in a consolidation to 2004; amendments since then unverified.
- Security Offences (Special Measures) Act 2012, Cyber Security Act 2024, Online Safety Act 2025, Computer Crimes Act 1997: not read.
- Any rules under CMA ss 268, 268A: not found.
- Whether Tier 0 is a licensable applications service: not established.
- Constitutional case law on privacy; Budapest invitation status: unverified.
