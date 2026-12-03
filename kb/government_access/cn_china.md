---
type: GovernmentAccessLaw
title: "China: government access to data"
description: "The constitution protects the home and correspondence, but searches and data demands are approved inside the police, procuratorate or state security organs, never by a judge, and every network operator must assist and keep logs for six months."
jurisdiction: "China"
code: cn
region: Asia-Pacific
constitutional_home_protection: "limited (Constitution Art. 39: unlawful search prohibited; no judicial warrant requirement)"
constitutional_communications_secrecy: "limited (Constitution Art. 40: public security and procuratorial organs may censor correspondence for state security or criminal investigation)"
home_search_authority: "police: Criminal Procedure Law Arts. 136, 138; MPS Procedural Provisions (Order 159, 2020) Art. 222, head of a public security organ at county level or above"
home_search_warrantless_exceptions: "emergency during arrest or detention (CPL Art. 138; MPS Provisions Art. 224); state security inspections on internal approval (Counter-Espionage Law Arts. 25, 28)"
provider_content_authority: "police: CPL Arts. 54, 137, 143; MPS Provisions Art. 62 (evidence collection notice approved by head of the case-handling department); Data Security Law Art. 35"
provider_metadata_authority: "police: same provisions as content; the law draws no distinction between content, metadata and subscriber data"
provider_subscriber_data_authority: "police: same provisions as content; real-identity registration required by Cybersecurity Law Art. 26"
hosted_service_in_scope: "yes: 'network operator' means owners and administrators of networks and network service providers (Cybersecurity Law Art. 78(3)); duties are not limited to licensed telecom carriers"
interception_authority: "executive: CPL Arts. 150-152 'technical investigation measures' on 'strict approval procedures'; MPS Provisions Art. 265, head of a public security organ at districted-city level or above"
interception_capability_duty: "yes: telecom operators and internet service providers must provide technical interfaces and decryption (Counter-Terrorism Law Art. 18); all network operators must give technical support and assistance (Cybersecurity Law Art. 30)"
data_retention_mandate: "yes: network logs not less than six months, all network operators (Cybersecurity Law Art. 23(3))"
intelligence_access_without_court: "yes: National Intelligence Law Arts. 7, 14-16 and Counter-Espionage Law Arts. 25, 28, 41 on internal approval only; no court or independent oversight body"
gag_order: "yes: CPL Art. 152 para. 4 (confidentiality of technical investigation); National Intelligence Law Art. 7; Counter-Espionage Law Art. 8"
notice_to_person: "not-required (no notice provision found in the texts read)"
compelled_decryption: "provider (Counter-Terrorism Law Arts. 18, 84; Cybersecurity Law Arts. 30, 70); individual: unknown under rules in force (a 2026 draft MPS rule would add it)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: Freedom on the Net 2025 scores China 0 of 6 on state surveillance (C5) and 0 of 6 on provider data collection (C6)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/China_2018?lang=en", "https://www.chinalawtranslate.com/en/criminal-procedure-law-2018/", "https://www.nia.gov.cn/News/files/c1460628/1506344.pdf", "https://www.gjbmj.gov.cn/n1/2026/0421/c409088-40705863.html", "https://www.chinalawtranslate.com/en/national-intelligence-law-of-the-p-r-c-2017/", "https://www.chinalawtranslate.com/en/counter-terrorism-law-2015/", "https://www.chinalawtranslate.com/en/counter-espionage-law-2023/", "https://www.chinalawtranslate.com/en/cryptography-law/", "https://www.chinalawtranslate.com/?p=22621", "https://www.ecns.cn/m/cns-wire/2026-11-02/detail-ihfmqavp9420259.shtml", "https://freedomhouse.org/country/china/freedom-net/2025"]
saved_text: []
tags: [government-access, cn, asia-pacific]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# China: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/cn_china.md).

This note covers mainland China only. It is research, not legal advice.

## Plain summary

In mainland China no judge stands between the authorities and your data. A hosted copy on our servers there can be demanded by the police on a notice approved by a police department head, and by state security and intelligence bodies on their own internal approval. We would be legally bound to cooperate, to give technical help, and in some cases to keep the request secret. The law also obliges every network operator to keep network logs for at least six months, which conflicts with a service that keeps nothing unless the customer asks. A home in China may be searched on a warrant that the police issue to themselves, and without a warrant in an emergency during an arrest. The constitution's protection of the home and of correspondence is real on paper but leaves these powers intact.

