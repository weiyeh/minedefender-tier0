---
type: GovernmentAccessLaw
title: "Turkey: government access to data"
description: "A judge's decision protects the home and communications, with a prosecutor's written order allowed in urgent cases; a hosting provider must keep traffic data for one to two years and the intelligence service may demand records from any company."
jurisdiction: "Turkey"
code: tr
region: Europe
constitutional_home_protection: "yes (Art. 21)"
constitutional_communications_secrecy: "yes (Art. 22)"
home_search_authority: "judge: Criminal Procedure Code No. 5271 (CMK), Art. 119(1)"
home_search_warrantless_exceptions: "written order of the public prosecutor where delay is prejudicial (CMK Art. 119(1)); night search allowed in flagrante delicto or urgency (Art. 118(2))"
provider_content_authority: "judge: CMK Art. 134(1) (prosecutor in urgent cases, judge approval within 24 hours); seizure under Art. 127"
provider_metadata_authority: "mixed: judge, or prosecutor in urgent cases, for communication detection (CMK Art. 135(6)); intelligence service without a judge (Law No. 2937, Art. 6)"
provider_subscriber_data_authority: "prosecutor: CMK Art. 332 (written request, answer within ten days)"
hosted_service_in_scope: "yes: 'hosting provider' means anyone who provides or operates systems hosting services and content (Law No. 5651, Art. 2(1)(m))"
interception_authority: "judge: CMK Art. 135(1) (prosecutor in urgent cases); Law No. 2937, Art. 6 for intelligence (written order of the head of the service in urgent cases)"
interception_capability_duty: "unknown: telecommunications bodies must carry out interception requests at once (CMK Art. 137(1)); the technical capability rules were not read"
data_retention_mandate: "yes: traffic data for not less than one and not more than two years, hosting providers (Law No. 5651, Art. 5(3))"
intelligence_access_without_court: "yes: the intelligence service may obtain information, documents, data and records from any legal person, which may not refuse (Law No. 2937, Art. 6)"
gag_order: "unknown: not established in the provisions read"
notice_to_person: "required-after (CMK Art. 137(4), for interception where records are destroyed)"
compelled_decryption: "no (CMK Art. 134(2): devices may be seized if a password cannot be broken; no duty to disclose found)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores state surveillance 1 of 6 and provider data collection 0 of 6"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Turkey_2017?lang=en", "https://www.mevzuat.gov.tr/mevzuatmetin/1.5.5271.pdf", "https://www.mevzuat.gov.tr/mevzuatmetin/1.5.5651.pdf", "https://www.mevzuat.gov.tr/mevzuatmetin/1.5.2937.pdf", "https://freedomhouse.org/country/turkey/freedom-net/2025", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime"]
saved_text: []
tags: [government-access, tr, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Turkey: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/tr_turkey.md).

## Plain summary

In Turkey a judge must generally decide before the authorities search a home, search a computer or listen to communications. Where waiting would be harmful, a public prosecutor may give a written order first and a judge reviews it afterwards. A company that hosts data in Turkey is a "hosting provider" under the internet law: it must notify the regulator and keep traffic data for between one and two years. The national intelligence service may also demand data and records from any company, and the company may not refuse by pointing to its own rules. The biggest caveat is that this intelligence power needs no judge, and that a hosted instance would carry a legal duty to keep traffic logs.

## Constitutional protection of the home and of communications

Read in the English text on Constitute (as amended to 2017).

- Art. 20: private and family life; no search or seizure of a person, private papers or belongings without a judge's decision on listed grounds (national security, public order, prevention of crime and others), or the written order of an agency authorised by law where delay is prejudicial. That order goes to a judge within 24 hours and the judge decides within 48 hours of the seizure, "otherwise, seizure shall automatically be lifted". The same article gives the right to protection of personal data.
- Art. 21: "The domicile of an individual shall not be violated", with the same judge-or-urgent-order rule.
- Art. 22: "Privacy of communication is fundamental", again with the same rule.

## Search and seizure in the home

Criminal Procedure Code No. 5271 (CMK), read in Turkish on the official Mevzuat site.

- Standard: a search of the suspect's person, belongings, home or workplace is allowed on suspicion that evidence can be obtained (Art. 116(1); a footnote records that the wording of the standard was amended twice in 2014, so the current adjective should be checked).
- Authority: searches are made on a judge's decision, or in urgent cases on the prosecutor's written order, or if the prosecutor cannot be reached on the written order of the police chief. "However", a search in a home, workplace or closed non-public place needs a judge's decision or, in urgent cases, the prosecutor's written order (Art. 119(1)). The police chief alone cannot order a home search.
- Night: no search of a home at night, except in flagrante delicto, urgency or recapture (Art. 118).
- Seizure without a judge's decision goes to the judge within 24 hours and lapses unless confirmed within 48 hours (Art. 127(3)).
- Computers: a judge, or the prosecutor in urgent cases, may order a search of the suspect's computers, programs and files and the making of copies, where there are strong grounds of suspicion based on concrete evidence and no other way of getting the evidence; a prosecutor's order goes to the judge within 24 hours, and if not confirmed the copies are destroyed (Art. 134(1)). All data are backed up on seizure and a copy is given to the suspect (Art. 134(3)-(4)).

