---
type: GovernmentAccessLaw
title: "Libya: government access to data"
description: "The 2011 Constitutional Declaration requires a judicial warrant to examine communications and protects homes subject to the law; the 2022 cybercrime law lets a state security authority monitor online content and licenses encryption, and practice across a divided country departs widely from the texts."
jurisdiction: "Libya"
code: ly
region: MENA
constitutional_home_protection: "limited (Constitutional Declaration 2011, Art. 11: entry and search only in cases prescribed by law)"
constitutional_communications_secrecy: "yes (Constitutional Declaration 2011, Art. 13: judicial warrant for a determined period)"
home_search_authority: "unknown: Code of Criminal Procedure not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "judge: monitoring of electronic messages or conversations only by order of the competent district judge (Law 5 of 2022, Art. 7); Constitutional Declaration Art. 13"
provider_metadata_authority: "unknown"
provider_subscriber_data_authority: "unknown"
hosted_service_in_scope: "unclear: Law 5 of 2022 contains no provider definition or production-order provision in the articles read"
interception_authority: "judge: competent district judge (Law 5 of 2022, Art. 7); judicial warrant (Constitutional Declaration Art. 13)"
interception_capability_duty: "unknown"
data_retention_mandate: "unknown"
intelligence_access_without_court: "yes: the National Information Security and Safety Authority may monitor and block what is published online without a court order (Law 5 of 2022, Art. 7, first paragraph)"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown (means of encryption require a licence from the Authority: Law 5 of 2022, Art. 9)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: monitoring of communications without judicial authorisation, entry into homes and device searches at checkpoints by government-aligned groups (US State Department 2023)"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Libya_2011?lang=en", "https://lawsociety.ly/en/legislation/law-no-5-of-2022-regarding-combating-cybercrimes/?print=1", "http://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/libya/", "https://freedomhouse.org/country/libya/freedom-net/2024", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: [docs/government_access/ly/ly_law-5-2022-cybercrime_en.html]
tags: [government-access, ly, mena]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Libya: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/ly_libya.md).

## Plain summary

Libya has no permanent constitution; the 2011 Constitutional Declaration says homes may be entered or searched only in the cases set by law, and that communications may be examined only under a judicial warrant for a set period. The 2022 cybercrime law repeats that private messages may be monitored only by order of a district judge, but it also lets a state security authority monitor and block what is published online, and it requires a licence for any means of encryption. We could not read the Code of Criminal Procedure or any rule on handing over data held by a company. The country is divided between rival authorities, and credible reports describe monitoring, home entry and device searches without judicial authorisation. The law here cannot be relied on as a description of what happens.

## Constitutional protection of the home and of communications

- Constitutional Declaration of 3 August 2011 (read in English on Constitute), Art. 11: "Private homes and properties shall be inviolable. They shall not be entered or searched except in cases prescribed by the law and according to the manner indicated therein."
- Art. 12: "Private life for citizens shall be inviolable and shall be protected by statute. The State shall not intrude into it without a judicial warrant in accordance with the statute."
- Art. 13: "Correspondence, telephonic conversations and other forms of communications shall be inviolable and confidential. They shall be guaranteed and shall not be confiscated, examined or censored except by judicial warrant for a determined period and in accordance with the statutory provisions."
- The 2016/2017 constitution drafts were not adopted, as far as could be seen from the Constitute index, which labels them drafts.

## Search and seizure in the home

- The Code of Criminal Procedure was not obtained. Who authorises a home search (public prosecution or judge) and the exceptions are unknown in this note.

## Access to data held by a service provider

- Law No. 5 of 2022 on combating cybercrimes (read in the English translation published by the Law Society of Libya, an unofficial translation) contains offences and a few regulatory powers. No article on production orders, preservation orders or provider duties to hand over data was seen in it.
- Its final provisions give employees designated by the Prime Minister on the Authority's proposal the status of judicial police officers for detecting these offences.
- Art. 3 applies the law to acts committed outside Libya whose effects extend into Libya.

## Interception and real-time collection

- Law 5 of 2022, Art. 7, second sentence: "Monitoring of electronic messages or conversations is permitted only by judicial order issued by the competent district judge."
- Art. 7, first sentence: the National Information Security and Safety Authority (NISSA) "may monitor what is published and displayed on the international information network or any other technical system and block any content that incites discord or ideas that may destabilise society's security and stability or harm its social peace". No judicial order is required for this.

## Data retention duties

- Not established. Freedom House (2024) reports SIM registration with identity documents at the state mobile operators. Field value: unknown.

## Intelligence and national security access

- Art. 7 gives NISSA, an executive body created by Council of Ministers Decision No. 28 of 2013 (Art. 1), a standing monitoring and blocking power over published content.
- No intelligence statute was read.

## Secrecy, notice and transparency

- Nothing found on provider secrecy, notice to the person, or transparency reports.

## Compelled decryption and assistance

- Law 5 of 2022, Art. 9: "No person or entity shall produce, possess, provide, distribute, market, manufacture, import, or export means of encryption without a license or permit from the National Authority for Information Security and Safety."
- Freedom House (2024) reports penalties of up to 10 years of prison where such tools are used against the government, banks, the military or security institutions. No key-disclosure duty was read.

## Cross-border requests

- Libya is not listed as party, signatory or invited state on the Council of Europe Budapest Convention list (archived snapshot of 14 August 2026).
- No CLOUD Act executive agreement with the United States: none is listed for this country on the US Department of Justice CLOUD Act resources page (opened 2026-11-19).

## What MineDefender must build

- A go/no-go decision before anything else: Art. 9 requires a licence from NISSA to possess or provide means of encryption, which a hosted service using TLS and encryption at rest and a home box using encryption would both appear to need. Without legal confirmation, no instance should be deployed in Libya and LocalDefender should not be supplied there.
- If ever deployed: legal-process intake that requires a judicial order from the competent district judge for any access to messages or conversations (Art. 7; Constitutional Declaration Art. 13) and records which of the rival authorities issued it.
- A sealed audit record per request, a delayed-notice queue, and transparency counters, pending legal advice on whether notice is permitted.
- A security plan for extra-legal demands, given reported practice; minimising what the hosted copy holds is the main mitigation.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the Code of Criminal Procedure (who authorises a search of a home or a data centre), any rule on compelled disclosure, retention or secrecy for companies, the licensing regime for encryption in practice, and which authority's law applies in each part of the country. The only supported statements are that the 2011 Constitutional Declaration requires a judicial warrant to examine communications (Art. 13) and that homes may be searched only in cases set by law (Art. 11), and that reports say these rules are widely not respected.

## Open points and uncertainty

- Unverified: Code of Criminal Procedure; telecommunications law; any intelligence or internal security statute; implementing rules for Law 5 of 2022.
- Unverified: whether Law 5 of 2022 has been amended or suspended, and whether both rival administrations apply it.
- The English text of Law 5 of 2022 is an unofficial translation; the Arabic original was not read.
- This note is research, not legal advice.
