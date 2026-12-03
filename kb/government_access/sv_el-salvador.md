---
type: GovernmentAccessLaw
title: "El Salvador: government access to data"
description: "Constitution arts. 20 and 24 protect the home and telecommunications and require a judge's authorisation to intercept, but a state of exception in force since 2022 is reported to suspend the telecommunications guarantee."
jurisdiction: "El Salvador"
code: sv
region: Americas
constitutional_home_protection: "yes (Constitution art. 20)"
constitutional_communications_secrecy: "limited (Constitution art. 24; suspendable under art. 29 and reported suspended under the state of exception)"
home_search_authority: "unknown: Constitution art. 20 requires consent, a court order, flagrante delicto or imminent danger; the Código Procesal Penal was not read"
home_search_warrantless_exceptions: "consent; a crime detected in the act or imminent danger of its perpetration; grave risk to persons (Constitution art. 20)"
provider_content_authority: "judge: Constitution art. 24; Ley Especial para la Intervención de las Telecomunicaciones (Decreto 285 of 2010) arts. 1, 8, 10"
provider_metadata_authority: "unknown: no provision on stored traffic data was read"
provider_subscriber_data_authority: "unknown: not established from the texts read"
hosted_service_in_scope: "unclear: the interception law imposes duties on 'operadores' (telecommunications operators, art. 32); no definition covering hosting was read"
interception_authority: "judge: Decreto 285 arts. 7-8, 10 (investigating judge in San Salvador, on request of the Fiscal General; reported suspended in practice under the state of exception)"
interception_capability_duty: "yes: operators must comply with the technical orders of the director of the interception centre (Decreto 285 art. 32)"
data_retention_mandate: "unknown (no retention statute was read)"
intelligence_access_without_court: "unknown: intelligence powers were not read; under the state of exception the telecommunications guarantee is reported suspended"
gag_order: "unknown"
notice_to_person: "unknown"
compelled_decryption: "unknown (art. 21 of Decreto 285 only provides that encrypted material is kept until it can be read)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: 'the right to non-intervention of telephone communications is suspended' under the state of exception (El Diario de Hoy, 22 October 2022); monthly extensions reported through November 2026"
confidence: low
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/El_Salvador_2014?lang=en", "https://el-salvador.justia.com/nacionales/leyes/ley-especial-para-la-intervencion-de-las-telecomunicaciones/gdoc", "https://www.elsalvador.com/noticias/nacional/escuchas-telefonicas-fiscalia-general-regimen-de-excepcion-vamos-nuestro-tiempo-/1009576/2022/", "https://web.archive.org/web/20260814055532/https://www.coe.int/en/web/cybercrime/parties-observers"]
saved_text: []
tags: [government-access, sv, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# El Salvador: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/sv_el-salvador.md).

## Plain summary

On paper, El Salvador's Constitution protects the home and forbids interference with telecommunications except where a judge authorises it in writing. A special law of 2010 lets only the Attorney General ask an investigating judge for an interception, for a list of serious crimes. In practice the position is different: a state of exception first declared in March 2022 has been extended month after month, and it is reported to suspend the constitutional guarantee for telecommunications. We could not read the current text of the laws or of the latest extension. A customer should assume that the written protections for data held on a server in El Salvador may not apply while the state of exception lasts.

## Constitutional protection of the home and of communications

Art. 20: "The home is inviolable and can only be entered by consent of the person who inhabits it, a court order, a crime detected in the act or imminent danger of its perpetration, or grave risk of persons." Art. 24: correspondence is inviolable; "Interference of telecommunications is prohibited. Exceptionally, the temporary intervention of any kind of telecommunications may be judicially authorized, in a written and reasoned form"; information from an illegal intervention has no value. Art. 29 allows the guarantees of art. 24 (among others) to be suspended in cases including "serious disturbances of the public order", by decree of the legislature (English text on Constitute, version to 2014, read today; later constitutional amendments were not checked).

## Search and seizure in the home

Not established beyond art. 20. The Código Procesal Penal could not be read today, so the authorising judge, the standard and any rule for computers and stored data are unverified.

## Access to data held by a service provider

Not established. The interception law deals with interception; no provision on production of stored content, traffic data or subscriber data by a hosting or online service was read. Reported 2022 amendments to the telecommunications law require operators to store facial images from users' identity documents and send them to the regulator (El Diario de Hoy, 22 October 2022, secondary).

## Interception and real-time collection

Ley Especial para la Intervención de las Telecomunicaciones, Decreto 285 of 2010 (original text on Justia, read today): interception may be "judicially authorised, in written and reasoned form" (art. 1), only for the listed crimes (art. 5), where an investigation exists and there are rational indications (art. 6). "The Attorney General of the Republic shall be the only authority empowered to request" it (art. 7); any investigating judge resident in San Salvador authorises it (art. 8), deciding within 24 hours (art. 10), for up to three months, renewable three times (art. 12). A Centro de Intervención attached to the Attorney General's office executes interceptions (art. 29); operators must comply with the technical orders of its director (art. 32); the human rights ombudsman audits the centre annually (art. 33). Amendments reported in 2022 let the director of the centre also apply to the judge and are reported to have shortened the judge's deadline (secondary; not read).

## Data retention duties

Not established.

## Intelligence and national security access

Not established. See the state of exception below.

## Secrecy, notice and transparency

Not established.

## Compelled decryption and assistance

No key-disclosure duty was found. Art. 21 of Decreto 285 provides only that material that cannot be read "because of encryption, password protection or a similar reason" is kept by the centre until it can be.

## Cross-border requests

El Salvador does not appear on the Council of Europe list of Parties, signatories or invited states to the Budapest Convention (archived list of 14 August 2026). No CLOUD Act agreement was found.

## What MineDefender must build

- Before any deployment: obtain from local counsel the current decree extending the state of exception and the list of suspended guarantees, because the ordinary requirement of a judge's written authorisation (Constitution art. 24; Decreto 285 arts. 1, 8) may not be in effect.
- Intake check that in ordinary times looks for a written, reasoned authorisation of an investigating judge requested by the Attorney General (Decreto 285 arts. 7-10), and records what was presented when that is absent.
- Per-request audit record and transparency counters; customer notification unless forbidden.
- Keep the hosted copy to the minimum: with the legal position uncertain, holding less is the only reliable protection.
- Treat a deployment in El Salvador as not recommended until the points above are settled.

## Draft privacy-terms wording (not reviewed by counsel)

No draft: the law could not be established well enough. Missing: the criminal procedure code rules on searches and on demands for stored data; the current text of the interception law after the 2022 amendments; the text of the decree extending the state of exception and which guarantees it suspends; any data retention or cybersecurity rules that bind providers.

## Open points and uncertainty

- The interception law was read in its 2010 original; the 2022 amendments are known only from a newspaper report.
- State of exception: a search-result snippet (Diario El Mundo, not opened; the site did not resolve) reports a 56th extension in force from 28 October to 27 November 2026 that suspends rights relating to the privacy of telecommunications. The decree itself was not read.
- Unverified: Código Procesal Penal; cybercrime law; telecommunications law duties; intelligence service powers; constitutional amendments after 2014; judicial independence (no secondary report was opened).
