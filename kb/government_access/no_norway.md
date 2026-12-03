---
type: GovernmentAccessLaw
title: "Norway: government access to data"
description: "Constitution Art. 102 protects the home and communication; a court normally decides home searches, production orders and interception, with the prosecuting authority acting alone when delay is dangerous and deciding ordinary seizures."
jurisdiction: "Norway"
code: no
region: Europe
constitutional_home_protection: "yes (Constitution Art. 102)"
constitutional_communications_secrecy: "yes (Constitution Art. 102)"
home_search_authority: "judge: Criminal Procedure Act (straffeprosessloven) s. 197; prosecutor if danger in delay"
home_search_warrantless_exceptions: "written consent (s. 197); prosecutor's decision if danger in delay (s. 197); police officer on fresh pursuit, or strong suspicion of an offence punishable by more than 6 months plus imminent risk that the purpose is lost (s. 198)"
provider_content_authority: "mixed: court production order, or prosecutor if delay endangers the investigation with later court approval (s. 210); seizure decided by the prosecuting authority (s. 205)"
provider_metadata_authority: "judge: court order for communications data, prosecutor in urgent cases with court review within 24 hours (ss. 216 b, 216 d)"
provider_subscriber_data_authority: "police: police or prosecuting authority on request, no court (Electronic Communications Act s. 3-10 third and fourth paragraphs; retained IP data s. 3-14)"
hosted_service_in_scope: "likely: seizure and production orders reach any holder who has a duty to testify (ss. 205, 210); the Electronic Communications Act duties bind only providers of electronic communications networks or services"
interception_authority: "judge: Criminal Procedure Act s. 216 a; prosecutor in urgent cases (s. 216 d)"
interception_capability_duty: "yes: providers of public electronic communications networks and services (Electronic Communications Act s. 3-12)"
data_retention_mandate: "yes: 12 months, public IP address, time and where needed port number, providers of public electronic communications networks and services (Electronic Communications Act s. 3-13); destination data must not be stored"
intelligence_access_without_court: "no: bulk collection of cross-border traffic needs an Oslo District Court order; the service chief may act first in urgent cases and go to court within 24 hours (Intelligence Service Act ss. 8-1, 8-2, 8-10)"
gag_order: "yes: everyone must keep communications control secret (Criminal Procedure Act s. 216 i); providers must keep intelligence facilitation secret (Intelligence Service Act s. 7-4)"
notice_to_person: "required-after (Criminal Procedure Act ss. 216 j, 208 a, 210 c, 215 a), with deferral and in some cases waiver by the court"
compelled_decryption: "both (Criminal Procedure Act s. 199 a: anyone dealing with the data system must give the information needed for access; biometric unlocking may be forced)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: high
read_depth: primary
sources: ["https://lovdata.no/dokument/NLE/lov/1814-05-17", "https://lovdata.no/dokument/NL/lov/1981-05-22-25/KAPITTEL_4-3", "https://lovdata.no/dokument/NL/lov/1981-05-22-25/KAPITTEL_4-6", "https://lovdata.no/dokument/NL/lov/1981-05-22-25/KAPITTEL_4-7", "https://lovdata.no/dokument/NL/lov/1981-05-22-25/KAPITTEL_4-10", "https://lovdata.no/dokument/NL/lov/2024-12-13-76", "https://lovdata.no/dokument/NL/lov/2020-06-19-77", "https://eucrim.eu/documentation/ratifications/second-additional-protocol-to-the-convention-on-cybercrime-on-enhanced-co-operation-and-disclosure-of-electronic-evidence/", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, no, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Norway: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/no_norway.md).

This note is research, not legal advice. The Constitution was read in Lovdata's English translation; the Criminal Procedure Act (straffeprosessloven, 1981), the Electronic Communications Act (ekomloven, 2024, in force 1 January 2025) and the Intelligence Service Act (etterretningstjenesteloven, 2020) were read in Norwegian on lovdata.no today. Translations of statute wording below are the author's own.

## Plain summary