## Access to data held by a service provider

- Hosting providers: Law No. 5651 defines a hosting provider as any natural or legal person who provides or operates systems hosting services and content (Art. 2(1)(m)). It must keep the traffic data of the services it hosts for a period set by regulation, between one and two years, and keep it accurate, intact and confidential (Art. 5(3)). A provider that has not notified the regulator or fails these duties faces an administrative fine (Art. 5(6)). Tier 0 deployed in Turkey fits this definition.
- Stored content and records: the computer search and copy power in CMK Art. 134 and seizure under Art. 127 apply.
- Information requests: information requested in writing by a prosecutor, judge or court during an investigation must be answered within ten days (CMK Art. 332(1)).
- Communication detection (metadata of a suspect's telecommunications): judge's decision in the investigation, or the prosecutor in urgent cases (CMK Art. 135(6)).

## Interception and real-time collection

A judge, or the prosecutor in urgent cases with immediate submission to a judge who decides within 24 hours, may order that a suspect's telecommunications be listened to, recorded and signal data evaluated, on strong suspicion based on concrete evidence and where no other means exist (CMK Art. 135(1)). Officials of telecommunications bodies must carry out the request at once, and force may be used if they do not (Art. 137(1)).

## Data retention duties

Hosting providers: one to two years of traffic data (Law No. 5651, Art. 5(3)). The definition of traffic data is in Art. 2(1)(j) and includes the parties' IP addresses. A related provision, Art. 5(5), was annulled by the Constitutional Court on 8 December 2015 (noted in the official consolidated text); the retention duty in Art. 5(3) stands in the text read. Retention by telecom operators under the Electronic Communications Law No. 5809 was not read.

## Intelligence and national security access

Law No. 2937, Art. 6: the National Intelligence Organisation may take information, documents, data and records from public bodies, banks and "other legal persons", may use their archives, data-processing centres and communications infrastructure, and those asked "may not refuse" by relying on their own legislation. For intercepting telecommunications the same article requires a judge's decision or, in urgent cases, the written order of the head of the service or a deputy, submitted to a judge within 24 hours. No independent oversight body was identified in the text read.

## Secrecy, notice and transparency

Where interception records are destroyed, the prosecutor's office or court informs the person in writing of the reason, scope, duration and result within fifteen days of the end of the investigation or prosecution (CMK Art. 137(4)). No provision on provider secrecy or on transparency reports was established.

## Compelled decryption and assistance

If a computer cannot be entered because a password cannot be broken, the device may be seized so that it can be decrypted and copied, and must then be returned without delay (CMK Art. 134(2)). No duty on a suspect or a provider to hand over a password was found in the articles read.

## Cross-border requests

Turkey is a party to the Budapest Convention (secondary: Wikipedia list of parties; the Council of Europe page refused automated access). Its status under the Second Additional Protocol was not confirmed. No CLOUD Act agreement with the United States was found.

## What MineDefender must build

- Hosting-provider notification to the regulator before launch (Law No. 5651, Art. 5(6)).
- A traffic-log retention store for one to two years (Art. 5(3)). This conflicts with "we keep nothing unless you ask" for the hosting-level logs and must be disclosed; it does not require deleting customer data on a timer.
- Legal-process intake that checks for a judge's decision, or a prosecutor's written order plus judge approval within 24 hours (CMK Arts. 119, 127, 134, 135), and a ten-day response clock for written information requests (Art. 332).
- A separate path for intelligence service demands, which cannot be refused (Law No. 2937, Art. 6), with a per-request audit record.
- Customer notification by default, with a delayed-notice queue for cases where counsel advises secrecy applies (not established in the text read).
- Keep no customer keys: nothing read compels disclosure of keys we do not hold.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Turkey.** If your data is stored on our servers in Turkey, a judge can generally order us to hand over or allow copying of your records, and in urgent cases a public prosecutor can order this first and seek a judge's approval within 24 hours. The national intelligence service can also require records from companies without a judge. As a hosting provider we must by law keep traffic data about the hosted service for between one and two years.

**Your data in your home in Turkey.** If you keep your data only on your own device at home, a search of your home generally needs a judge's decision. Where delay would be harmful, a public prosecutor's written order is enough. If your computer is searched or seized you are generally entitled to a copy of the backup taken.

## Open points and uncertainty

- The current wording of the suspicion standard in CMK Art. 116(1) after the 2014 amendments was not resolved from the footnotes.
- Law No. 5809 (telecom retention, lawful-interception capability), Police Powers Law No. 2559 (preventive interception) and the implementing regulations under Law No. 5651 were not read (unverified).
- Provider secrecy duties and any transparency-report rules: unknown.
- Budapest Convention and Second Protocol status: secondary only.
- Freedom House's 2025 page gave scores without narrative.
