---
type: GovernmentAccessLaw
title: "Senegal: government access to data"
description: "The Constitution makes the home and communications secrecy inviolable; the Code of Criminal Procedure lets police search in flagrante delicto and otherwise needs written consent or a judge, and the 2008 cybercrime law lets the investigating judge, or police for an enquiry, order preservation, computer search and interception in secret."
jurisdiction: "Senegal"
code: sn
region: Africa
constitutional_home_protection: "yes (Constitution, Art. 16)"
constitutional_communications_secrecy: "yes (Constitution, Art. 13)"
home_search_authority: "mixed: judicial police officer in flagrante delicto (Code de procédure pénale, Art. 48); investigating judge in an investigation; written consent in a preliminary enquiry (Art. 68)"
home_search_warrantless_exceptions: "flagrant crime or délit (Arts. 45, 48); handwritten consent (Art. 68); request from inside the house for the time limits (Art. 51)"
provider_content_authority: "mixed: investigating judge, and a judicial police officer for the needs of an enquiry or under delegation (Code de procédure pénale, Arts. 677-36, 677-38, 677-39, inserted by Law 2008-11)"
provider_metadata_authority: "mixed: same (Arts. 677-35 to 677-39); a dedicated traffic-data order was not found in the 2008 text"
provider_subscriber_data_authority: "unknown: no dedicated provision in the 2008 text; provider requisition reportedly added by Law 2016-30 (not read)"
hosted_service_in_scope: "likely: preservation orders bind 'toute personne' holding data (Art. 677-35) and searches reach any computer system on Senegalese territory (Art. 677-36); interception assistance binds a 'fournisseur de services', not defined in the articles read"
interception_authority: "mixed: investigating judge; judicial police officer for an enquiry or under delegation (Arts. 677-38, 677-39)"
interception_capability_duty: "no: assistance only 'dans le cadre de ses capacités techniques' with existing technical means (Art. 677-38); telecom code not read"
data_retention_mandate: "unknown (no general retention duty in Law 2008-11; preservation up to 2 years on a judge's order, Art. 677-35; telecom code not read)"
intelligence_access_without_court: "unknown: the 2016 intelligence services law was not read"
gag_order: "yes: the keeper of preserved data and the provider assisting interception must keep it secret (Arts. 677-35, 677-38)"
notice_to_person: "required-after (Art. 677-37: the judge informs the person responsible for the system of the search and gives a copy of data copied or removed; no notice to the data subject found)"
compelled_decryption: "unknown (not in the 2008 text; 2016 amendments not read)"
budapest_convention: party
cloud_act_agreement: no
practice_gap: "reported: several media and NGO reports that the government failed to respect the prohibition on interference with privacy, home and correspondence (US State Department 2023)"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Senegal_2016?lang=en", "https://www.vie-publique.sn/documents/7945/code-de-procedure-penale-senegal-7945", "https://www.vie-publique.sn/documents/8826/loi-2008-11-cybercriminalite-senegal-2008", "http://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers", "https://www.state.gov/reports/2023-country-reports-on-human-rights-practices/senegal/", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: [docs/government_access/sn/sn_loi-2008-11-cybercriminalite_fr.pdf, docs/government_access/sn/sn_code-procedure-penale-jurisconsult_fr.pdf]
tags: [government-access, sn, africa]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Senegal: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/sn_senegal.md).

## Plain summary

Senegal's Constitution says the home is inviolable and that the secrecy of postal, telephone and electronic communications may be restricted only under the law. The police may search a home on their own authority when a crime has just been committed; otherwise they need the occupant's handwritten consent or act under an investigating judge. For data held by a company, the investigating judge can order it preserved for up to two years, search the system and intercept communications, and the police can do the same for the needs of an enquiry. The company must keep these measures secret. The biggest caveat is that the Code was amended in 2016 with further digital investigation powers that we could not read, so the picture below is the 2008 position.

## Constitutional protection of the home and of communications

- Constitution of 2001 as amended to 2016 (read in English translation), Art. 13: "The secrecy of correspondence [and] of postal, telegraphic, telephonic and electronic communications[,] is inviolable. Restriction of this inviolability, may only be ordered in application of the law."
- Art. 16: "The domicile is inviolable. [A] search may only be ordered by the judge or by the other authorities designated by the law." Measures infringing inviolability may be taken to avert a collective danger or protect persons in peril of death, and, under the law, to protect public order against imminent threats.
- A judge's order is therefore not the only constitutional route: "other authorities designated by the law" may order a search.

## Search and seizure in the home

- Code de procédure pénale (Law 65-61), read in an older consolidated edition published on the government portal vie-publique.sn; it does not include the 2016 amendments.
- Art. 48: in case of flagrant crime, where proof may be obtained by seizing papers or objects, the judicial police officer "se transporte sans désemparer au domicile de ces dernières pour y procéder à une perquisition". No prior judicial authorisation is required by the article.
- Art. 51: searches may not begin before 5 a.m. or after 9 p.m., "sauf réclamation faite de l'intérieur de la maison ou exceptions prévues par la loi"; the formalities are prescribed on pain of nullity.
- Art. 68 (preliminary enquiry): searches, house visits and seizures "ne peuvent être effectuées sans l'assentiment exprès de la personne chez qui l'opération a lieu", given in a handwritten declaration.
- Computers: Art. 677-36 (inserted by Law No. 2008-11 of 25 January 2008 on cybercrime, read in French): the investigating judge may search or access a computer system on Senegalese territory, and another system reachable from it. Art. 677-37: data may be copied instead of seizing the medium; the judge "informe le responsable du système informatique de la recherche effectuée" and gives a copy of what was copied, blocked or removed. Art. 677-39: a judicial police officer may carry out these operations for the needs of the enquiry or under a judicial delegation.

