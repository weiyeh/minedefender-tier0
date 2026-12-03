---
type: GovernmentAccessLaw
title: "Hong Kong: government access to data"
description: "The Basic Law protects homes and communications and ordinary searches need a magistrate's warrant, but in national security cases a senior police officer may search without a warrant, the Chief Executive authorises interception, and passwords can be demanded."
jurisdiction: "Hong Kong"
code: hk
region: Asia-Pacific
constitutional_home_protection: "yes (Basic Law Art. 29: arbitrary or unlawful search prohibited; no express warrant clause)"
constitutional_communications_secrecy: "limited (Basic Law Art. 30: authorities may inspect communications under legal procedures for public security or criminal investigation)"
home_search_authority: "mixed: magistrate's warrant (Police Force Ordinance Cap. 232 s. 50(7)); in national security cases a magistrate's warrant or an Assistant Commissioner of Police without warrant (Implementation Rules Cap. A303 Sch. 1 ss. 2-3)"
home_search_warrantless_exceptions: "entry to arrest (Cap. 232 s. 50(3)-(4)); search on apprehension of the person and place of arrest (s. 50(6)); national security cases where a warrant is not reasonably practicable (Cap. A303 Sch. 1 s. 3)"
provider_content_authority: "mixed: magistrate's search warrant (Cap. 232 s. 50(7)); Court of First Instance production order (Cap. 455 s. 4; Cap. A303 Sch. 7 s. 2); national security search without warrant (Cap. A303 Sch. 1 s. 3)"
provider_metadata_authority: "mixed: same instruments as content; no separate metadata statute found"
provider_subscriber_data_authority: "mixed: same instruments; in national security cases an identity record may be required from a service provider on a magistrate's warrant or, in urgency, by an Assistant Commissioner without warrant (Cap. A303 Sch. 4)"
hosted_service_in_scope: "yes: search warrants and production orders bind whoever holds the material; Cap. A303 Sch. 4 names 'hosting service provider' expressly"
interception_authority: "mixed: panel judge (Cap. 589 s. 8); head of department in emergencies (s. 20); the Chief Executive in national security cases (Cap. A303 Sch. 6 s. 4)"
interception_capability_duty: "unknown: a person named in an authorisation must give reasonable assistance (Cap. 589); a standing capability duty in licence conditions was not checked"
data_retention_mandate: "no (none found in the ordinances read; not exhaustively searched)"
intelligence_access_without_court: "yes: in national security cases the Chief Executive authorises interception and covert surveillance (Cap. A303 Sch. 6) and police may search electronic equipment without warrant (Sch. 1 s. 3)"
gag_order: "unknown: no express provider non-disclosure rule was located in the provisions read; Cap. 589 keeps authorisations out of court proceedings"
notice_to_person: "not-required (Cap. 589 s. 48 requires notice only where interception was carried out without authority)"
compelled_decryption: "both (Cap. A303 Sch. 1 ss. 4-5: password or decryption method from a 'specified person', 1 year and HK$100,000; Sch. 4: decryption assistance from service providers)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom in the World 2025 says the National Security Law 'permits warrantless surveillance and wiretapping' and that national security judges are selected by the Chief Executive"
confidence: medium
read_depth: primary
sources: ["https://www.basiclaw.gov.hk/en/basiclaw/chapter3.html", "https://resource.data.one.gov.hk/doj/data/hkel_c_leg_cap_1_cap_300_en.zip", "https://resource.data.one.gov.hk/doj/data/hkel_c_leg_cap_301_cap_600_en.zip", "https://resource.data.one.gov.hk/doj/data/hkel_c_instruments_en.zip", "https://freedomhouse.org/country/hong-kong/freedom-world/2025"]
saved_text: []
tags: [government-access, hk, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Hong Kong: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/hk_hong-kong.md).

This note is research, not legal advice. Ordinances were read from the Department of Justice's Hong Kong e-Legislation bulk data (current versions): Cap. 232 (version of 24 August 2025), Cap. 589 (10 December 2020), Cap. 455 (19 September 2025) and Cap. A303 (23 March 2026).

## Plain summary

Hong Kong has two tracks. For ordinary crime, the police need a magistrate's warrant to search premises, including a data centre or a home, and a specially appointed panel judge must authorise interception. For offences "endangering national security", the rules are much looser: an Assistant Commissioner of Police can authorise a search of a place or of electronic equipment without any warrant when getting one is not reasonably practicable, the Chief Executive rather than a judge authorises interception, and the police can demand passwords on pain of imprisonment. Rules amended in March 2026 name hosting service providers and allow the police to require identity records and decryption help from them. The person affected is generally not told. National security is defined broadly, so the looser track is the caveat a customer must understand.