## Constitutional protection of the home and of communications

- Art. 39: "The home of citizens of the People's Republic of China is inviolable. Unlawful search of, or intrusion into, a citizen's home is prohibited." No judge's order is required by the text (primary, English translation on Constitute).
- Art. 40: freedom and privacy of correspondence are protected, "except in cases where, to meet the needs of state security or of investigation into criminal offenses, public security or procuratorial organs are permitted to censor correspondence in accordance with procedures prescribed by law" (primary).
- There is no constitutional right to privacy or data protection as such, and no court that can strike down a statute for breaching these articles (the second point is general knowledge, not confirmed from a source today).

## Search and seizure in the home

- Criminal Procedure Law 2018 (CPL) Art. 136: investigators may search the person, belongings, residence and other places of suspects and of anyone who might conceal a criminal or evidence. Art. 138: a search warrant must be shown; "when conducting an arrest or taking someone into custody, a search may be carried out without a search warrant in emergency circumstances" (read in the China Law Translate unofficial English translation).
- The warrant is not judicial. Ministry of Public Security Procedural Provisions for Criminal Cases (Order 159, 2020) Art. 222: a search requires approval by the head of a public security organ at county level or above; Art. 224 lists the emergencies (weapons, explosives, likely destruction of evidence and similar) (primary, Chinese text).
- CPL Art. 139: the person searched, family, neighbours or other witnesses shall be present.
- State security organs may inspect "electronic equipment, facilities, and related programs and tools" of individuals and organisations on approval by the head of a state security organ at districted-city level or above, and may seal or seize them (Counter-Espionage Law 2023 Art. 25); Art. 28 allows inspection of persons, items and locations on the same approval (unofficial translation).
- A CPL amendment (55 articles) had its first reading at the NPC Standing Committee on 2 November 2026 and is not adopted (ecns.cn, secondary).

## Access to data held by a service provider

- CPL Art. 54: courts, procuratorates and public security organs may collect evidence from "relevant workplaces and individuals", who "shall truthfully provide evidence". Art. 137 sets a duty to hand over evidence on request. Art. 143 allows seizure of a suspect's mail and telecommunications through the postal and telecommunications bodies.
- MPS Provisions Art. 62: to obtain evidence from an organisation the police issue an evidence collection notice (调取证据通知书) approved by the head of the case-handling department, stating what is required and by when (primary).
- Data Security Law Art. 35: public security and state security organs obtaining data to safeguard national security or investigate crime must go through "strict approval procedures", and organisations and individuals "shall cooperate" (primary, Chinese text saved under docs/privacy_law/cn).
- Cybersecurity Law (as amended, in force 2026-01-01) Art. 30: network operators shall provide technical support and assistance to public security and state security organs; Art. 70: fines of 50,000 to 500,000 yuan for refusal (primary).
- Scope: "network operator" covers owners and administrators of networks and network service providers (Art. 78(3)). A hosted service is inside the definition. The law makes no distinction between content, metadata and subscriber data.
- Preservation: the published 2026 draft MPS rules on electronic data evidence would allow freezing of electronic data for up to six months, renewable (draft Art. 23), and an evidence notice for electronic data approved by the head of the case-handling department (draft Art. 37). The draft is not in force; the 2018 rules it replaces were not read today.

## Interception and real-time collection

- CPL Art. 150: after a case is filed, public security organs may use "technical investigative measures" for national security, terrorism, organised crime, major drug crime and other serious crimes "upon having completed strict approval procedures". Art. 151: approval lasts three months and is renewable.
- MPS Provisions Art. 264 defines the measures as record monitoring, location monitoring, communications monitoring and premises monitoring; Art. 265 gives approval to the head of a public security organ at districted-city level or above (primary). No court is involved.
- Counter-Terrorism Law Art. 18: telecommunications operators and internet service providers "shall provide technical interfaces, decryption and other technical support assistance"; Art. 84 sets fines from 200,000 yuan and detention of responsible staff for 5 to 15 days.

## Data retention duties

- Cybersecurity Law Art. 23(3): network operators must record network operation status and security events and keep the relevant network logs for not less than six months (primary).
- Art. 26: real-identity registration is required for network access, domain registration, and information publication or instant messaging services.
- No court has power to strike these down.

## Intelligence and national security access

