---
type: GovernmentAccessLaw
title: "Guyana: government access to data"
description: "The Constitution bars search and entry without consent except under a law reasonably required for listed public interests; a judge issues interception warrants, but the Minister or a person the Minister authorises may order a telecommunications service provider to disclose communications data by written notice, in secret."
jurisdiction: "Guyana"
code: gy
region: Americas
constitutional_home_protection: "limited (Constitution art. 143: protection subject to laws reasonably required for defence, public safety, public order and other listed purposes)"
constitutional_communications_secrecy: "limited (Constitution art. 146: freedom from interference with correspondence, subject to similar exceptions)"
home_search_authority: "unknown: the search warrant provisions of the criminal procedure and police legislation were not read"
home_search_warrantless_exceptions: "unknown"
provider_content_authority: "judge: Interception of Communications Act, Cap. 47:03, ss. 4 and 6 (stored communications awaiting collection count as in transmission, s. 3(4))"
provider_metadata_authority: "executive: Interception of Communications Act s. 16(2), notice by the 'designated person' (the Minister or a person authorised by the Minister)"
provider_subscriber_data_authority: "executive: Interception of Communications Act s. 16 (communications data includes information about use of a telecommunications service)"
hosted_service_in_scope: "unclear: s. 16 binds 'a person providing a telecommunications service', defined as a service for the transmission of intelligence from, to or within Guyana; a storage service is not obviously one"
interception_authority: "mixed: judge (ss. 4, 6, 7); without a warrant on the authority of a designated officer in a national emergency or where a warrant is impracticable for urgency (s. 3(2)(b))"
interception_capability_duty: "yes: every person providing a telecommunications service by a public or private system (s. 10(1))"
data_retention_mandate: "unknown (none in Cap. 47:03; a s. 16 notice can require a provider to obtain data it does not yet hold)"
intelligence_access_without_court: "yes: s. 16 notices may be issued 'in the interests of national security' without a judge; s. 3(2)(b) emergency interception"
gag_order: "yes: a provider must not disclose the existence or operation of a s. 16 notice (s. 16(7)); a key disclosure order may require secrecy (s. 12)"
notice_to_person: "not-required (no notification provision in Cap. 47:03)"
compelled_decryption: "both (Interception of Communications Act ss. 12-13: judge's disclosure order against any person believed to hold a key)"
budapest_convention: no
cloud_act_agreement: no
practice_gap: "reported: a 2012 Kaieteur News headline found by search reads 'Govt admits agencies wiretapped phone calls'; article not read"
confidence: medium
read_depth: mixed
sources: ["https://www.constituteproject.org/constitution/Guyana_2016?lang=en", "https://mola.gov.gy/public/laws/Volume%2010%20Cap.%2047.01%20-%2049.071696827683.pdf", "https://en.wikipedia.org/wiki/Budapest_Convention_on_Cybercrime", "https://www.justice.gov/criminal/cloud-act-resources"]
saved_text: []
tags: [government-access, gy, americas]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Guyana: government access to data

Back to the [government access index](README.md). Data protection law for this
jurisdiction: [privacy law note](../privacy_law/gy_guyana.md).

This note is an engineering summary, not legal advice. The Constitution was read on
Constitute and the Interception of Communications Act in the revised Laws of Guyana
(pages authorised 2012) on the Ministry of Legal Affairs site. Later amendments, the
Cybercrime Act 2018 and the search warrant legislation were not read.

## Plain summary

Guyana is a common law country and its constitutional protections are qualified: search,
entry and interference with correspondence are forbidden without consent unless a law
"reasonably required" for public safety, public order and similar aims allows it. To
intercept the content of communications the police, revenue or defence chief must get a
warrant from a judge. Communications data is different: the Minister, or someone the
Minister authorises, can order a telecommunications service provider by written notice
to hand it over, with no judge, and the provider must keep the notice secret. A judge
can also order anyone holding a decryption key to disclose it. The rules for searching a
home were not checked today.

## Constitutional protection of the home and of communications

Primary text. Art. 143(1): "Except with his or her own consent, no person shall be
subjected to the search of his or her person or his or her property or the entry by
others on his or her premises." Art. 143(2) saves any law that is "reasonably required
in the interests of defence, public safety, public order, public morality, public
health", for protecting the rights of others, for tax and public works inspections, or
for enforcing a court order. Art. 146 protects "freedom from interference with his or
her correspondence", with similar savings. The Constitution does not itself require a
judge's warrant.

## Search and seizure in the home

Not established today. Search warrants are understood to be issued by a magistrate or
justice of the peace under the criminal procedure and police legislation, and the
Cybercrime Act 2018 is understood to contain search, seizure, production and
preservation powers for computer data. Neither was read; a Council of Europe country
profile exists but could not be fetched.

## Access to data held by a service provider

Primary text, Interception of Communications Act, Cap. 47:03 (Act 21 of 2008).

- Content. S. 3(1) makes interception an offence; s. 3(4) treats a communication as
  still in transmission while the system stores it for the recipient to collect. S. 4:
  an authorised officer (Commissioner of Police, Commissioner-General of the Revenue
  Authority, or Chief of Staff of the Defence Force) applies ex parte to a Judge in
  Chambers, in writing with an affidavit. S. 6: warrant for up to ninety days,
  renewable.
