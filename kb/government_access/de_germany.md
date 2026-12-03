---
type: GovernmentAccessLaw
title: "Germany: government access to data"
description: "The Basic Law makes the home inviolable and reserves searches to a judge except in exigent circumstances; a court can order a hosting provider to surrender stored records and usage data, while police and prosecutors can demand subscriber data without a court."
jurisdiction: "Germany"
code: de
region: Europe
constitutional_home_protection: "yes (Basic Law Art. 13)"
constitutional_communications_secrecy: "yes (Basic Law Art. 10)"
home_search_authority: "judge: Code of Criminal Procedure (StPO) s. 105(1); Basic Law Art. 13(2)"
home_search_warrantless_exceptions: "exigent circumstances (prosecutor or its investigators, StPO s. 105(1)); consent not expressly regulated in the provisions read"
provider_content_authority: "judge: StPO ss. 94, 95, 98(1) (seizure by the court; in exigent circumstances the prosecution office and its investigators)"
provider_metadata_authority: "judge: StPO ss. 100g, 100k with s. 101a (court; prosecutor in exigent circumstances, lapses unless confirmed in three working days)"
provider_subscriber_data_authority: "mixed: StPO s. 100j and TDDDG s. 22 (prosecutor or police request, no court; court only for passwords and access data)"
hosted_service_in_scope: "yes: StPO ss. 100j(1) no. 2 and 100k and TDDDG ss. 22-24 reach anyone who commercially provides digital services"
interception_authority: "judge: StPO ss. 100a, 100e(1) (prosecutor in exigent circumstances)"
interception_capability_duty: "yes: operators of telecommunications installations used for publicly available telecommunications services (TKG s. 170(1)); not a hosting service"
data_retention_mandate: "struck-down (TKG ss. 175-176, ten weeks, still in the statute book; held contrary to EU law in CJEU C-793/19 SpaceNet; an IP-address retention bill is pending)"
intelligence_access_without_court: "yes: Article 10 Act measures are ordered by a ministry and reviewed by the G 10 Commission, not a court"
gag_order: "yes: TDDDG ss. 22(5), 24(4) and TKG s. 174(6) (silence towards the person and third parties); StPO s. 95a(6); Article 10 Act s. 17"
notice_to_person: "required-after (StPO ss. 101(4)-(6), 100j(4), 95a(4); may be deferred, court approval after 12 months)"
compelled_decryption: "no (TDDDG ss. 22-24: encryption 'remains unaffected'; stored passwords can be demanded under TDDDG s. 23 and StPO s. 100j(3) with a court order)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: high
read_depth: primary
sources: ["https://www.gesetze-im-internet.de/englisch_gg/englisch_gg.html", "https://www.gesetze-im-internet.de/englisch_stpo/englisch_stpo.html", "https://www.gesetze-im-internet.de/tkg_2021/BJNR185810021.html", "https://www.gesetze-im-internet.de/ttdsg/BJNR198210021.html", "https://www.gesetze-im-internet.de/g10_2001/BJNR125410001.html", "https://www.gesetze-im-internet.de/ebewmg/", "https://publications.europa.eu/resource/celex/62019CJ0793", "https://www.bundestag.de/ausschuesse/recht-verbraucherschutz/sitzungen/1216984-1216984"]
saved_text: []
tags: [government-access, de, europe]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Germany: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/de_germany.md).

