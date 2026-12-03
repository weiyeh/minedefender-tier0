---
type: ConsumerRightsTopic
title: "United States: tracking and cookies"
description: "The United States has no cookie-consent statute; online tracking is contested through the federal Wiretap Act, all-party-consent state wiretap laws such as California's CIPA, the Video Privacy Protection Act, and state privacy laws that make the Global Privacy Control signal binding."
jurisdiction: "United States"
code: us
topic: tracking-cookies
laws:
  - { name: "Wiretap Act (ECPA Title I), interception prohibited", citation: "18 U.S.C. 2511", in_force: "yes", url: "https://www.govinfo.gov/link/uscode/18/2511?type=usc&year=mostrecent&link-type=html", url_status: opened, source_kind: official }
  - { name: "Wiretap Act, civil action", citation: "18 U.S.C. 2520", in_force: "yes", url: "https://www.govinfo.gov/link/uscode/18/2520?type=usc&year=mostrecent&link-type=html", url_status: opened, source_kind: official }
  - { name: "Video Privacy Protection Act (VPPA)", citation: "18 U.S.C. 2710", in_force: "yes", url: "https://www.govinfo.gov/link/uscode/18/2710?type=usc&year=mostrecent&link-type=html", url_status: opened, source_kind: official }
  - { name: "California Invasion of Privacy Act (CIPA), wiretapping", citation: "Cal. Penal Code 631", in_force: "yes", url: "https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=PEN&sectionNum=631", url_status: blocked, source_kind: official }
  - { name: "CIPA, civil action", citation: "Cal. Penal Code 637.2", in_force: "yes", url: "https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=PEN&sectionNum=637.2", url_status: blocked, source_kind: official }
  - { name: "CIPA, pen registers and trap and trace devices", citation: "Cal. Penal Code 638.51", in_force: "yes", url: "https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=PEN&sectionNum=638.51", url_status: blocked, source_kind: official }
  - { name: "California Consumer Privacy Act, opt-out preference signal", citation: "Cal. Civ. Code 1798.135", in_force: "yes", url: "https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=CIV&sectionNum=1798.135", url_status: blocked, source_kind: official }
  - { name: "California Opt Me Out Act (AB 566), browser opt-out signal", citation: "Cal. Civ. Code 1798.136; operative 1 January 2027", in_force: "no", url: "https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=CIV&sectionNum=1798.136", url_status: blocked, source_kind: official }
  - { name: "Colorado Privacy Act, universal opt-out mechanism", citation: "C.R.S. 6-1-1306(1)(a)(IV); 4 CCR 904-3, Part 5", in_force: "yes", url: "https://coag.gov/uoom/", url_status: opened, source_kind: official }
  - { name: "Florida Security of Communications Act", citation: "Fla. Stat. 934.03", in_force: "yes", url: "http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0900-0999/0934/Sections/0934.03.html", url_status: opened, source_kind: official }
  - { name: "Washington privacy act, recording and interception", citation: "RCW 9.73.030", in_force: "yes", url: "https://app.leg.wa.gov/RCW/default.aspx?cite=9.73.030", url_status: opened, source_kind: official }
confidence: medium
tags: [consumer-rights, us, tracking-cookies]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# United States: tracking and cookies

Back to the [consumer-rights law index](README.md) and the [United States note](us_united-states.md).

This is a research summary of statute text read on 2026-11-19. It is not legal advice. Government interception under the same statutes is in the [government access note](../government_access/us_united-states.md); the general state privacy statutes are in the [privacy law section](../privacy_law/us-states_coverage.md).

## What the law is
No federal statute requires consent for cookies, and there is no United States equivalent of the European cookie banner rule. Instead, three bodies of law are used.