## Access to data held by a service provider

- Art. 677-35: where data stored in a computer system is at risk of loss or alteration, the investigating judge may order "toute personne" to preserve and protect the integrity of data in its possession or control for up to two years. The keeper must keep this secret, under the penalties for breach of professional secrecy.
- Stored content and other records held by a hosting service are reached through the computer search power (Arts. 677-36, 677-37), which is not limited to telecom operators.
- No article in the 2008 text creates a distinct production order for traffic or subscriber data. A commentary surfaced by web search (Seneweb, not opened) says Law No. 2016-30 of 8 November 2016 added Arts. 90-10 to 90-12 on remote investigation software, real-time capture and requisition of service providers. Unverified.

## Interception and real-time collection

- Art. 677-38: if the investigation requires, the investigating judge may collect or record in real time the content of specific communications transmitted by a computer system, or "obliger un fournisseur de services, dans le cadre de ses capacités techniques", to collect or record them with existing technical means, or to assist the authorities. "Le fournisseur d'accès est tenu de garder le secret."
- Art. 677-39 extends the same operations to a judicial police officer for the needs of an enquiry or under delegation.
- No list of offences and no maximum duration appear in these articles.

## Data retention duties

- Law 2008-11 imposes no general retention duty; it provides targeted preservation on a judge's order (Art. 677-35).
- The electronic communications code and the 2008 electronic transactions law were not read for operator or host retention duties. Field value: unknown.

## Intelligence and national security access

- A law on intelligence services was reportedly adopted in 2016; it was not found or read today. Field value: unknown.

## Secrecy, notice and transparency

- Secrecy duties bind the keeper of preserved data (Art. 677-35) and the provider assisting interception (Art. 677-38).
- The person responsible for a searched system is informed by the judge (Art. 677-37). When that person is the hosting company, nothing found requires that the customer be told.
- Nothing on transparency reports was found.

## Compelled decryption and assistance

- The 2008 text allows the judge to designate "toute personne qualifiée" to use technical means to block access to data (Art. 677-37). No key-disclosure duty was found in it. The 2016 amendments were not read.

## Cross-border requests

- Senegal is listed as a Party to the Budapest Convention on the Council of Europe list (archived snapshot of 14 August 2026). Second Additional Protocol status not confirmed.
- Art. 677-36: data stored outside the national territory is collected by the investigating judge "sous réserve des conditions d'accès prévues par les engagements internationaux en vigueur".
- No CLOUD Act executive agreement with the United States: none is listed for this country on the US Department of Justice CLOUD Act resources page (opened 2026-11-19).

## What MineDefender must build

- Legal-process intake that records whether the measure comes from an investigating judge, from a judicial police officer acting for an enquiry or under a judicial delegation (ask for the delegation), and under which article (Arts. 677-35 to 677-39).
- A preservation-order workflow: freeze the named data for the ordered period, up to two years (Art. 677-35). Preservation is compatible with the owner rule because we do not delete on our own initiative; a customer deletion request for preserved data must be held and referred to counsel.
- A sealed audit record per request, and a delayed-notice queue because preservation and interception assistance are secret (Arts. 677-35, 677-38).
- A written record that the service has no interception capability beyond its existing technical means, since assistance is owed only within those means (Art. 677-38).
- Internal transparency counters; publication subject to counsel's view of the secrecy duties.
- Before deployment, counsel must check the 2016 amendments (reported Arts. 90-10 to 90-12), the electronic communications code for any retention or registration duty, and the intelligence law.
- Holding metadata only and no customer keys limits what a search of the hosted copy can yield.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Senegal.** Under Senegalese law an investigating judge, or a police officer acting for an investigation, can search our systems, order us to preserve your records for up to two years, and require our help to collect communications data within our existing technical means. We are generally required to keep such measures secret, so we may not be able to tell you. The law was extended in 2016 and may give authorities further powers that we have not yet confirmed.

**Your data in your home in Senegal.** Your home is protected by the Constitution. The police generally need your handwritten consent or must act under a judge to search it, but they may search without either when a crime has just been committed. Searches generally may not begin before 5 a.m. or after 9 p.m. A judge, or police acting for an enquiry, may also search computers found there.

## Open points and uncertainty

- Unverified: Law 2016-30 (the gazette copy obtained was a scanned image with no text layer and could not be read) and the reported Arts. 90-10 to 90-12; later amendments to the Code.
- Unverified: the intelligence services law, the electronic communications code (retention, interception capability, registration), and any cryptology rules.
- The consolidated Code read is an unofficial older edition (Jurisconsult) hosted on a government portal; article wording may have changed.
- This note is research, not legal advice.
