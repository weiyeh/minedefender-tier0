---
type: Findings
title: "Government access law: cross-country findings"
description: "What the 201 government-access notes show together: how far the home-versus-hosted contrast holds, where retention law conflicts with the ownership promise, where no judge is involved, and what is unverified."
tags: [government-access, findings, privacy-terms]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# Government access law: cross-country findings

Back to the [government access index](README.md). The full table is the
[comparison matrix](comparison-matrix.md). The principle these notes serve is in
[privacy terms: ownership and the law of the land](../2026-11-19_042221_tier0-privacy-terms-ownership-and-law-of-the-land.md).

This note is a reading of the notes' frontmatter and of the research agents' reports. It
was not checked against the primary texts a second time. It is research, not legal advice.

## Coverage and quality

- 201 notes: 200 jurisdictions plus one note on United States state law.
- Confidence: 13 high, 124 medium, 64 low. Read depth: 57 primary, 141 mixed, 3 secondary only.
- High confidence: Australia, Bahrain, Canada, Switzerland, Czechia, Germany, Spain, the
  European Union layer, the United Kingdom, the Netherlands, Norway, the Philippines, Rwanda.
- 53 notes carry "No draft" in place of privacy-terms wording (in a few, for one of the two
  paragraphs only) because the law could not be established well enough.
- Sub-national law is covered only for the United States ([15 states](us-states_coverage.md))
  and, inside the one note, Canada. Australian states, Bosnia's entities, the Kurdistan
  Region, Gaza and the West Bank under military law were not researched.

## The home-versus-hosted contrast holds almost everywhere, as a comparison

- 138 notes record a constitutional protection of the home and 48 a limited one. A hosted
  copy is reached by an order served on the provider, on a lower standard and usually
  without the person being told.
- For the United States the owner's statement is correct as a comparison and wrong as an
  absolute. The [United States note](us_united-states.md) lists eight qualifications. The
  main ones: the hosted copy is also protected, only less (18 U.S.C. 2703; Carpenter;
  Chatrie v. United States, 29 June 2026); a warrant reaches the home; a co-occupant can
  consent to a search; a subpoena can order the customer to produce records without a
  warrant; the internet provider holds its own records of the same connections; a copy that
  leaves the home loses the home's protection.
- "A judge must approve a home search" is not universal. In 18 notes the prosecutor
  authorises it and in 2 the police do (China, Finland); among them are Switzerland, Italy,
  Colombia, Saudi Arabia, the United Arab Emirates and Vietnam. A jurisdiction variant must
  name who signs, not say "a warrant from a judge" by habit.

## Retention law that conflicts with "we do nothing unless you ask"

91 notes record a data retention mandate. Most bind telecom operators and internet access
providers only, and reach Tier 0 only if it were classified as one. The following notes
record a duty worded to reach hosting providers, application providers or "any service
provider", so an instance deployed there would have to keep logs the customer did not ask
us to keep. Read the note before relying on a row.

| Region | Jurisdictions (period in the note) |
|---|---|
| Americas | Brazil (application access logs 6 months), Honduras (5 years), Dominican Republic (90 days minimum), Paraguay (6 months, secondary source) |
| Asia-Pacific | China (6 months), India (180 days logs, 5 years subscriber records), Pakistan (1 year), Philippines (6 months), Thailand (90 days), Vietnam (period set by decree), Myanmar (3 years), Laos (90 days), Turkmenistan (12 months), Nauru (up to 12 months) |
| Europe | Russia (3 years metadata, stored in Russia), Turkey (1 to 2 years, hosting providers) |
| MENA | Egypt (180 days), Qatar (1 year), Palestine (3 years), Saudi Arabia (period set by regulator), Syria |
| Africa | Algeria (1 year), Ethiopia (1 year), Djibouti (1 year), Ghana (12 months, 6 years subscriber data), Nigeria (2 years), Cameroon, Republic of the Congo and Gabon (10 years), Côte d'Ivoire (3 and 10 years), DR Congo (12 months), Guinea (5 years), Angola and Mozambique (1 year) |