- National Intelligence Law Art. 7: all organisations and citizens "shall support, assist, and cooperate with national intelligence efforts" and protect intelligence work secrets. Art. 14: intelligence institutions may request that support. Art. 15: technical investigation measures on "strict approval formalities". Art. 16: staff may, with approval, enter premises and "read or collect relevant files, materials or items". Art. 28: obstruction is punished by up to 15 days of detention.
- Counter-Espionage Law Art. 41: telecommunications operators and internet service providers shall provide necessary technical support and assistance to state security organs.
- No external oversight body is named in the texts read; approval is internal.

## Secrecy, notice and transparency

- CPL Art. 152 para. 4: when technical investigative measures are used, "relevant workplaces and individuals shall cooperate and maintain the confidentiality of the relevant circumstances".
- National Intelligence Law Art. 7 and Counter-Espionage Law Art. 8 impose secrecy on anyone who learns of intelligence or counter-espionage work.
- No provision requiring notice to the person concerned was found. Whether a provider may publish transparency counts was not established.

## Compelled decryption and assistance

- Providers: Counter-Terrorism Law Art. 18 (decryption and technical interfaces) and Cybersecurity Law Art. 30.
- Individuals: CPL Art. 52 says no person may be compelled to prove his own guilt. The 2026 draft MPS electronic data rules (draft Art. 8) would have police first ask the data holder for account passwords and, on refusal, obtain them by other means on approval by the head of a county-level public security organ. Draft only.
- Cryptography Law 2019: commercial cryptography protects non-state-secret information (Art. 8); certain products need testing and certification (Art. 26); import licensing and export control apply to listed items (Art. 28). No general key-escrow duty appears in the text read.

## Cross-border requests

- China is not a party to the Budapest Convention and has no CLOUD Act agreement (the Council of Europe treaty table could not be opened today; see open points).
- Blocking rule: Data Security Law Art. 36 and PIPL Art. 41 forbid organisations in China from providing data stored in China to foreign judicial or law enforcement bodies without approval of the competent Chinese authority (primary).

## What MineDefender must build

- A deployment decision first: the six-month log duty (Cybersecurity Law Art. 23(3)) and the assistance duties (Art. 30; Counter-Terrorism Law Art. 18) conflict with "we keep nothing unless you ask" and with any promise to resist requests. This is a strong reason not to deploy a hosted instance in mainland China.
- If deployed, intake must check that a police request is a written evidence collection notice bearing the approval required by MPS Provisions Art. 62, and that a state security inspection carries the approval in Counter-Espionage Law Art. 25.
- A per-request audit record that can be kept confidential (CPL Art. 152; National Intelligence Law Art. 7).
- No promise of customer notification; a held-notice queue with no automatic release, since no law was found that permits disclosure.
- Real-identity verification if the service counts as network access or information publication (Cybersecurity Law Art. 26).
- A hard rule never to answer a foreign authority from data stored in China without Chinese approval (Data Security Law Art. 36; PIPL Art. 41).
- Minimisation helps only in part: what is not held cannot be handed over, but the log duty sets a floor.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in China.** If your records are stored on our servers in mainland China, the police, the procuratorate and the state security and intelligence services can require us to hand them over. They do not need a judge's order; an approval inside their own organisation is enough. The law requires us to cooperate and to give technical help, it requires network operators to keep network logs for at least six months, and it can require us to keep a request secret, so we may be unable to tell you.

**Your data in your home in China.** The constitution says your home is inviolable and that unlawful searches are prohibited. In practice the police may search a home with a warrant approved by a senior police officer, not a judge, and without a warrant in an emergency during an arrest. State security officers may inspect electronic devices with the approval of their own superiors. Keeping your data at home means we hold nothing to hand over, but it does not put the data beyond these powers.

## Open points and uncertainty

- Unverified: whether a hosted service needs a local entity, ICP filing or a value-added telecom licence. Not researched today.
- Unverified: the MPS electronic data evidence rules in force (2018) were not read; only the 2026 draft was.
- Unverified: Budapest Convention and CLOUD Act status rests on the absence of any contrary source; coe.int returned 403.
- The CPL amendment under deliberation since 2 November 2026 may change article numbers and search rules; recheck after adoption.
- CPL and security statutes were read in unofficial English translations (China Law Translate); the MPS Provisions, Cybersecurity Law, Data Security Law and PIPL in official Chinese.
- Supervision Law powers of the supervisory commissions (corruption cases) were not researched.
- Freedom House pages yielded scores only; the narrative text was not read.