1. **Wiretap law.** The federal [Wiretap Act](https://www.govinfo.gov/link/uscode/18/2511?type=usc&year=mostrecent&link-type=html) forbids intentionally intercepting the contents of an electronic communication. State statutes do the same and are often stricter. They were written for telephone taps and are now applied to website code that sends a visitor's clicks, searches, chat messages or keystrokes to a third party: tracking pixels, session replay scripts and chat widgets.
2. **The [Video Privacy Protection Act](https://www.govinfo.gov/link/uscode/18/2710?type=usc&year=mostrecent&link-type=html) (VPPA, 1988).** Written for video rental shops, it forbids a "video tape service provider" from knowingly disclosing which videos an identifiable consumer requested or obtained. It is now applied to websites that pass video-viewing data with a user identifier to advertising and social media companies.
3. **State privacy statutes with opt-out signals.** California and Colorado, and other states, require businesses to treat a browser signal such as the Global Privacy Control (GPC) as a valid opt-out of sale, sharing or targeted advertising.

## Who it protects and who must comply
The Wiretap Act protects any person whose communication is intercepted and binds "any person" who intercepts. State wiretap laws protect people in the state, or communicating with someone there. The VPPA protects a "consumer", defined as "any renter, purchaser, or subscriber of goods or services from a video tape service provider", and binds anyone in the business of renting, selling or delivering "prerecorded video cassette tapes or similar audio visual materials" (18 U.S.C. 2710(a)(1), (4)). The opt-out signal rules protect residents of the state and bind businesses above that state's size thresholds.

## What rights it gives a person
- **Federal: one party's consent is enough.** Interception is lawful where the interceptor is a party to the communication or one party has given prior consent, unless the purpose is to commit a crime or tort (18 U.S.C. 2511(2)(d)). A website is normally a party to its visitors' communications, so the federal Act rarely stops a site's own tracking.
- **California: every party must consent.** [Penal Code 631](https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=PEN&sectionNum=631) (read through the Internet Archive copy) penalises anyone who "willfully and without the consent of all parties to the communication" reads or attempts to read the contents of a message in transit, and anyone who aids that. Plaintiffs argue that a third-party vendor reading a visitor's chat or form entries in real time is such an eavesdropper and that the website aids it.
- **Florida and Washington: all-party consent.** [Fla. Stat. 934.03(2)(d)](http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0900-0999/0934/Sections/0934.03.html) makes interception lawful when all parties have given prior consent. [RCW 9.73.030](https://app.leg.wa.gov/RCW/default.aspx?cite=9.73.030) forbids intercepting or recording a private communication without first obtaining the consent of all participants.
- **Video viewing is confidential.** A provider may disclose personally identifiable viewing information only in listed cases, chiefly with the consumer's informed written consent given in a form separate from other terms, either at the time of disclosure or in advance for no more than two years, and withdrawable (18 U.S.C. 2710(b)(2)(B)). Old records must be destroyed no later than one year after they stop being needed (2710(e)).
- **A browser signal counts as an opt-out.** In California a consumer may opt out of sale and sharing through an opt-out preference signal, and a business must comply with it ([Civ. Code 1798.135(e)](https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=CIV&sectionNum=1798.135), read through the archive copy). In Colorado, since 1 July 2024, covered businesses must let consumers opt out of sale and targeted advertising through a recognised universal opt-out mechanism, and the Attorney General's [published list](https://coag.gov/uoom/) names GPC as the only one recognised so far.

## How a person uses those rights
1. Turn on Global Privacy Control in a browser or extension that supports it. No account or form is needed; the signal travels with each request.
2. Use the "Do Not Sell or Share My Personal Information" or "Your Privacy Choices" link where a site shows one.
3. Complain to the state attorney general, or in California to the Privacy Protection Agency, about a site that ignores the signal.

## Limits and common misunderstandings
- **A cookie banner is not required by federal law.** Sites show them because of European visitors, state privacy laws or litigation risk.
- **Consent defeats most claims.** If a site clearly discloses its tracking and the visitor agrees before the data flows, the wiretap theories generally fail. Disputes are about whether consent was real and came first.
- **Outcomes vary by court.** Whether a vendor is a third-party eavesdropper or just the site's tool, whether data was intercepted "in transit", and whether a visitor suffered enough harm to sue in federal court are decided differently by different judges. This summary of case law was not re-verified today.
- **"Do Not Track" is not GPC.** The older Do Not Track browser setting has no legal effect under these statutes; GPC does in the states that recognise it.
- **GPC is an opt-out of sale, sharing and targeted advertising.** It does not block all cookies, analytics or first-party personalisation.

## Enforcement and remedies
- **Wiretap Act:** private action for the greater of actual damages plus the violator's profits, or statutory damages of the greater of $100 a day or $10,000, plus punitive damages and fees; two-year limit from when the person could reasonably discover the violation ([18 U.S.C. 2520](https://www.govinfo.gov/link/uscode/18/2520?type=usc&year=mostrecent&link-type=html)).
- **California CIPA:** private action for the greater of $5,000 per violation or three times actual damages ([Penal Code 637.2](https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=PEN&sectionNum=637.2), read through the archive copy).
- **VPPA:** private action for actual damages but not less than liquidated damages of $2,500, punitive damages and fees; two-year limit (18 U.S.C. 2710(c)).
- **Opt-out signals:** enforced by the California Privacy Protection Agency and Attorney General and the Colorado Attorney General; no private lawsuit for ignoring the signal.

## Recent changes (2024 to 2026)
- **VPPA before the Supreme Court.** The Court granted review on 26 January 2026 in [Salazar v. Paramount Global](https://www.law.cornell.edu/supct/cert/25-459) (No. 25-459) to decide whether a "consumer" must have subscribed to the provider's audiovisual goods or services, or whether any of its goods or services, such as a newsletter, is enough. Secondary sources report argument in October 2026. No decision had been found as of today.
- **Browsers must offer the signal in California from 2027.** [Civil Code 1798.136](https://leginfo.legislature.ca.gov/faces/codes_displaySection.xhtml?lawCode=CIV&sectionNum=1798.136) (AB 566, signed 8 October 2025 per the state agency; text read through the archive copy) provides that a business shall not develop or maintain a browser that lacks a consumer-configurable setting to send an opt-out preference signal. It becomes operative on 1 January 2027.
- **California wiretap reform not enacted, so far as known.** A 2025 bill (SB 690) that would exempt tracking for a "commercial business purpose" from CIPA was reported to have stalled; its status was not verified today.

## State laws that go further
- **Florida** and **Washington:** all-party consent, above.
- **Pennsylvania** (18 Pa.C.S. 5704), **Massachusetts**, **Illinois** and **Maryland** are commonly listed as all-party-consent states and have seen website-tracking cases. Their statutes were not read today; no pointers are given and this is unverified.

## What it means for MineDefender
- **Hosted service:** the Tier 0 site must not load third-party pixels, session replay or chat scripts that transmit visitor input before consent, because a California, Florida or Washington visitor has not consented as a party (Cal. Penal Code 631(a), 637.2; Fla. Stat. 934.03; RCW 9.73.030); the simplest build is first-party analytics only, with no content capture.
- **Hosted service:** detect the `Sec-GPC: 1` request header and treat it as an opt-out of any sale or sharing (Cal. Civ. Code 1798.135(e); C.R.S. 6-1-1306(1)(a)(IV)); since we should not sell or share at all, this is a documented no-op.
- **Hosted service:** if lessons are delivered as video, never send a video title or URL together with a user identifier to an advertising or social platform, and delete viewing logs within a year of their purpose ending (18 U.S.C. 2710(b), (e)).
- **Home box:** a box that inspects household network traffic must not capture the contents of other people's communications, since the owner's consent is only one party's and adult household members and guests have their own rights (18 U.S.C. 2511(1)(a), (2)(d); Cal. Penal Code 631); limit the box to connection metadata and blocking, and tell users to inform people on their network.

## Lesson drafts for the Tier 0 website

### Lesson 1: One browser switch that businesses must obey (counsel review pending)
- **Current reality:** Opting out of data sales site by site, through links at the bottom of each page, is tedious, and few people do it.
- **The difference:** Global Privacy Control is a browser setting that sends an automatic "do not sell or share my data" message to every site you visit. California and Colorado law require covered businesses to honour it, and from 2027 California requires browsers themselves to offer the setting.
- **What it means for you:** Turn it on once in a browser or extension that supports it. For residents of states that recognise it, it has legal force without filling in any form.
- **What it does not mean:** It does not block all cookies or stop a site from using data you gave it directly, and businesses outside those laws may ignore it.
- **Teaching note:** Show the setting in two common browsers. Distinguish it from the old "Do Not Track". Not legal advice.

### Lesson 2: Why American sites have no cookie law, and what fills the gap (counsel review pending)
- **Current reality:** Visitors see cookie banners and assume a law requires them and that clicking "accept" is compulsory.
- **The difference:** The United States has no cookie-consent statute. What limits tracking is older law: wiretap statutes that, in states such as California, Florida and Washington, require every party's consent before a communication is intercepted.
- **What it means for you:** A banner is the site asking for your agreement so that it is protected. You can decline optional tracking, and the site should still work.
- **What it does not mean:** It does not mean all tracking is unlawful or that a site owes you anything for using trackers; courts decide these cases differently.
- **Teaching note:** Keep neutral; do not suggest learners can make claims. Not legal advice.

## Open points and uncertainty
- The Supreme Court's decision in Salazar v. Paramount Global is pending; recheck before publishing lesson 3.
- Case-law statements about pixels, session replay and standing were not re-verified against opinions today.
- California Penal Code 632 and the CCPA regulations on opt-out preference signals were not opened; California sections cited were read through archive copies because the official site refuses scripts.
- Pennsylvania, Massachusetts, Illinois and Maryland statutes and the other states' signal rules were not read.
