# Backlog

- [x] TERM-01 Owner accepted the engineering consolidation and interface foundations. Corrected named previews, responsive sheets and browser preview initialization. See the [handoff](docs/handoff.md) for focused verification.

States are [ ] pending, [~] active, [x] verified and [!] blocked. Work top to bottom within each milestone. Keep IDs stable and record blockers with a resume condition. See [roadmap](docs/roadmap.md).

- [x] P0-01 Initialize the workspace. A locked Rust build and a browser build after setup succeed, the operating guides and handoff exist, and a CI workflow invokes the local checks.
- [x] P0-02 Establish storage. Compose becomes healthy, the initial migration applies on clean PostgreSQL and reruns safely on an initialized database, and configuration rejects unknown keys, rules and conflicting realm bindings.
- [x] P1-01 After P0, expose probes and versioned WebSockets. Verify missing binding and closed-pool readiness failures, serialized messages, origin rejection, mismatch, malformed and repeated hello, and generated type consistency.
- [x] P1-02 After P1-01, connect both clients. Show genuine realm data and version, disconnect, reconnect and report unavailable servers. Verify manually or with a smoke harness in a terminal and browser. Automated lifecycle coverage belongs to P1-03.
- [x] P1-03 After P1-02, automate client lifecycle regression checks. Run both real clients against a disposable server in CI. Assert compatible and incompatible negotiation, interruption, retry, resize, browser focus, clean close and terminal restoration. Bound waits and clean up processes on failure. Keep test-only fixtures out of shipped programs.
- [x] P1-04 After P1-01, harden transport. Make listen address, allowed origins and client endpoints configurable with safe defaults. Demonstrate two simultaneous isolated realm servers. Test saturation and permit release, idle expiry, shutdown with active sockets and bounded probe load. Record baseline latency.

## P2 · Accounts

All player-facing items require the same keyboard flows, safe error feedback and interruption tests in both clients. Follow [ADR 003](docs/decisions/003-accounts.md) and [approved requirements](docs/product/requirements.md).

- [x] P2-01 After P1-03, settle account identifiers, verification, recovery, sessions, TLS and trust boundaries. Record threats, credential handling and revocation before collecting passwords.
- [x] P2-04 After P2-01, implement configurable SMTP delivery for both message purposes and local Compose Mailpit. Verify inbox contents, unsafe configuration rejection and transport failure. Workflow redemption follows below.
- [x] P2-05 After P2-01, implement authoritative account identifier parsing and a separate central database migration. Verify reserved names, original capitalization, whole-address lowercase matches, preserved dots and tags, rollback, concurrent uniqueness and populated rerun.
- [x] P2-06 After P2-05 and P1-04, launch the dedicated account service with its own database, verified TLS and restricted origins. Exercise both clients, certificate rejection, bounded requests, secret redaction and migration isolation. Keep passwords out of realm processes.
- [x] P2-07 After P2-06 and P2-04, register through both clients. Share validation cases and clear feedback. Hash passwords off networking workers. Atomically persist identity, password hash and expiring verification digest. Test duplicate races, throttling, SMTP failure and retry.
- [x] P2-08 After P2-07, redeem verification codes and provide rate-limited resend. Verify real Mailpit delivery, expiry, replacement, replay, concurrent use and denial of unverified public gameplay.
- [x] P2-02 After P2-08, complete registration and login with either identifier, concurrent sessions, logout, expiry and revocation. Test invalid login, throttling, redaction, restart and reconnection.
- [x] P2-09 After P2-02, implement forgotten password and reset via Mailpit. Verified Mailpit delivery, generic requests, expiry, replacement, concurrent redemption and session revocation through real clients and services.
- [x] P2-10 After P2-09, support optional remembered login. Verify secure browser cookies, OS credential storage, unavailable storage, restart, rotation, replay and logout.
- [x] P2-03 After P2-02, provide the authenticated directory and authorize entry before character selection. Isolate each realm database and migrate bindings explicitly. Reject unauthenticated, unverified, expired, revoked, replayed and wrong-realm access. Verify independent deployment and isolation.

## Deployment verification outside P2