This is research, not legal advice. The EU layer (Charter Arts. 7 and 8, the Court of Justice's data retention case law, the e-Evidence Regulation (EU) 2023/1543) is described in [the European Union note](eu_european-union.md) and applies in Germany.

## Plain summary

In Germany a search of your home generally needs a judge's order; only when there is no time to reach a judge may a prosecutor or the police investigators acting for the prosecutor order it. If your records sit on our servers in Germany, a court can order us to surrender them, and a prosecutor can do so in urgent cases subject to court confirmation. Police and prosecutors can ask us who an account belongs to without any court. We can be legally bound to keep such a request secret from you; the authorities must generally tell you afterwards, but they may delay that. The law read today does not make us decrypt anything, and Germany's general telecom data retention duty is not being applied after the EU court ruled against it. The biggest caveat is that intelligence services can obtain communications under an order from a ministry that is reviewed by a parliamentary commission, not by a court.

## Constitutional protection of the home and of communications

Basic Law (Grundgesetz), official English translation, read today:

- Art. 13(1): "The home is inviolable." Art. 13(2): "Searches may be authorised only by a judge or, when time is of the essence, by other authorities designated by the laws". Art. 13(3)-(5) allow acoustic surveillance of a home only on a judicial order (a panel of three judges for criminal prosecution).
- Art. 10(1): "The privacy of correspondence, posts and telecommunications shall be inviolable." Art. 10(2): restrictions only pursuant to a law; where they protect the free democratic basic order or the security of the state, the law may provide that the person is not informed and that court review is replaced by review by bodies appointed by the legislature.
- A right to informational self-determination and a right to the confidentiality and integrity of IT systems are derived by the Federal Constitutional Court from Arts. 2(1) and 1(1). Those judgments were not opened today.

## Search and seizure in the home

Code of Criminal Procedure (Strafprozessordnung, StPO), official English translation current to the Act of 17 July 2025, read today:

- s. 102: the premises of a suspect may be searched to arrest them or where "it may be presumed that the search will lead to the discovery of evidence". s. 103: other persons' premises only where "certain facts" show the person or object sought is there.
- s. 105(1): "Searches may be ordered only by the judge and, in exigent circumstances, also by the public prosecution office and its investigators".
- s. 98(1)-(2): seizure only by the court, in exigent circumstances by the prosecution and its investigators; an officer who seized without a court order must generally seek court confirmation within three days if the person was absent or objected.
- s. 110(3): electronic storage media may be examined during a search, and the examination "may also be extended to cover physically separate storage media insofar as they are accessible from the electronic storage medium if there is a concern that the data sought would otherwise be lost". A search of a home with a LocalDefender box can therefore reach the hosted copy if the box or a logged-in device gives access to it.
- s. 100b: covert remote search of an IT system for listed especially serious crimes, ordered by a special division of the regional court (s. 100e(2)).

## Access to data held by a service provider

- **Stored records (content)**: a holder must surrender an object of evidential value on request (s. 95(1)) and it is seized if not surrendered (s. 94(2)); the order is the court's, or in exigent circumstances the prosecution's (s. 98(1)).
- **Usage data of a digital service** (s. 100k): from "persons who, on a commercial basis, make available for use ... digital services", on suspicion of an offence of substantial significance or listed offences committed using the service; ordered by the court on the prosecutor's application, by the prosecutor in exigent circumstances with confirmation within three working days (ss. 101a(1a), 100e(1)).
- **Telecommunications traffic data** (s. 100g): same court procedure (s. 101a(1)); addressed to telecommunications providers.
- **Subscriber data** (s. 100j(1) no. 2; TDDDG s. 22): may be requested from digital service providers "insofar as it is necessary to establish the facts", including by reference to an IP address at a given time (s. 100j(2)); no court order. A court order is needed only for stored passwords and access data, and only for especially serious crimes (s. 100j(1) sentence 3 and (3); TDDDG s. 23).
- The provider must transmit "without delay" (s. 100j(5); TDDDG ss. 22(5), 24(4), read in German).
- Tier 0 is a commercially provided digital service, so it is in scope of ss. 95, 100j and 100k. It is not a telecommunications service.

## Interception and real-time collection

Telecommunications interception needs suspicion of a listed serious crime and a court order on the prosecutor's application; the prosecutor may order it in exigent circumstances but the order lapses unless a court confirms it within three working days; maximum three months, renewable (ss. 100a, 100e(1)). The duty to keep technical facilities for interception "at own cost" falls on whoever operates a telecommunications installation used for publicly available telecommunications services (Telecommunications Act, TKG, s. 170(1), read in German, text as amended 22 October 2026). A hosting service is not such an operator.

## Data retention duties

TKG ss. 175-176 still say that providers of publicly available telecommunications services to end users must store traffic data in Germany for ten weeks (s. 176(1) no. 1, read). The Court of Justice held general and indiscriminate retention of this kind contrary to EU law in SpaceNet (C-793/19 and C-794/19, 20 September 2022, operative part read). Unverified today: the later national court rulings and the regulator's non-enforcement. A government bill to make internet access providers store assigned IP addresses for three months is before the Bundestag (printed paper 21/6581, committee hearing 7 October 2026, per a search summary of the Bundestag page); no enactment was found. None of this is addressed to a hosting service.

## Intelligence and national security access

Under the Article 10 Act (G 10, read in German, as amended 20 March 2026), restrictions of telecommunications secrecy for the intelligence services are ordered by the competent federal ministry (s. 10 as referred to in s. 5) and the G 10 Commission "decides of its own motion or on complaints on the admissibility and necessity" of the measures, including on notification of those affected (s. 15(5)). This is the non-judicial review that Basic Law Art. 10(2) permits. The Federal Intelligence Service Act and the Federal Constitution Protection Act were not opened today.

## Secrecy, notice and transparency

- Providers must keep silence "towards the persons concerned and third parties" about a subscriber-data or usage-data request (TDDDG ss. 22(5), 24(4); TKG s. 174(6); breach of the TKG duty is a regulatory offence).
- When a court defers notifying the accused of a seizure from a third party (up to six months, renewable by three), it may also forbid the holder to disclose the seizure or surrender order (StPO s. 95a(1)-(2), (6)).
- Telecom providers may not tell anyone that communications are being intercepted (Article 10 Act s. 17).
- The authorities must notify those affected as soon as this no longer endangers the investigation; deferral beyond 12 months needs court approval (StPO s. 101(4)-(6)); similar for IP-based subscriber requests (s. 100j(4)).
- No rule on transparency reports was found; aggregate counts do not disclose a request "to the person concerned", but this was not confirmed.

## Compelled decryption and assistance

TDDDG ss. 22(5), 23(3) and 24(4) each say, after the duty to transmit: "Eine Verschlüsselung der Daten bleibt unberührt" (encryption of the data remains unaffected). No provision compelling a suspect to reveal a password was found in the StPO sections read; this was not searched exhaustively. No licensing of encryption was found.

## Cross-border requests

Germany is bound by the e-Evidence Regulation; an implementing act (Gesetz über Europäische Herausgabe- und Sicherungsanordnungen zu elektronischen Beweismitteln) is published on the federal law site and TDDDG s. 24a lets digital service providers process data to comply with European Production and Preservation Orders. See [the European Union note](eu_european-union.md). Germany is a party to the Budapest Convention according to a search summary of a Council document stating that all member states except Ireland are parties; the Council of Europe table could not be opened. No executive agreement with the United States under the CLOUD Act was found.

## What MineDefender must build

- An intake check that tells apart (a) a court order or exigent prosecutor order for stored records or usage data (StPO ss. 98(1), 100k, 101a(1a)), (b) a subscriber-data request, which needs no court but must be written or electronic and cite the statutory power (TDDDG s. 22(2)), and (c) a request for stored passwords, which needs a court order (StPO s. 100j(3)).
- A follow-up check that a prosecutor's exigent usage-data order was confirmed by a court within three working days (StPO s. 100e(1)).
- A secrecy flag per request: no customer notice for subscriber and usage-data requests (TDDDG ss. 22(5), 24(4)) or where a court has prohibited disclosure (StPO s. 95a(6)); a delayed-notice queue released only when the authority or court lifts the bar.
- A per-request audit record and aggregate transparency counters.
- Never store customer passwords or keys in a form we can read, because stored access data can be demanded (TDDDG s. 23); encrypted records may lawfully be handed over encrypted (TDDDG ss. 22(5), 24(4)).
- A designated addressee for European orders under the German implementing act and Directive (EU) 2023/1544.
- No retention duty and no interception-capability duty applies to a hosting service (TKG ss. 170, 175), so there is no conflict with "we keep nothing unless you ask".
- Warn customers that a home search can extend to remotely stored data reachable from a device found there (StPO s. 110(3)).

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Germany.** If you use the hosted copy, a German court can order us to hand over your stored connection records, and in urgent cases a public prosecutor can do so first and ask the court afterwards. Police and prosecutors can ask us, without a court, for the details of your account, such as your name and the address you registered. The law can oblige us to keep such a request secret from you. The authorities must generally tell you themselves once that no longer harms the investigation, but this can take a long time. We are not required to decrypt records for them, and we do not keep your password in a readable form. Authorities of other EU countries can also send us orders directly under EU rules.

**Your data in your home in Germany.** If you use LocalDefender, your records are on the box in your home and we hold no copy. Under the German constitution your home is inviolable. A search generally needs a judge's order; only when there is no time to reach a judge may a prosecutor or the police order it. During a search, officers may examine storage devices and may also reach data stored elsewhere that those devices can access.

## Open points and uncertainty

- Not opened today: Federal Constitutional Court case law on informational self-determination; the Federal Intelligence Service Act; the Constitution Protection Acts; state police laws, which contain their own preventive data powers.
- Unverified: current enforcement status of TKG ss. 175-176; whether the IP-address retention bill has been passed since 7 October 2026.
- Unverified: the content of the German e-Evidence implementing act beyond its title and table of contents.
- Unverified: Budapest Convention and Second Additional Protocol status from the Council of Europe table (HTTP 403).
- No practice report (for example Freedom House) was consulted, so "none-reported" means none was looked for beyond the sources listed.
- TKG, TDDDG and the Article 10 Act were read in German; translations here are ours.