- Communications data. S. 16(2): where it appears to the "designated person" that a
  person providing a telecommunications service holds or can obtain communications data,
  the designated person "may, by notice in writing, require the provider" to disclose it
  to an authorised officer, or to obtain it and then disclose it. "Designated person"
  means "the Minister or any person duly authorised ... by the Minister". S. 16(3): only
  if necessary in the interests of national security, or to prevent or detect a
  scheduled offence where the person is under investigation.
- Communications data is traffic data and information about the use made of a
  telecommunications system or service, excluding content.
- Scope. "Telecommunications service" is a service "for the transmission of
  intelligence from, to or within Guyana". Tier 0 stores a customer's own records rather
  than transmitting communications, so it is not clearly a provider, but the point is
  untested.

## Interception and real-time collection

Judge's warrant under ss. 4 to 6; in urgent circumstances the judge may hear an oral
application, with the written one to follow within seventy-two hours (s. 7). S. 3(2)(b)
also exempts interception "on the authority of a designated officer in the case of a
national emergency or in responding to a case where approval for a warrant is
impracticable having regard to the urgency of the case". S. 10(1): every person
providing a telecommunications service by a public or private system "shall take such
steps as are necessary for securing that it is and remains practicable" to assist with
interception warrants, and must comply promptly with directions.

## Data retention duties

None in Cap. 47:03. A s. 16 notice can require a provider that does not hold the data
"to obtain the data and so disclose it", which is a targeted collection duty rather than
general retention. Telecommunications Act 2016 licence conditions were not read.

## Intelligence and national security access

S. 16 notices may rest on national security alone and involve no court. S. 3(2)(b)
allows warrantless interception in a national emergency. No separate intelligence
service statute or oversight body was identified.

## Secrecy, notice and transparency

S. 16(7): a provider served with a notice "shall not disclose to any person the
existence or operation of the notice", except to staff to comply and to an
attorney-at-law for advice; breach is an offence (fine up to five million dollars and up
to three years). S. 14 keeps interception methods out of evidence. There is no provision
for notifying the person. Aggregate transparency reporting is not addressed; the wording
of s. 16(7) makes even counts risky without advice.

## Compelled decryption and assistance

Ss. 12-13: where a protected communication has been or is likely to be obtained under a
warrant and an authorised officer reasonably believes a person holds a key, a Judge in
Chambers may make a disclosure order. The person must disclose the communication in
intelligible form or hand over the key; the order may require secrecy. "Key" includes
any "code, password, algorithm or other data".

## Cross-border requests

Guyana does not appear among states that have ratified the Budapest Convention
(secondary: Wikipedia list as of May 2026). No CLOUD Act agreement (US Department of
Justice page). S. 16(9)(c) lets the national security Minister direct disclosure of
communications data to a foreign government under an exchange agreement.

## What MineDefender must build

- Intake with three lanes: a judge's interception warrant (ss. 4-6), a judge's key
  disclosure order (s. 12), and a written ministerial notice for communications data
  (s. 16), each checked for the signatory and for the matters the Act says it must state.
- A legal position, confirmed by local counsel before deployment, on whether a hosted
  instance provides a "telecommunications service". If it does, the ministerial notice
  route and the capability duty of s. 10(1) apply.
- A strict secrecy workflow: s. 16 notices may be shown only to staff who must act and
  to an attorney; no customer notification, and a delayed-notice queue that releases
  only if the law later permits.
- Per-request audit record with restricted access; transparency counters withheld
  unless counsel confirms they do not breach s. 16(7).
- Key handling: keep customer keys out of our possession where the design allows, since
  a disclosure order reaches whoever holds the key (ss. 12-13).
- No general retention duty was found, so "we keep nothing unless you ask" and deletion
  only on the customer's request stand on the text read.

## Draft privacy-terms wording (not reviewed by counsel)

**Your data on our servers in Guyana.** The content of communications can generally be
obtained only with a judge's warrant. Data about communications can be demanded from a
telecommunications provider by written notice from the Minister or someone the Minister
authorises, without a judge, and the law forbids the provider to reveal the notice. If
that law applies to us, we would not be allowed to tell you. A judge can also order
whoever holds a decryption key to disclose it.

**Your data in your home in Guyana.** The Constitution protects you from search and
entry without your consent, except where a law reasonably required for public safety,
public order or similar purposes allows it. We could not confirm today exactly who must
approve a search of a home. We hold no copy of data kept only on your own box, and a
judge may order a person who holds a password or key to disclose it.

## Open points and uncertainty

- Unverified: who issues search warrants for premises and on what standard; warrantless
  entry powers of the police.
- Unverified: the Cybercrime Act 2018 (production, preservation, search and seizure of
  computer data) and the Telecommunications Act 2016.
- Unverified: amendments to Cap. 47:03 after the 2012 revised edition; press found by
  search mentions an amendment about call-centre recording.
- Unverified: the reported 2012 government admission of wiretapping (headline only).
- Budapest status rests on absence from a secondary list.