- Angola and the Philippines also require destruction at the end of the period, which
  conflicts with the binding rule that we never delete customer data on a timer.
- Canada's Bill C-22 (passed the Commons 18 June 2026, in Senate committee) would allow
  retention regulations of up to six months for "core providers".
- In the European Union general retention of traffic data is limited by the Court of
  Justice case law; national laws vary and several were struck down. See the
  [European Union note](eu_european-union.md).
- No federal retention mandate was found for the United States.

## Where no judge stands between the state and the hosted copy

In 41 notes metadata can be demanded by a prosecutor (21), the police (13) or the executive
(7) with no court order. Police or executive: Australia, Brunei, China, Indonesia, Malaysia,
Malta, Namibia, Nigeria, Poland, Singapore, Tanzania, Vanuatu, Vietnam, Gambia, Guinea,
Guyana, Cambodia, Myanmar, Thailand, Venezuela. In Australia this is by design for telecom
data (TIA Act ss 178-180).

## Secrecy, decryption and capability duties

- Gag orders: found in 100 notes, unknown in 101. No note records a jurisdiction that
  forbids them. The delayed-notice queue is needed everywhere.
- Notice to the person afterwards: required in 58, not required in 53, unknown in 90.
- Compelled decryption: on both provider and individual in 52, provider only in 28,
  individual only in 4. Hong Kong, Oman, Botswana, the United Kingdom and Australia have
  express duties on individuals.
- A duty to build or keep interception capability: 75 notes, mostly on licensed operators.
- Encryption licensing or registration: Libya and Malawi.

## Cross-border reach

- CLOUD Act executive agreements: the United Kingdom and Australia; Canada and the European
  Union negotiating.
- Budapest Convention: the notes record 89 parties. This field is the weakest in the
  section: the Council of Europe site refused automated access, so most values come from a
  Wikipedia list or an archived copy of 14 August 2026. Second Additional Protocol status
  is unverified nearly everywhere.

## Where the notes advise against a hosted instance

Venezuela, Yemen, Syria, Iran, Cuba, Nicaragua, El Salvador, Haiti; possible no-deploy
flags for Russia, Belarus, Turkey, China and Nauru. These are the agents' assessments from
the law and reported practice, for the owner and counsel to decide.

## What MineDefender must build, common to every instance

- An instance jurisdiction setting, and a privacy-terms variant that names who may sign an
  order for the hosted copy and who may authorise a home search in that jurisdiction.
- A legal-process intake with a validity check per jurisdiction (issuer, form, scope).
- A record of every demand, and counters for a transparency report.
- Customer notification by default, with a delayed-notice queue where an order forbids it.
- A preservation hold that suspends a customer-requested removal for the preserved copy
  only, and says so in the terms (18 U.S.C. 2703(f) in the United States).
- A deployment gate: no instance in a jurisdiction whose retention law reaches a hosting
  service until counsel has confirmed how the ownership promise can be kept there.
- Keeping the hosted copy to metadata only limits what can be demanded; it does not remove
  the demand.

## Open points and uncertainty

- No note has been reviewed by counsel, and no draft wording should be published.
- 64 low-confidence notes rest largely on a constitution plus secondary reports.
- Many statutes were read in old consolidations, unofficial translations or Internet
  Archive copies because official sites refused access; each note says which.
- Intelligence-service law is unknown in 108 notes, interception-capability duties in 111.
- Whether a customer-uploaded metadata log is "contents" or a "record" under 18 U.S.C. 2703
  is unresolved; it decides the standard the United States government must meet.
- The status of FISA Section 702 after September 2026 was not confirmed.
- Whether Tier 0 counts as a telecom or communications provider is unresolved in 61 notes.
