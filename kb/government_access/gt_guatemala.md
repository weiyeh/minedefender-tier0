---
type: GovernmentAccessLaw
title: "Guatemala: government access to data"
description: "Constitution arts. 23 and 24 require a competent judge's written order to enter a home or to inspect correspondence and documents; interception is allowed only by judicial authorisation for organised-crime offences, and no data retention law was found."
jurisdiction: "Guatemala"
code: gt
region: Americas
constitutional_home_protection: "yes (Constitution art. 23)"
constitutional_communications_secrecy: "yes (Constitution art. 24)"
home_search_authority: "judge: Código Procesal Penal (Decreto 51-92) arts. 187, 190"
home_search_warrantless_exceptions: "fire, flood, earthquake or similar threat to life; reported intruders with signs they will commit a crime; pursuit of a person suspected of a serious act (CPP art. 190); consent (Constitution art. 23)"
provider_content_authority: "judge: Constitution art. 24; CPP arts. 200, 203 (prosecutor may seize if delay is dangerous, then must seek judicial authorisation at once)"
provider_metadata_authority: "unknown: no provision specific to traffic data was found; documents generally follow CPP arts. 198, 200 (judge)"
provider_subscriber_data_authority: "unknown: not established from the texts read"
hosted_service_in_scope: "likely: CPP art. 198 binds whoever holds documents relevant to the investigation; the interception assistance duty covers 'all companies providing telephone, computer or other electronic communication services' (Decreto 21-2006 art. 56)"
interception_authority: "judge: Ley contra la Delincuencia Organizada (Decreto 21-2006) arts. 48-49, 52 (first-instance criminal judge, only on a prosecutor's request)"
interception_capability_duty: "yes: communication service companies must collaborate with the Ministerio Público 'with the necessary equipment' (Decreto 21-2006 art. 56)"
data_retention_mandate: "unknown (no retention statute was found or read)"
intelligence_access_without_court: "unknown: intelligence legislation was not read"
gag_order: "unknown: copies of interception requests and decisions go only to the prosecutor in charge (Decreto 21-2006 art. 64)"
notice_to_person: "unknown"
compelled_decryption: "unknown (none found in the texts read)"
budapest_convention: invited
cloud_act_agreement: no
practice_gap: "none-reported"
confidence: medium
read_depth: primary
sources: ["https://www.constituteproject.org/constitution/Guatemala_1993?lang=en", "https://portal.pnc.edu.gt/wp-content/uploads/2024/02/CODIGO-PROCESAL-PENAL.pdf", "https://www.idpp.gob.gt/images/Biblioteca-virtual/Leyes_y_Reglamentos/LEY_CONTRA_DELINCUENCIA_ORGANIZADA.pdf", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: [docs/government_access/gt/gt_ley-contra-delincuencia-organizada_es.pdf]
tags: [government-access, gt, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Guatemala: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/gt_guatemala.md).

## Plain summary

In Guatemala the Constitution requires the written order of a competent judge to enter a home and to inspect or seize correspondence, documents and books, and it guarantees the secrecy of communications made with "modern technology". The criminal procedure code follows this: a judge orders searches and seizures, although a prosecutor may seize first when delay is dangerous and must then go to the judge at once. Interception of communications is allowed only with a judge's authorisation and only for organised-crime offences. We found no law obliging providers to keep traffic data. The biggest caveat is that we found no rule dealing specifically with connection metadata held by a provider, and we did not review how the rules work in practice.

## Constitutional protection of the home and of communications

Art. 23: "The home is inviolable. No one may penetrate the dwelling of someone else without the permission of the resident who inhabits it, except by the written order of a competent judge in which the reason for the diligence is specified and never before six or after eighteen hours", in the presence of the interested party or a representative. Art. 24: correspondence, documents and books "may only be inspected or seized, by virtue of a firm resolution dictated by a competent judge"; "the secrecy of correspondence and telephone, radio, and cablegram communications and of other products of the modern technology is guaranteed" (English text on Constitute, read today). Guatemala has no general data protection statute (see the privacy law note).

## Search and seizure in the home

Código Procesal Penal, Decreto 51-92 (compilation published by the judiciary's documentation centre, copy on the national police academy site, read today): inspection and search of places take place "with judicial authorisation" (art. 187). A search of the closed parts of a dwelling, business premises or inhabited enclosure requires "the written order of the judge" (art. 190). Exceptions (art. 190): fire, flood, earthquake or similar danger to the life or physical integrity of the inhabitants; a report that strangers were seen entering with manifest signs that they will commit a crime; pursuit of a person for arrest for a serious act. No provision specific to computers or stored data was found.

## Access to data held by a service provider

Whoever holds things or documents related to the offence "shall be obliged to present and deliver them to the requesting authority"; if they are not delivered voluntarily, seizure is ordered (art. 198). The seizure order is issued by the judge; "in case of danger from delay" the Ministerio Público may order it "but must request judicial authorisation immediately" (art. 200). Correspondence is intercepted and seized by a reasoned order of the judge (art. 203). CPP art. 205, which extended those rules to telephone communications, was declared unconstitutional by the Constitutional Court on 26 January 1995 (case 296-94), as noted in the compiled text. We found no statute on production or preservation orders for traffic or subscriber data.

## Interception and real-time collection

Ley contra la Delincuencia Organizada, Decreto 21-2006 (public defender institute copy, read today): to prevent, interrupt or investigate the organised-crime offences listed in arts. 2 to 11, oral, written, telephone, radio, "computer and similar" communications may be intercepted, recorded and reproduced "with judicial authorisation" (art. 48). Only prosecutors may apply (art. 49); first-instance criminal judges are competent (art. 52) and must verify the execution (art. 57). Specialised National Civil Police staff carry it out (art. 55). All companies providing telephone, computer or other electronic communication services "must collaborate with the Public Ministry with the necessary equipment" (art. 56).

## Data retention duties

None found. This is unverified, not a finding that none exists.

## Intelligence and national security access

Not established; the intelligence framework legislation was not read.

## Secrecy, notice and transparency

Only the prosecutor in charge receives copies of the interception request and decision (Decreto 21-2006 art. 64). No provider gag rule, notice duty or transparency rule was found.

## Compelled decryption and assistance

None found beyond the art. 56 equipment and collaboration duty.

## Cross-border requests

Guatemala is listed by the Council of Europe as invited to accede to the Budapest Convention, not as a Party (archived list of 14 August 2026). No CLOUD Act agreement was found.

## What MineDefender must build

- Intake check that a demand for hosted records is a judge's seizure order, or a prosecutor's urgent order accompanied or promptly followed by judicial authorisation (CPP art. 200); log whether the authorisation arrived.
- A route for judge-authorised interception requests presented by prosecutors (Decreto 21-2006 arts. 48-49, 56); we hold no communications content, which limits what can be reached.
- Per-request audit record, transparency counters, and customer notification unless an order forbids it.
- No retention duty was identified, so "we keep nothing unless you ask" is not known to conflict; confirm with local counsel.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Guatemala.** If you use our hosted service in Guatemala, the authorities generally need a judge's order to seize documents and records that we hold. In urgent cases a prosecutor may order a seizure first and must then ask a judge to authorise it at once. We will check every demand and tell you about it unless we are forbidden to.

**Your data in your home in Guatemala.** Your home is inviolable under the Constitution. The authorities generally need the written order of a judge to enter it, and may not do so at night. The law allows entry without an order in emergencies, such as a fire or flood that endangers life, intruders who appear about to commit a crime, or the pursuit of a suspect.

## Open points and uncertainty

- The procedure code and Decreto 21-2006 were read in compiled copies whose consolidation date is not stated; amendments to 2026 are unverified.
- Unverified: any rule on traffic or subscriber data and on data retention; intelligence service powers; whether a cybercrime law has been enacted; practice (no secondary source was opened, so "none-reported" means none was looked up, not that none exists).