## Constitutional protection of the home and of communications

- Basic Law Art. 29: "The homes and other premises of Hong Kong residents shall be inviolable. Arbitrary or unlawful search of, or intrusion into, a resident's home or other premises shall be prohibited" (read through a fetch tool's extract of basiclaw.gov.hk).
- Art. 30: freedom and privacy of communication are protected by law; the authorities may inspect communications only in accordance with legal procedures for public security or the investigation of criminal offences (summary from the same extract).
- Art. 39 keeps the ICCPR in force as applied to Hong Kong; restrictions on rights must be prescribed by law.
- Neither article requires a judge's order in terms.

## Search and seizure in the home

- Police Force Ordinance (Cap. 232) s. 50(7): where it appears to a magistrate "upon the oath of any person that there is reasonable cause to suspect" that a building or place holds any document or article likely to be of value to the investigation of an offence, the magistrate may issue a warrant to enter, by force if necessary, search and take possession (primary).
- Without a warrant: a police officer may demand entry to a place where a person to be arrested is believed to be, and may break in if a warrant could not be obtained in time (s. 50(3)-(4)); on apprehension the officer may search the person and "the place at which he has been apprehended" and take items of value to the investigation (s. 50(6)).
- National security: Implementation Rules for Article 43 of the National Security Law (Cap. A303) Sch. 1 s. 2: a magistrate may issue a warrant to search a "place", which is defined to include "any electronic equipment". Sch. 1 s. 3: a police officer of the rank of Assistant Commissioner or above may authorise the same powers "without a warrant" if there is reasonable ground to suspect that specified evidence is there and "for any reason it would not be reasonably practicable to obtain a warrant" (primary).
- Electronic equipment: the power covers anything "in the equipment" or "accessible by means of the equipment", and includes accessing it, decrypting material, copying and transferring (Sch. 1 ss. 2(3)(b), 4(1)). These provisions carry the marker L.N. 27 of 2026.

## Access to data held by a service provider

- Ordinary crime: no dedicated statute on stored communications data was found. The instruments are the magistrate's search warrant (Cap. 232 s. 50(7)) and, for organised and specified serious crime, a production order from the Court of First Instance requiring the person in possession to produce material or give access, normally within 7 days (Organized and Serious Crimes Ordinance, Cap. 455, s. 4), with a search warrant under s. 5.
- National security: on the Secretary for Justice's ex parte application, the Court of First Instance may order a person, or persons of a description, to furnish information or produce material (Cap. A303 Sch. 7 s. 2); failure without reasonable excuse carries HK$100,000 and one year (Sch. 7). Obligations of secrecy are no excuse.
- Service providers: Cap. A303 Sch. 4 defines "service provider" as a platform service provider, a hosting service provider or a network service provider. A magistrate may issue a warrant, and in urgency an Assistant Commissioner may act without one, requiring a service provider to provide an "identity record" or "decryption assistance" in respect of an electronic message endangering national security (Sch. 4). The same Schedule contains message-removal powers.
- The same rules apply to content, metadata and subscriber data; the law does not distinguish them.
- The Personal Data (Privacy) Ordinance (Cap. 486) s. 58 ("Crime, etc.") contains an exemption relevant to voluntary disclosure to investigators; its terms were not re-read today.

## Interception and real-time collection

- Interception of Communications and Surveillance Ordinance (Cap. 589): an officer of the Police, Customs and Excise or the ICAC applies in writing, on affidavit, to a panel judge (s. 8). Panel judges are 3 to 6 judges appointed by the Chief Executive on the Chief Justice's recommendation (s. 6). An authorisation lasts up to 3 months and is renewable (s. 10). The head of department may issue an emergency authorisation where there is imminent risk of death, serious harm, substantial property damage, serious threat to public security or loss of vital evidence (s. 20).
- "Interception" means inspecting contents in the course of transmission; stored data is outside Cap. 589.
- An authorisation may require any person named in it to give reasonable assistance to execute it (Cap. 589, provision on what a prescribed authorisation authorises, subsection (5)).
- National security: the police apply to the Chief Executive, who may authorise interception and covert surveillance for up to 6 months, renewable (Cap. A303 Sch. 6 s. 4). No judge is involved.
- Telecommunications Ordinance (Cap. 106) s. 33: the Chief Executive may order interception of classes of messages to provide facilities for executing Cap. 589 authorisations; the order does not itself authorise obtaining contents.

## Data retention duties

- No general retention duty was found in the ordinances read. Licence conditions of telecommunications licensees were not checked.

## Intelligence and national security access

- As above: Cap. A303 Sch. 1 (warrantless search), Sch. 4 (identity records and decryption from service providers), Sch. 6 (Chief Executive's authorisation), Sch. 7 (production).
- Oversight of Cap. 589 is by the Commissioner on Interception of Communications and Surveillance. For Sch. 6, supervision arrangements were not read. The Safeguarding National Security Ordinance (Instrument A305, 2024) was downloaded but not analysed.

## Secrecy, notice and transparency

- Cap. 589 s. 48: the Commissioner notifies a person only where interception or surveillance was carried out without the authority of a prescribed authorisation. Lawful interception is not notified.
- Cap. 589 bars evidence or questions in court suggesting that an authorisation exists or that someone was required to assist.
- An express non-disclosure duty on providers was not located in the provisions read; whether we could tell a customer about a national security demand is unresolved and must be treated as "no" until counsel confirms.
- Nothing was found on transparency reports.

## Compelled decryption and assistance

- Cap. A303 Sch. 1 s. 4(2): the police may require a "specified person" to provide "any password, or other decryption method" and other reasonable assistance. A specified person includes the suspect and anyone who owns, controls, is authorised to access, uses or has used the equipment, or knows the password (s. 4(3)).
- Sch. 1 s. 5: failure is an offence, HK$100,000 and one year; self-incrimination and secrecy obligations are no excuse; reasonable excuse is a defence. False statements: HK$500,000 and three years (s. 6).
- This applies to an individual at home and to a company and its staff. Service providers may also be required to give decryption assistance (Sch. 4).
- No equivalent general power for ordinary crime was found.

## Cross-border requests

- Hong Kong is not a party to the Budapest Convention in its own right and has no CLOUD Act agreement (not confirmed from a primary source).
- Cap. 455 s. 4 allows the Secretary for Justice to seek a production order for material "whether in Hong Kong or ... elsewhere".
- Mutual legal assistance rules and blocking rules were not researched.

## What MineDefender must build

- Intake with two tracks: (a) ordinary, requiring a magistrate's warrant (Cap. 232 s. 50(7)) or a Court of First Instance order (Cap. 455 s. 4); (b) national security, accepting a magistrate's warrant, a court order under Sch. 7, or a written authorisation by an Assistant Commissioner of Police under Cap. A303 Sch. 1 s. 3 or Sch. 4, with the rank and the stated ground recorded.
- A per-request audit record noting which track and which instrument was used.
- A decision, taken before deployment, on encryption design: staff who know a password or decryption method are "specified persons" and can be compelled (Cap. A303 Sch. 1 ss. 4-5). Keeping keys only with the customer limits what we can be made to decrypt.
- A held-notice queue: no customer notification on national security requests unless counsel confirms it is lawful.
- Transparency counters, published only for the ordinary track unless counsel clears more.
- No retention build: no retention mandate was found, so "we keep nothing unless you ask" is compatible on what was read.
- Minimisation works: only what we hold, or can reach from our equipment, can be taken.
- The breadth of track (b) is a material deployment risk to put to the owner.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Hong Kong.** If your records are stored on our servers in Hong Kong, the police generally need a warrant from a magistrate or an order from a court to take them. There is an important exception: in cases the authorities treat as endangering national security, a senior police officer may authorise a search of our systems without a warrant, and we and our staff can be required, under threat of imprisonment, to provide passwords or help with decryption. We may not be able to tell you when this happens.

**Your data in your home in Hong Kong.** The Basic Law says your home is inviolable and prohibits arbitrary or unlawful search. The police generally need a magistrate's warrant to search it; they may enter without one to make an arrest, and in national security cases a senior police officer may authorise a search without a warrant. In those cases you can be required to give the password to your own device. If your data is kept only at home, we hold nothing to hand over.

## Open points and uncertainty

- Unverified: whether a provider is forbidden to disclose a national security demand (no express provision located); the section number of the Cap. 589 assistance provision.
- Unverified: Basic Law Art. 30 exact wording (read as a tool summary); PDPO s. 58 terms.
- Unverified: telecommunications licence conditions on interception capability and record keeping; Budapest and CLOUD Act status.
- Not analysed: the National Security Law itself beyond Art. 43's implementation rules, the Safeguarding National Security Ordinance 2024, the powers of the mainland Office for Safeguarding National Security in Hong Kong, the Protection of Critical Infrastructures (Computer Systems) Ordinance, and case law on warrantless searches of phones.
- The March 2026 amendments (L.N. 27 of 2026) were read as consolidated text; what exactly changed was not compared with the earlier version.
