---
type: GovernmentAccessLaw
title: "Switzerland: government access to data"
description: "Federal Constitution Art. 13 protects the home and telecommunications; a public prosecutor (not a judge) orders home searches and seizures from a host, while telecommunications surveillance and metadata requests need approval by the compulsory measures court."
jurisdiction: "Switzerland"
code: ch
region: Europe
constitutional_home_protection: "yes (Federal Constitution Art. 13 para. 1)"
constitutional_communications_secrecy: "yes (Federal Constitution Art. 13 para. 1)"
home_search_authority: "prosecutor: Criminal Procedure Code Arts. 198, 241, 244"
home_search_warrantless_exceptions: "police without warrant where there is risk in delay (CrimPC Art. 241 para. 3); consent of the proprietor (Art. 244 para. 1); oral warrant in urgent cases (Art. 241 para. 1)"
provider_content_authority: "mixed: prosecutor seizure order for stored records (CrimPC Arts. 263, 265); prosecutor order plus compulsory measures court for telecommunications content (Arts. 269, 272)"
provider_metadata_authority: "mixed: prosecutor order approved by the compulsory measures court (CrimPC Art. 273); prosecutor seizure for ordinary business records (Art. 263)"
provider_subscriber_data_authority: "police: police, prosecutors and the intelligence service obtain it through the Surveillance Service without a court (SPTA Arts. 15, 21, 22)"
hosted_service_in_scope: "unclear: 'providers of derived communications services' (SPTA Art. 2 let. c) must tolerate surveillance and supply available metadata; whether Tier 0 is one is not settled, and any holder must hand over records under CrimPC Art. 265"
interception_authority: "mixed: prosecutor orders, compulsory measures court authorises within 5 days (CrimPC Arts. 269, 272, 274)"
interception_capability_duty: "yes: providers of telecommunications services; derived communications providers only if upgraded by the Federal Council (SPTA Arts. 26, 27 para. 3, 32)"
data_retention_mandate: "yes: 6 months of secondary (traffic) data, providers of telecommunications services (SPTA Art. 26 para. 5); not derived communications providers unless upgraded (Art. 22 para. 4, Art. 27 para. 3)"
intelligence_access_without_court: "no: the Federal Intelligence Service needs Federal Administrative Court authorisation plus ministerial clearance, except 24 hours in urgent cases (IntelSA Arts. 26, 29, 30, 31)"
gag_order: "yes: failing to keep surveillance secret is a contravention, fine up to CHF 100,000 (SPTA Art. 39 para. 1); confidentiality orders under CrimPC Art. 73 para. 2"
notice_to_person: "required-after (CrimPC Art. 279; IntelSA Art. 33), with deferral or waiver possible"
compelled_decryption: "provider (SPTA Art. 26 para. 2 let. c: remove encryption the provider applied); the accused is not obliged to hand over (CrimPC Art. 265 para. 2)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: a 2025 draft revision of the surveillance ordinances extending retention and identification duties to more online services drew strong industry and civil society opposition and was sent back for a second consultation in 2026 (Federal Council notice of 11 February 2026; EDRi open letter, not opened)"
confidence: high
read_depth: primary
sources: ["https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/1999/404/20240303/en/html/fedlex-data-admin-ch-eli-cc-1999-404-20240303-en-html-7.html", "https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/2010/267/20250401/en/html/fedlex-data-admin-ch-eli-cc-2010-267-20250401-en-html-2.html", "https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/2018/31/20230901/en/html/fedlex-data-admin-ch-eli-cc-2018-31-20230901-en-html-4.html", "https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/2017/494/20261101/en/html/fedlex-data-admin-ch-eli-cc-2017-494-20261101-en-html.html", "https://fedlex.data.admin.ch/filestore/fedlex.data.admin.ch/eli/cc/54/757_781_799/20261101/en/html/fedlex-data-admin-ch-eli-cc-54-757_781_799-20261101-en-html.html", "https://www.admin.ch/de/newnsb/EXv-JkPBAZuL", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://eucrim.eu/documentation/ratifications/second-additional-protocol-to-the-convention-on-cybercrime-on-enhanced-co-operation-and-disclosure-of-electronic-evidence/"]
saved_text: []
tags: [government-access, ch, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Switzerland: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ch_switzerland.md).

This note is research, not legal advice. The provisions cited were read today in the English texts on Fedlex (English is not an official language; the German, French and Italian texts prevail). Consolidations read: Constitution 3 March 2024; Criminal Procedure Code (CrimPC) 1 April 2025; Surveillance of Post and Telecommunications Act (SPTA, German BÜPF) 1 September 2023; Intelligence Service Act (IntelSA) 1 November 2026.

## Plain summary

Switzerland's constitution protects your home and your telecommunications. A home search is ordered in writing by a public prosecutor, not by a judge, and the police may search without a warrant when delay would be risky. Records we host can be seized from us by a prosecutor's order; live surveillance and traffic data of telecommunications need the approval of a court. Telecommunications providers must keep traffic data for six months, but that duty does not at present apply to an ordinary online service. People placed under surveillance must generally be told afterwards. A person accused of an offence cannot be forced to hand over items or keys.

## Constitutional protection of the home and of communications

Federal Constitution Art. 13 para. 1: "Every person has the right to privacy in their private and family life and in their home, and in relation to their mail and telecommunications." Para. 2 protects against misuse of personal data (primary). The article does not itself require a judge's order; restrictions follow the general rule on limiting fundamental rights (Art. 36, not read today).

## Search and seizure in the home

- Compulsory measures may be ordered by the public prosecutor, by the courts, and by the police where the law specifically provides (CrimPC Art. 198, primary).
- Searches need a written warrant; in urgent cases it may be oral and confirmed later. "If there is a risk in any delay, the police may ... carry out searches without a warrant" and must inform the competent authority immediately (Art. 241 paras 1, 3, primary).
- Dwellings may be searched only with the proprietor's consent, unless it is suspected that wanted persons, evidence or items to be seized are there or offences are being committed (Art. 244, primary).
- Data carriers and equipment for storing information may be searched if they are suspected to contain information liable to seizure (Art. 246). The holder may demand within three days that records be placed under seal; the authority may then not inspect them until the compulsory measures court decides (Arts. 248, 248a, primary). This sealing right is the main judicial safeguard for a seized LocalDefender box.

## Access to data held by a service provider

- Any holder must hand over items that should be seized; the authority may set a deadline under threat of penalty. The accused, persons with a right to refuse testimony, and companies that would incriminate themselves are exempt (CrimPC Art. 265 paras 1-3). Seizure is ordered by written warrant of the prosecutor (Art. 263 para. 2) (primary). A host holding a customer's records is such a holder, and can also claim sealing.
- Telecommunications content and real-time data: prosecutor's order, strong suspicion of a listed offence, authorisation by the compulsory measures court (Arts. 269, 272, primary).
- Telecommunications metadata: prosecutor's order approved by the compulsory measures court, strong suspicion of a felony or misdemeanour, reaching back six months (Art. 273, primary).
- Subscriber and identification data: providers supply it to the federal Surveillance Service, which passes it to police, prosecutors and the Federal Intelligence Service without court involvement (SPTA Arts. 15, 21, 22, primary).
- Scope: the SPTA binds providers of telecommunications services and, with lighter duties, "providers of services which are based on telecommunications services and enable one-way or multipath communication (providers of derived communications services)" (Art. 2 let. b, c). The latter must tolerate surveillance, give access to their facilities and supply the secondary data "available to them" (Art. 27 paras 1-2, primary). Whether Tier 0 is a derived communications service is unclear; no licence is involved.

## Interception and real-time collection

The prosecutor submits the order to the compulsory measures court within 24 hours and the court decides within five days (CrimPC Art. 274, primary). Providers of telecommunications services must deliver content and secondary data, grant access to their facilities and "remove any encryption they have applied" (SPTA Art. 26 paras 1-2, primary). The Federal Council may impose some or all of these duties on derived communications providers "of major economic importance or to a large number of users" (Art. 27 para. 3). State surveillance software is provided for in CrimPC Art. 269ter (heading read only).

## Data retention duties

Providers of telecommunications services "must retain the secondary telecommunications data of telecommunications for 6 months" (SPTA Art. 26 para. 5) and identification data for the customer relationship plus six months (Art. 21 para. 2, Art. 22 para. 2). Derived communications providers have no retention duty unless the Federal Council upgrades them (Art. 22 para. 4, Art. 27 para. 3) (primary). The thresholds are in the implementing ordinance (VÜPF), which was not read; its revision is pending (see below).

## Intelligence and national security access

The Federal Intelligence Service may carry out surveillance of telecommunications, intrusion into computer systems and searches of premises only with authorisation from the Federal Administrative Court and clearance by the head of the defence department after consulting two other ministers (IntelSA Arts. 26, 29, 30). In urgent cases the Director may order a measure immediately and must apply to the court within 24 hours (Art. 31). Cross-border cable signals may be recorded; purely domestic signals may not be used (Art. 39). There is an independent supervisory authority (Art. 76) (all primary; Arts. 40-43 on cable authorisation not read).

## Secrecy, notice and transparency

Anyone who wilfully "fails to preserve secrecy vis-à-vis third parties with regard to surveillance" is liable to a fine of up to CHF 100,000 (SPTA Art. 39 para. 1, primary). The director of proceedings may impose a time-limited confidentiality duty on persons involved in proceedings (CrimPC Art. 73 para. 2). The prosecutor must notify persons under surveillance at the latest when the preliminary proceedings end; the court may allow deferral or waiver (Art. 279). The intelligence service must notify within one month of the end of an operation, with exceptions (IntelSA Art. 33) (primary). No rule on transparency reports was found.

## Compelled decryption and assistance

Providers must remove encryption they themselves applied (SPTA Art. 26 para. 2 let. c). No provision requiring an individual to disclose a password was found; the accused is not required to hand over items (CrimPC Art. 265 para. 2 let. a). No licensing of encryption was found.

## Cross-border requests

- Budapest Convention: party (secondary: Wikipedia citing the Council of Europe Treaty Office). Second Additional Protocol: Switzerland is not listed as a signatory (secondary: eucrim ratification table).
- CLOUD Act: no executive agreement found; a search result from the Swiss Bankers Association says the Federal Council has been examining the question (secondary, page not opened).
- Blocking rule: Swiss Criminal Code Art. 271 punishes anyone who on Swiss territory, without lawful authority, carries out for a foreign state acts that are the responsibility of a public authority, with up to three years' custody (primary). Handing data on Swiss servers directly to a foreign authority can fall under it; foreign requests should come through mutual legal assistance.
- Switzerland is neither an EU nor an EEA member; the EU e-Evidence Regulation does not apply.

## What MineDefender must build

- Intake check: a written seizure or production order signed by a public prosecutor or court (CrimPC Arts. 198, 263 para. 2), or a surveillance request routed through the federal Surveillance Service with compulsory measures court approval (Arts. 272-274).
- A sealing workflow: on every seizure, consider requesting sealing within three days so that a court rules before the data is read (Art. 248).
- Refuse direct foreign demands for data on the Swiss instance and refer them to mutual legal assistance (Criminal Code Art. 271).
- Audit record per request, access-restricted, because disclosure of surveillance is punishable (SPTA Art. 39 para. 1).
- Delayed-notice queue: notify the customer of a seizure unless a confidentiality order under CrimPC Art. 73 para. 2 applies; never disclose SPTA surveillance.
- No retention conflict today: the six-month duty binds telecommunications service providers only (SPTA Art. 26 para. 5). Monitor the VÜPF revision; an upgrade under Art. 27 para. 3 would conflict with "we keep nothing unless you ask" and should trigger a deployment review.
- Hold no customer keys: the decryption duty covers only encryption the provider applied (Art. 26 para. 2 let. c).
- Minimising the hosted copy reduces exposure, since only data "available" must be supplied (Art. 27 para. 2).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Switzerland.** We hold only connection metadata. A Swiss public prosecutor can order us in writing to hand over records we hold; surveillance of telecommunications additionally needs the approval of a court. We can ask for seized records to be sealed so that a court decides before they are read. We may be forbidden to tell you about a surveillance measure, but Swiss law generally requires the authorities to inform the person concerned afterwards. We do not hand data on our Swiss servers directly to foreign authorities; they must generally go through the Swiss authorities.

**Your data in your home in Switzerland.** If you use LocalDefender, we hold nothing. A search of your home generally requires a written warrant from a public prosecutor, not a judge, and the police may act without a warrant if delay would be risky. You may ask within three days for seized devices and records to be sealed until a court decides. A person accused of an offence is not required to hand over items or passwords.

## Open points and uncertainty

- Unverified: Budapest Convention dates and Second Additional Protocol status (Council of Europe site returned 403); current state of any CLOUD Act talks.
- Not read: the implementing ordinance VÜPF and its thresholds for derived communications providers; the outcome of the second consultation; Constitution Art. 36; CrimPC Art. 113; cantonal police laws, which allow preventive measures outside criminal procedure.
- Whether Tier 0 is a "derived communications service" needs Swiss counsel.
- Any pending Strasbourg challenge to Swiss data retention was not checked.