Norway's constitution protects your home and your communication, and allows home searches only in criminal cases. A court normally has to decide a home search, an order to hand over records, and any interception; prosecutors and police can act first only when waiting would be dangerous to the investigation. Records we host can be seized by decision of the prosecuting authority or demanded under a court order, and the authorities may postpone telling you. Internet access providers must keep IP address assignments for twelve months, but that duty does not cover an ordinary hosted service. During a search the police can order anyone who deals with a computer system to give the information needed to get in, and may force a fingerprint or face unlock.

## Constitutional protection of the home and of communications

Constitution Art. 102: "Everyone has the right to the respect of their privacy and family life, their home and their communication. Search of private homes shall not be made except in criminal cases" (primary, official English translation). The article does not itself name a judge; that requirement is statutory. Norway is also bound by ECHR Art. 8.

## Search and seizure in the home

- A home may be searched where someone is suspected on reasonable grounds ("skjellig grunn") of an act punishable by imprisonment (s. 192, primary).
- "Without the person's written consent, a search ... may only be made by decision of the court." If there is danger in delay, the prosecuting authority may decide (s. 197, primary).
- A police officer may search without such a decision when the suspect is caught or pursued in the act or on fresh tracks, or when there is strong suspicion of an act punishable by more than six months' imprisonment and imminent danger that the purpose would otherwise be lost (s. 198, primary).
- Computers: when a data system is searched "the police may order anyone who deals with the data system to give the necessary information to give access to the data system or to open it using biometric authentication"; refusal of biometric unlocking may be overcome by force, decided by the prosecuting authority, or by police on the spot if delay is dangerous (s. 199 a, primary).

## Access to data held by a service provider

- Seizure of things the holder will not hand over voluntarily is decided by the prosecuting authority, in writing as far as possible (s. 205). The court may order a holder who has a duty to testify to hand over things of evidential value; if delay endangers the investigation the prosecutor's order suffices and must be put to the court for approval as soon as possible (s. 210). A court may order future delivery for up to four weeks at a time for offences punishable by five years or more (s. 210 b) (primary). These rules apply to any holder, including a hosting service.
- Preservation: the prosecuting authority may order stored data to be secured for up to 90 days at a time; the person controlling the data must be told (s. 215 a, primary).
- Traffic and location data from the owner or provider of a network or service: court order, offence punishable by five years or more or listed offences (s. 216 b second paragraph letter d); prosecutor in urgent cases, to the court within 24 hours (s. 216 d) (primary).
- Subscriber data: the provider's duty of confidentiality does not prevent giving the police or prosecuting authority subscription information or an electronic communications address, and such a request "shall be complied with" (Electronic Communications Act s. 3-10 third and fourth paragraphs). Retained IP data is released to police on written request for offences punishable by three years or more and listed offences (s. 3-14) (primary).
- The Electronic Communications Act binds a "tilbyder", a person offering others access to an electronic communications network or service (s. 1-5 no. 11); providers of public networks and services must register with the ministry (s. 2-1). Tier 0 is probably not such a provider. Data centre operators must register, and regulations may require that police and the security services get quick access to customer lists (s. 3-7); this concerns the data centre we rent from, not us (primary).

## Interception and real-time collection

The court may permit communications interception for offences punishable by ten years or more and listed offences; the police may order the owner or provider of the network or service to give the necessary assistance (s. 216 a). Covert reading of non-public data in a computer system (dataavlesing) also needs a court order (s. 216 o). Providers of public networks and services must arrange them so that statutory access to information about end users and communications is secured, with the state covering extra operating costs (Electronic Communications Act s. 3-12) (primary).

## Data retention duties

Providers of public electronic communications networks and services must store, for investigating serious crime, the information needed to identify subscribers from a public IP address and a time (and port number where addresses are shared) for twelve months; "destination information shall not be stored" (s. 3-13). Other traffic data must be deleted or anonymised when no longer needed (s. 3-11) (primary). No court ruling striking this down was found. A hosted service that is not a provider under the Act has no retention duty.

## Intelligence and national security access

