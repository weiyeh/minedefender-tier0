---
type: Status Note
title: "Per-customer allocation in Tier 0: what the owner requires (R117) and what is built"
description: "On 2026-12-02 the owner stated that every new Tier 0 customer gets a sign-on port, a proxy port and a URL path of their own, a PocketBase of their own with a proxy configuration page, and a password-protected private proxy. This note sets that beside the code and names the three differences, which are open questions Q119 to Q121."
tags: [tier-0, per-customer, pocketbase, proxy, ports, requirements, as-built]
status: draft
generated: { by: claude-fable-5-2, at: 2026-12-01T22:52:51Z }
sources:
  - id: owner
    resource: conversation 2026-12-02
    title: "Owner's statement, recorded word for word as ruling R117"
    author: human:weiyeh
  - id: r117
    resource: /opt/git/minedefender/docs/architecture/DECISIONS_LOG.md
    title: "R117 and questions Q119, Q120, Q121"
  - id: reqs
    resource: /opt/git/minedefender/docs/requirements.md
    title: "REQ-PRD-22, REQ-PRD-23, REQ-UX-06, REQ-SEC-24"
  - id: site-contract
    resource: contracts/site/README.md
    title: "Customer site contract v1 (sections 1, 2, 3, 7)"
  - id: code
    resource: crates/md-hosting/src/service.rs, crates/md-hosting/src/docker.rs, crates/md-portal/src/site.rs, crates/md-portal/src/private.rs, crates/md-localdefender/src/proxy.rs, backend/site/pb_hooks/lib/render.js
    title: "Code read on 2026-12-02; the customer journey test was not re-run after the repository split"
  - id: resources
    resource: kb/2026-11-18_000846_tier0-per-customer-resources-and-migration.md
    title: "Extends: Tier 0 per-customer resources and migration"
---

# Per-customer allocation: required and built

## What the owner requires (R117)

Stated on 2026-12-02 and recorded word for word in the decisions log. In short, each new
Tier 0 customer gets:

1. a sign-on port of their own;
2. a proxy port of their own;
3. a URL path of their own, such as `https://www.minedefender.com/md/{user-id}/`, which
   routes to their sign-on port;
4. behind that port, a PocketBase that serves only them;
5. in that PocketBase's pages, a proxy configuration page that says where their private
   proxy is;
6. a private proxy that needs a password, usable from a desktop or a mobile browser.

## What is built

| # | Required | Built | Where | Status |
|---|---|---|---|---|
| 1 | Sign-on port per customer | None. One login, at the portal. The customer's PocketBase listens on port 8090 inside the Docker network, with no host port. | `contracts/site/README.md` section 2; `crates/md-hosting/src/service.rs` (`SITE_PORT`) | Differs: Q119 |
| 2 | Proxy port per customer | One host port per customer, lowest free in `MD_PROXY_PORT_RANGE` (20000 to 20099 in the compose file) | `crates/md-hosting/src/service.rs`, `store.rs` | Built (REQ-PRD-22) |
| 3 | URL path per customer | `/md/{username}/`; the username is the customer's handle and proxy username. The portal checks the logged-in user owns it and relays through hosting. | `crates/md-portal/src/site.rs` | Built, over plain HTTP on the portal's address; the public name and HTTPS come with production |
| 4 | A PocketBase per customer | Container `md-customer-<id>-site`, own volume `md-customer-<id>-site-data` | `contracts/site/README.md`; `backend/site/` | Built (REQ-PRD-22) |
| 5 | Proxy configuration page in the customer's PocketBase | The page is in the portal: `/my` and `/c/{handle}` show host, port, username and steps per device. The site's home page links to it. | `crates/md-portal/src/private.rs`; `backend/site/pb_hooks/lib/render.js` | Differs: Q120 (REQ-UX-06) |
| 6 | Password-protected private proxy | Each customer's own container runs a Rust proxy for HTTP `CONNECT` and plain HTTP. Every request needs `Proxy-Authorization: Basic` with that customer's username and password. The password is shown only after the audited "Show my password". | `crates/md-localdefender/src/proxy.rs`; `crates/md-portal/src/private.rs` | Built (REQ-SEC-24); not SOCKS: Q121 |

Two readings were made and recorded with R117, not decided:

- "When a new person signs up": the build allocates at activation, after sign-up and
  payment, because R116 says data gathering starts only once the customer is properly
  logged in.
- "pingora-like or rust-socksd-like" is read as an example of shape, not a choice of
  product or protocol.

## What is still open

| Question | In short | Delegate's recommendation |
|---|---|---|
| Q119 | A real sign-on port per customer, or keep the relay? | Keep the relay: one HTTPS address to secure, no extra open port per customer, the browser never holds a container token |
| Q120 | Move the proxy configuration page into the customer's site? | Yes for host, port and username; keep "Show my password" in the portal, because the site never holds the password today |
| Q121 | Is SOCKS wanted, and must the proxy be encrypted before the first outside user? | Encrypted endpoint first; the password travels in clear text today |

Any of these changes `contracts/site/README.md` or the hosting contract, so it needs the
owner's ruling before it is built, and it is supervised work, not a change the feedback
loop builds by itself.

## Goal relationship

A customer's data, proxy and private pages each belong to that customer alone. This note
keeps the owner's wording, the build and the gaps side by side so that the next change to
any of them starts from the same facts. See
[Tier 0 knowledge map](2026-11-18_000842_tier0-knowledge-map.md) and
[Blockers before outside users](2026-11-18_000853_tier0-blockers-before-outside-users.md).
