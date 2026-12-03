---
type: Decision
title: "Project goal: the most secure personal firewall, one a frontier-level AI cannot penetrate"
description: "States the goal that all kb notes serve, sketches the threat model it implies, and maps the existing notes onto it."
tags: [goal, threat-model, personal-firewall, ai-attacker, openbsd, pf, rust]
status: draft
generated: { by: claude-fable-5-1, at: 2026-11-12T09:52:00Z }
sources:
  - id: user
    resource: conversation 2026-11-12
    title: "Goal stated by the project owner"
  - id: comparison
    resource: kb/2026-11-12_044315_kernel-core-comparison-security-performance.md
    title: "Kernel core comparison"
  - id: claim
    resource: kb/2026-11-12_044901_are-rust-kernels-less-secure-than-openbsd-today.md
    title: "Rust kernels vs OpenBSD claim"
  - id: effort
    resource: kb/2026-11-12_044900_vmm-hardening-effort-and-core-port-effort.md
    title: "Effort tables"
---

# Project goal

Build the most secure personal firewall possible: a device or system that a
frontier-level AI attacker cannot penetrate. Stated by the project owner on 2026-11-12.

## What "frontier-level AI attacker" implies for the threat model

- The attacker reads all public source, including this kb if published, and can find
  bugs at the rate of a large expert team working continuously. Obscurity is worth
  nothing; only bug absence and containment count.
- The attacker tries every bug class at once: memory corruption, logic errors in parsing
  and state machines, side channels, configuration mistakes, and protocol-level abuse.
  A defense that covers one class and not the others is not a defense.
- The attacker is patient and automated, so denial-of-service and resource exhaustion
  are in scope, and so are slow information leaks.
- The attacker may already be inside the LAN or on a device behind the firewall, so the
  firewall must assume hostile traffic from both sides and keep its own management
  plane unreachable.
- The attacker cannot be out-thought on a single mistake, only out-structured: smaller
  attack surface, fewer lines of unsafe code, hard isolation boundaries, and verified
  core paths.

## What this means for the choices recorded in this kb

- OpenBSD with pf is the strongest shipping base today (see the claim note), so the
  near-term firewall is OpenBSD-based and the security review of obsd-src is direct work
  on the goal. Every bug found and fixed there raises the bar.
- The attack surface of a personal firewall is small by nature: a packet filter, a few
  NIC drivers, a management interface, DHCP and DNS helpers, and update tooling. That is
  exactly the narrow hardware and feature profile that makes a memory-safe core
  tractable (tier 1 in the effort notes).
- Hypervisor hardening matters if the firewall hosts isolated services or if the
  firewall itself runs as a guest; the VMM notes feed that decision.
- The long-term path, a memory-safe core with OpenBSD-depth mitigations, pledge and
  unveil, hardware-enforced driver isolation, and a verified packet path, is the only
  structure that removes whole bug classes rather than individual bugs. The effort
  tables size that path.

## Open questions this goal raises (each deserves its own future note)

- Which parts of pf and the network input path should be verified first.
- Whether the firewall's management plane should exist at all on the device, or only
  through an air-gapped or physically switched channel.
- How updates are delivered and verified without creating a remote code path.
- What a frontier AI attacker can do with timing and power side channels on commodity
  hardware, and whether that changes the hardware choice.