The Intelligence Service may collect electronic communication crossing the Norwegian border and store metadata in bulk for up to 18 months (Intelligence Service Act ss. 7-1, 7-7). Providers under the Electronic Communications Act and providers of publicly available internet-based communication or messaging services must mirror selected traffic streams when ordered (s. 7-2). Orders need a ruling of Oslo District Court (ss. 8-1, 8-2); in urgent cases the chief of the service may act and must go to the court within 24 hours (s. 8-10). The parliamentary EOS Committee oversees and can ask the court to stop unlawful activity (ss. 2-6, 7-12) (primary). The Police Security Service's powers were not read.

## Secrecy, notice and transparency

"Everyone shall keep secret that communications control has been requested or decided in a case" (Criminal Procedure Act s. 216 i). Those subject to the intelligence facilitation duty must keep it secret (Intelligence Service Act s. 7-4). The suspect and the person controlling the equipment must be told when communications control ends; the court may postpone and, if the case is dropped, dispense with notice (s. 216 j). Notice of a seizure may be postponed by the prosecuting authority for up to eight weeks (s. 208 a) (primary). No rule on transparency reports was found.

## Compelled decryption and assistance

Criminal Procedure Act s. 199 a (above) applies to "anyone who deals with the data system", which covers administrators and providers as well as the owner, and extends to seized systems. How far it can compel a suspect to reveal a password, given the privilege against self-incrimination, was not established. No encryption licensing was found.

## Cross-border requests

- Budapest Convention: party (secondary: Wikipedia citing the Council of Europe Treaty Office). Second Additional Protocol: signed 9 July 2025, no ratification listed (secondary: eucrim ratification table).
- CLOUD Act: no agreement found.
- EEA: Norway is an EEA state, so the GDPR applies through the EEA Agreement (see the privacy law note). The EU e-Evidence Regulation is a justice and home affairs measure; one secondary directory states it does not apply in Norway, and no official confirmation was found. The EU Charter and the CJEU retention case law described in [the EU note](eu_european-union.md) do not bind Norway directly.
- Foreign requests for stored data go through mutual legal assistance (ss. 203, 210 refer to them).

## What MineDefender must build

- Intake check: a court ruling (kjennelse) for production or communications data (ss. 210, 216 b), or a written decision of the prosecuting authority for seizure, preservation or urgent production (ss. 205, 215 a, 210 second paragraph); for urgent orders, record whether court approval followed.
- Preservation hold for up to 90 days per order (s. 215 a); compatible with the owner rule, with customer deletion requests queued during a hold.
- Audit record per request, access-restricted (s. 216 i).
- Delayed-notice queue: notify the customer unless notice has been postponed under ss. 208 a, 210 c or 216 j or the request falls under s. 216 i; record the expiry of each postponement.
- Transparency counters; publication of aggregate figures is not addressed in the provisions read.
- No retention conflict: the twelve-month IP duty binds public network and service providers only (s. 3-13). Confirm with counsel that Tier 0 is not a "tilbyder".
- Hold no customer keys and no credentials to customers' systems, since s. 199 a reaches anyone who deals with the system.
- Ask the Norwegian data centre what s. 3-7 regulations require it to disclose about its customers.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Norway.** We hold only connection metadata. Norwegian authorities can obtain records we hold through a court order, or through a seizure decided by the prosecuting authority; in urgent cases a prosecutor may order us to hand data over first and seek the court's approval afterwards. The authorities may postpone telling you, and in some cases we are required to keep a request secret. We will check that each demand comes from the proper authority, hand over only what it covers, and tell you when the law allows.

**Your data in your home in Norway.** If you use LocalDefender, we hold nothing. The constitution allows a home search only in a criminal case, and it generally requires a court decision unless you consent in writing. Prosecutors or police may act without a court when waiting would be dangerous to the investigation. During a search the police may order people who use or run a computer system to provide the information needed to open it, and may use force to unlock it with a fingerprint or face.

## Open points and uncertainty

- Unverified: whether the e-Evidence Regulation has any EEA or bilateral effect for Norway; Budapest Convention dates.
- Not read: the Police Act and Police Security Service rules on preventive measures; the 2026 amendment to the Electronic Communications Act (Act of 19 June 2026 no. 48, in force 1 January 2027) noted on Lovdata; regulations under ss. 3-7, 3-12 and 3-13.
- The scope of s. 199 a against a suspect's password is unsettled in this note.
