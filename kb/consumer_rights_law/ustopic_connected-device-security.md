---
type: ConsumerRightsTopic
title: "United States: security of consumer connected devices"
description: "No federal law sets security requirements for consumer connected devices; California (and, reportedly, Oregon) require reasonable security features and no shared default passwords, the federal IoT Act covers only government purchases, and the FCC's voluntary Cyber Trust Mark label has not yet reached products."
jurisdiction: "United States"
code: us
topic: connected-device-security
laws:
  - { name: "California Security of Connected Devices law (SB 327 / AB 1906, 2018; AB 2392, 2022)", citation: "Cal. Civ. Code 1798.91.04 to 1798.91.06", in_force: "yes", url: "https://web.archive.org/web/2025/https://leginfo.legislature.ca.gov/faces/codes_displayText.xhtml?lawCode=CIV&division=3.&title=1.81.26.&part=4.&chapter=&article=", url_status: opened, source_kind: mirror }
  - { name: "Oregon connected device security law (HB 2395, 2019)", citation: "ORS 646A.813", in_force: "yes", url: "https://www.oregonlegislature.gov/bills_laws/ors/ors646A.html", url_status: unverified, source_kind: official }
  - { name: "IoT Cybersecurity Improvement Act of 2020", citation: "Pub. L. 116-207; 15 U.S.C. 278g-3a to 278g-3e", in_force: "yes", url: "https://www.law.cornell.edu/uscode/text/15/278g-3b", url_status: opened, source_kind: mirror }
  - { name: "FCC Cybersecurity Labeling for Internet of Things (U.S. Cyber Trust Mark) rules", citation: "47 CFR Part 8, Subpart B (8.201 to 8.222)", in_force: "partly", url: "https://www.ecfr.gov/current/title-47/chapter-I/subchapter-A/part-8", url_status: opened, source_kind: official }
  - { name: "FCC Public Notice selecting ioXt Alliance as Lead Administrator", citation: "DA 26-354 (13 April 2026)", in_force: "yes", url: "https://docs.fcc.gov/public/attachments/DA-26-354A1.txt", url_status: opened, source_kind: official }
  - { name: "FCC Public Notice adding routers produced in foreign countries to the Covered List", citation: "DA 26-278 (23 March 2026)", in_force: "yes", url: "https://docs.fcc.gov/public/attachments/DA-26-278A1.pdf", url_status: opened, source_kind: official }
  - { name: "Federal Trade Commission Act, section 5 (used against unreasonable device security)", citation: "15 U.S.C. 45", in_force: "yes", url: "https://www.law.cornell.edu/uscode/text/15/45", url_status: opened, source_kind: mirror }
confidence: medium
tags: [consumer-rights, us, connected-device-security]
generated: { by: claude-fable-5-2, at: 2026-11-19 }
verified_on: 2026-11-19
---

# United States: security of consumer connected devices

Back to the [consumer-rights law index](README.md) and the [United States note](us_united-states.md).

Research, not legal advice. Unless marked otherwise, each provision was read today at the linked source.

## What the law is

There is no federal statute that tells a manufacturer how secure a consumer camera, speaker, router or thermostat must be. Four things exist instead:

- **State device-security laws.** The [California Security of Connected Devices law, Civ. Code 1798.91.04 to 1798.91.06](https://web.archive.org/web/2025/https://leginfo.legislature.ca.gov/faces/codes_displayText.xhtml?lawCode=CIV&division=3.&title=1.81.26.&part=4.&chapter=&article=), in operation since 1 January 2020, and the [Oregon law, ORS 646A.813](https://www.oregonlegislature.gov/bills_laws/ors/ors646A.html), which could not be opened today.
- **A federal purchasing law.** The [IoT Cybersecurity Improvement Act of 2020, 15 U.S.C. 278g-3b](https://www.law.cornell.edu/uscode/text/15/278g-3b), tells the National Institute of Standards and Technology (NIST) to write security guidelines for devices that federal agencies buy, and [15 U.S.C. 278g-3e](https://www.law.cornell.edu/uscode/text/15/278g-3e) forbids agencies to buy devices that prevent compliance.
- **A voluntary federal label.** The FCC's [U.S. Cyber Trust Mark rules, 47 CFR 8.201 to 8.222](https://www.ecfr.gov/current/title-47/chapter-I/subchapter-A/part-8).
- **General consumer protection law.** The FTC treats seriously inadequate device security, or false security claims, as an unfair or deceptive practice under [section 5 of the FTC Act, 15 U.S.C. 45](https://www.law.cornell.edu/uscode/text/15/45); see the [consumer protection note](ustopic_consumer-protection-ecommerce.md).

Separately, the FCC controls which radio equipment may be sold through equipment authorization and its national-security "Covered List". On 23 March 2026 it [added routers produced in foreign countries to that list](https://docs.fcc.gov/public/attachments/DA-26-278A1.pdf).

## Who it protects and who must comply

California's law binds the "manufacturer", meaning "the person who manufactures, or contracts with another person to manufacture on the person's behalf, connected devices that are sold or offered for sale in California"; a contract "only to purchase and brand a connected device" does not make the buyer a manufacturer (Civ. Code 1798.91.05(c)). A "connected device" is "any device, or other physical object that is capable of connecting to the internet, directly or indirectly, and that is assigned an internet protocol address or Bluetooth address" (1798.91.05(b)). Retailers and app stores have no duty to check compliance (1798.91.06(b)).

The federal IoT Act binds federal agencies and, through contracts, their suppliers. It gives nothing directly to a household.

The FCC label is open to "consumer IoT products", defined as products "intended primarily for consumer use, rather than enterprise or industrial use", excluding medical devices regulated by the Food and Drug Administration and motor vehicles (47 CFR 8.203(b)). The programme is "voluntary" (47 CFR 8.203(k)). Products made by companies on the Covered List cannot carry the label (47 CFR 8.204).

## What rights it gives a person

Strictly, none of these laws gives an individual a right to demand anything. They set duties that benefit buyers:

- **Reasonable security built in (California).** The device must have "a reasonable security feature or features" that are appropriate to the nature and function of the device and to the information it handles, and "designed to protect the device and any information contained therein from unauthorized access, destruction, use, modification, or disclosure" (Civ. Code 1798.91.04(a)).
- **No shared default password (California).** If the device can be reached from outside the local network, it is deemed reasonable if "the preprogrammed password is unique to each device manufactured" or the device "requires a user to generate a new means of authentication before access is granted to the device for the first time" (1798.91.04(b)).
- **Freedom to modify your own device (California).** The law does not require a manufacturer "to prevent a user from having full control over a connected device, including the ability to modify the software or firmware running on the device at the user's discretion" (1798.91.06(c)).
- **A label to compare products (federal, not yet available).** The FCC IoT Label is to carry the Cyber Trust Mark and "a scannable QR code that directs consumers to a registry containing further information" about the product (47 CFR 8.203(f), 8.222).

## How a person uses those rights

- Before buying, check whether the device forces a new password at set-up and whether the maker states how long it will supply security updates. When labelled products appear, scan the QR code.
- After a security failure, complain to the State attorney general (California: also a city attorney, county counsel or district attorney) or to the FTC. An individual cannot sue under the California device law.

## Limits and common misunderstandings

- **The California law has no private right of action.** "The Attorney General, a city attorney, a county counsel, or a district attorney shall have the exclusive authority to enforce this title" (Civ. Code 1798.91.06(e)).
- **It sets no update or support period.** Nothing in the three sections requires security patches for any length of time.
- **It does not cover third-party software** the user adds (1798.91.06(a)), or devices already subject to federal security requirements (1798.91.06(d)).
- **The Cyber Trust Mark is not a legal minimum.** It is voluntary; a product without it is not unlawful.
- **The federal IoT Act is about government purchasing.** It does not regulate what is sold to households.
- **The router decision is not a recall.** According to law-firm summaries, routers authorised before 23 March 2026 may still be sold and used; this point was not confirmed in the notice text read today.

## Enforcement and remedies

- California: public prosecutors only; the title states no penalty amount.
- FCC label: misuse of the label and loss of authorisation are handled under 47 CFR 8.216 (termination of authorisation); not read in detail.
- FTC: orders and, for order or rule violations, civil penalties under 15 U.S.C. 45(l) and (m).
- Covered List: "covered" equipment "is prohibited from receiving equipment authorizations" (DA 26-278), which stops new models reaching the market lawfully.

## Recent changes (2024 to 2026)

- **2024**: the FCC adopted the labelling rules now in 47 CFR Part 8, Subpart B (adoption date not re-checked).
- **2025**: the programme stalled. News and law-firm reports say the FCC opened a review of the first Lead Administrator, UL Solutions, in mid-2025 and that UL resigned on 19 December 2025; neither point was confirmed from an FCC document today.
- **13 April 2026**: the FCC's Public Safety and Homeland Security Bureau [selected ioXt Alliance as the new Lead Administrator](https://docs.fcc.gov/public/attachments/DA-26-354A1.txt) (DA 26-354, opened).
- **27 October 2026**: the FCC was reported to have sought comment on label display, renewal and post-market monitoring; the notice was not found today. No product is reported to carry the mark yet.
- **23 March 2026**: routers "produced in a foreign country" were added to the Covered List on the basis of a national security determination dated 20 March 2026; producers may apply for "Conditional Approval" from the Department of War or the Department of Homeland Security (DA 26-278, opened).
- **2023**: California's law gained a safe harbour for devices that meet and carry a "NIST conforming labeling scheme" label (Civ. Code 1798.91.04(c), effective 1 January 2023).

## State laws that go further

California and Oregon are the only state device-security laws found. Oregon's is reported to mirror California's but to apply only to devices used primarily for personal, family or household purposes; unverified today. No state was found that requires a minimum security-update period or a vulnerability-reporting contact, as the United Kingdom and the European Union now do. State data-security and breach-notification laws apply to the data a device maker holds; see the [privacy law state notes](../privacy_law/us-states_coverage.md).

## What it means for MineDefender

- **California device law** binds MineDefender as manufacturer of the home box if the box is sold or offered in California and MineDefender makes it or has it made to its design: ship each unit with a unique preprogrammed credential or force a new one at first use, and document the security features against 1798.91.04(a).
- **White-label hardware**: if MineDefender only buys and brands an existing device, the duty stays with the original manufacturer (1798.91.05(c)); the supply contract should require compliance.
- **User control**: the law does not require locking the customer out of the firmware (1798.91.06(c)), which fits a design in which the customer owns the box.
- **FCC Covered List**: if the home box is a router or contains router functions and is produced abroad, a new model may be refused FCC equipment authorisation unless a Conditional Approval is obtained (DA 26-278); counsel must classify the device before hardware is ordered.
- **Cyber Trust Mark**: voluntary; plan for NIST IR 8425 baseline criteria so that the box can apply when the programme opens (47 CFR 8.201, 8.208).
- **Hosted service**: not a "connected device"; its security is judged under section 5 of the FTC Act and state data-security law.
- **FTC Act**: every security claim on the box or the website must be true (15 U.S.C. 45(a)(1)).

## Lesson drafts for the Tier 0 website

**Lesson 1: The password on the sticker** (counsel review pending)
- Current reality: California law says a connected device reachable from the internet should come with a password unique to that unit, or make you set your own before first use.
- The difference: A device where every unit shares "admin/admin" does not meet that standard.
- What it means for you: When you set up a device, change the password if it lets you skip the step, and prefer devices that force the change.
- What it does not mean: It does not mean the device will receive security updates, and you cannot sue under this law yourself.
- Teaching note: Cite Cal. Civ. Code 1798.91.04(b). Say that few other states have such a law.

**Lesson 2: A security label that is coming, not here** (counsel review pending)
- Current reality: The FCC has created a voluntary "U.S. Cyber Trust Mark" for consumer smart devices. A new administrator was chosen in April 2026, and labelled products are not yet in shops.
- The difference: Until the label arrives there is no standard way to compare the security of two devices on a shelf.
- What it means for you: Look for the maker's own statement of how long it will provide updates.
- What it does not mean: A missing label does not mean a product is unsafe or illegal.
- Teaching note: Date-stamp; re-check FCC status before publishing.

## Open points and uncertainty

- Oregon's statute was not opened (the legislature's site refused connections; no archive copy loaded); everything said about it is unverified.
- The UL withdrawal, the 2025 FCC review and the October 2026 public notice rest on secondary reports.
- Whether previously authorised foreign-made routers remain saleable, and the status of any FCC proposal to restrict them, was not confirmed from FCC documents.
- The California text was read in an Internet Archive copy of the official page dated 2025.