- [ ] OPS-01 Before public release, exercise the installed termyra client and saved preferences on a separate Windows workstation with Credential Manager available and locked. Verify private CA rejection and trusted restoration on restart. Linux PTYs cannot establish Windows behavior.
- [ ] Investigate combined WSS intermittency if reproduced. Verify unlocked Linux Secret Service and Windows Credential Manager under OPS-01 before release.
- [ ] OPS-02 Before public release, verify external DNS, ACME renewal, any upstream proxy and actual STARTTLS relay delivery and redemption in a controlled deployment. Requires a domain, ingress and operator-managed mail credentials. Check rate limits with actual forwarded client addresses and audit service exposure from a separate network.
- [x] TEST-01 Private test projects and ports. Two simultaneous PostgreSQL and Mailpit fixtures retained distinct rows and mail. Forced failure cleanup preserved the other fixture.
- [x] DX-01 Establish impact tiers, grouped commands, private verification and developer references. The [root quick start](README.md#first-checkout) covers first setup, CLI launch and daily recipes. The [command reference](scripts/README.md) has a tested entry for every public recipe. Checked pre-setup help, Linux setup reconciliation, image identity, data and trust preservation, HTTPS API and hot reload.
- [ ] DX-02 Exercise just recipes under Windows PowerShell and verify watcher interruption. Check help, parameter quoting, Docker named pipe and cleanup with disposable resources. Linux evidence cannot close this.

## Deployment and player interface priority

- [x] DEP-01 Split web delivery from Caddy. Verify populated migration, independent rebuild, new IP, live WSS, native admission and remote outages.
- [x] UI-01 Redesign and inspect the existing account and realm flows in both clients before resuming P3-10. Apply the same conventions in P3-11.
- [x] UI-02 Apply the approved terminal shell, theme, form and selection patterns. Verify both clients, resize, color fallbacks, offline recovery and the comparison gallery.

- [x] UI-03 Refine semantic colors, mnemonic shortcuts, authenticated identity and service state. Verify distinct display names, both clients and a nine-realm directory.

## P3 · Characters

The owner approved classes, name policy, reservation and creation choices. P3-01 retains the original character management outcome. Its dependent increments specify acceptance. P2 platform checks remain open independently.

- [x] P3-01 Character domain through management. After P2, introduce shared actors and permanent player identity. Deliver create, list, inspect, select and manage with explicit class, realm-unique names, slot enforcement and fencing. Close after P3-12.
- [x] P3-02 After actor foundations, validate versioned content and document authoring. Reject duplicates, broken references and incompatible data.
- [x] P3-02a Split authored sources by domain. Verify deterministic discovery, named presets, reference diagnostics, file moves, original grants and pinned prior releases. Keep future effects explicit.
- [x] P3-03 After actor foundations, verify signed modifiers, all point costs, flexible bonuses, rank values and grant provenance.
- [x] P3-04 After P3-02/03, deliver the approved races, skill mappings, classes, specializations, backgrounds, traits and race-specific name pools.
- [x] P3-05 After P3-02, define shared items, proficiency requirements, selectable kits, possessions and an allocation plan with distinct owned items.
- [x] P3-06 After P3-04/05, validate Quick and Custom builds with the same rules. Exercise all 72 pairs and 864 triples, replacements, invalid choices and recommendation changes.
- [x] P3-07 After P3-06, commit realm and account ownership, content version, equipment and idempotent creation. Race slots and names. Verify rollback and restart.
- [x] P3-08 After P3-07, enforce lifecycle, timed reservations, recovery, history, active adventure blocks and permanent Hardcore death.
- [x] P3-09 After P3-01 foundations, verify company ownership, empty initial roster, capacity and solo parties. Integrate with P3-07.
- [x] P3-10 After persistence, expose bounded management commands, replay-safe confirmations and exclusive character sessions. Check stale connections and reconnect.
- [x] P3-10a Verify database session replacement, scoped active and archive pages, pinned snapshot inspection and live suggestions including exhausted pools. Socket integration passed under P3-10.
- [x] P3-10b Read authored race and class labels from each pinned release on active and archive pages. Preserve IDs internally and distinguish missing legacy labels.
- [x] P3-10c Expose lease-bounded active and archive reads with pinned labels and slot usage. Exercise both clients, rejection and expiry.
- [x] P3-10d Confirm lifecycle changes, inspect and select on both clients. Verified replay, replacement and populated clients with creation.
- [x] P3-11 After P3-10, implement both keyboard clients with empty roster, recommendations, editable choices, review, entry, inspection, recovery and archives.
- [x] P3-12 After both clients, verify all workflows, restart, concurrency, isolation, interruption and narrow-screen usability. Capture evidence.
- [x] P3-13 Refine the shared sheets, creation and management flows. Validate both live clients, pinned grants, dependent edits, safe confirmations, full rosters and interrupted review. Inspect the before-and-after gallery.

## P4 — Complete playable RPG

**Complete and owner accepted at 72f5f5b**

The owner approved checkpoint 2 at c77aa1b and A6, A7 and native Remember Me at 927463b. P4-INFRA remains complete. A8 was approved at 85fb450. A9 is accepted. The owner validated both clients through the public proxy and accepted the deployment corrections.

- [x] P4-A0 Owner authorized corrective implementation and grouped approval gates.
- [x] P4-A4 Controlled tavern and versioned data approved at c77aa1b.
- [x] P4-A5 Board, preparation and departure approved at c77aa1b. See [evidence](docs/design/gameplay/README.md#audit-traceability).
- [x] EVAL-01 [Browser evaluation](docs/ratzilla.md) at 6790cce. The owner selected Option C.
- [x] CLIENT-01 Deliver the [shared Rust client](docs/decisions/008-unified-client.md), verify both targets, retire evaluation resources and integrate locally.
- [x] P4-A6 — Dungeon Generation, Exploration and Discovery. Implemented. Approved at 927463b.
- [x] P4-A7 — Release 4 combat corrections implemented with play v11. Approved at 927463b.
- [x] P4-A8 Live character sheet and private inspection approved at 85fb450.
- [x] P4-A9 Inventory, equipment, loot and merchant wearer selection accepted. See [handoff](docs/handoff.md) for verification limits.
- [x] DESIGN-01 Owner authorized P4-A through P4-F and provisional tuning. See [mechanics](docs/product/mechanics.md).
- [x] P4-A First solo checkpoint, a1ab632 and 542c372. All nine starting classes and 18 kits tested. Live shared-character battle, client handoff, boss, rewards, rescue and return verified. PostgreSQL tests cover retry, settlement and Hardcore death. Further coverage below.
- [x] P4-A2 Complete independent victories on both clients and resume an encounter across an actual realm process restart. Verified on d82ac35 with a shared Bard.
- [x] P4-A3 Retain upgraded Cargo versions and verify existing password and vault compatibility, HTTPS, WSS and isolated account journeys.
- [x] INFRA-01 Inventory static assumptions and record approved deployment boundaries.
- [x] INFRA-02 Issue, verify, renew and export deployment PKI with isolated identities, protected state and scheduled renewal.
- [x] INFRA-03 Require verified service and PostgreSQL TLS and mutual realm authentication.
- [x] INFRA-04 Persist permanent registry and fenced instance leases. Verify heartbeats, availability, revocation and both dynamic clients.
- [x] INFRA-05 Provision independent realms and optional bundled or external ingress. Verify lifecycle, backup and recovery.
- [x] INFRA-06 Rehearse populated migration and rollback. Verify live battle during third realm creation, restart, persistence and renewal. Notify owner before disruption.
- [x] P4-B1 Show actual attack probabilities and support one quick tonic before the main action. Check old saves, repeated use, healing caps, RNG and round continuation.

A10–A14 and the former P5–P11 tasks are acceptance criteria within this milestone. The owner accepted the integrated game.

- [x] Company and preparation (PARTY-01, LOC-01, FUNDS-01). Private tavern candidates, first free hire, subsequent atomic fees, refresh after completion, formation, reserve swaps, safe dismissal, readiness and locked departure. Tested duplicate and foreign rejection, shared control fencing and restart.
- [x] Manual party combat and exploration (P4-B, P4-01, P7-01, P6-01). Individual initiative, rank protection, resources, ally support, rescue, effects, interrupts, summons, escape, assisted checks and persisted attempts. Verified solo and manual company decisions through handoff and resume.
- [x] Equipment, trade, storage and supplies (P4-C, P8-02, TRADE-01). Member sheets, loan custody and fittings, merchant, ten buybacks, partial storage and upgrades, supplies, recovery and inn advice. Exercised price, capacity, protection and duplicate transaction checks.
- [x] Advancement (P4-E). One settlement pays active and reserve XP. Reviewed promotions resume at safety. Tested all 27 paths through level 20 and a live first promotion.
- [x] Adventure variety and itemization (P4-D, P5-02, P8-01, BOARD-01, P5-01, P9-01). Two new two-floor families, five finds, threat guidance, writ and altar alternatives and optional local rescues. Checked 60 family, tier and size combinations, both accords and one-time rewards.
- [x] Outcomes (A10–A13, P11-01a, P11-01). Battle history, cache access, persistent remains, extraction, withdrawal, abandonment, wounds, disease, exhaustion, favors, recovery and memorials. Checked private receipts, slot release, terminal races, rollback and retry.
- [x] Integration and owner review (A14, P4-F, P4-F1). The connected browser and native journey, restart, 40 reference pairs, six additional pairs and 756 sampled keeper fights passed. The owner accepted gameplay and visuals with provisional balance. See [evidence and limits](docs/handoff.md).

## P5 — Dynamic adventures and itemization

Complete at f250147 under owner authorization following the focused replay. Client and realm 0.6.1, play content 9. Use the [design and acceptance criteria](docs/product/gameplay.md#p5--dynamic-adventures-and-itemization).

- [x] P5-COMPOSE Generate compatible, solvable situations with stable boards, bounded recent variation, protected clues and replayable alternatives.
- [x] P5-IDENTITY Give reusable encounters several approaches and meaningful failures. Activate authorized capabilities, knowledge checks and both sides of each trait. Verify effects in the engine and update the sheet together.
- [x] P5-TACTICS Carry exploration facts into responsive enemies and hazards. Verify committed forecasts and manual control.
- [x] P5-LOOT Resolve bounded equipment instances once. Verify comparisons, effects and every custody, recovery and loss transition.
- [x] P5-MEMORY Apply private outcomes to later leads, encounters and journals. Verify action-driven escalation and resume.
- [x] Independent comparison with P4 at fcdaa63, 15 starts and five focused outings. Preserve both reports.
- [x] Corrective replay of Force costs, company and gear continuity, settlement, composed cases, alert patrols and readable history. Closure was conditional on these checks. See the [handoff](docs/handoff.md).

## DIST-01 — Distribution and Self-Hosting

- [x] Engineering complete. Verified the Linux client archive, server profiles, private registration and an isolated installation and upgrade using prebuilt images. The [handoff](docs/handoff.md) records evidence and limits.
- [x] The owner tested the Windows and Linux distributions and confirmed both worked as expected.
- [ ] External release work requires owner approval. Confirm licensing and GitHub permissions, verify macOS and Linux ARM64 native builds and both image platforms, publish independently and check the [coordinated archive](docs/development.md#application-versions) using anonymous pulls.

## P6 — Living campaign and RPG depth

- [ ] P6 is unstarted. Existing field specialties, skill gear, death saves, paths, hiring, private referrals, tavern services and expensive gear provide partial foundations. Extend racial capabilities and background opportunities, tools and implements, expertise and saving throws, specialization choices and appropriate retraining. Develop companion identity, temperament and personal opportunities, competing faction interests, lasting local consequences, tavern interactions and sustainable spending. Add reusable situations and consequences through the existing Director. Defer deeper summons and forms for separate evaluation.

## P7 — Community, challenges and history

- [ ] P10-01 (historically P11 → P12 → P6) After P6, assess existing presence, tavern and realm chat, whispers and mute before extending moderation, reporting, visibility and retention. Guilds need separate approval. Prove isolation, revocation, text safety, outage tolerance and uninterrupted input.
- [ ] P12-01 (P7, formerly P13) After P6, plan high-level campaigns and show scoped history and daily seed rankings. Test timing boundaries, privacy and duplicate submissions.

## P8 — Content expansion, hardening and release preparation

- [ ] P13-01 (P8, formerly P14) After P1–P7 integration, expand content and record playtests. Verify accessibility, native packaging, supported platforms, keyboard access, balance, security, performance, deployment, backup restore and release rollback in rehearsal. Close OPS-01 and OPS-02 before release. Track developer portability separately in DX-02.
