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

## P4 · Authorized playable increments

The owner approved checkpoint 2 at c77aa1b and A6, A7 and native Remember Me at 927463b. P4-INFRA remains complete. A8 was approved at 85fb450. A9 direction is accepted. Corrections await final owner approval.

- [ ] Follow up on combined WSS intermittency immediately if reproduced, Windows Credential Manager and unlocked Linux Secret Service, sustained combat balance, browser coverage and play message capacity.

- [x] P4-A0 Owner authorized corrective implementation and grouped approval gates.
- [x] P4-A4 Controlled tavern and versioned data approved at c77aa1b.
- [x] P4-A5 Board, preparation and departure approved at c77aa1b. See [evidence](docs/design/gameplay/README.md#audit-traceability).
- [x] EVAL-01 [Browser evaluation](docs/ratzilla.md) at 6790cce. The owner selected Option C.
- [x] CLIENT-01 Deliver the [shared Rust client](docs/decisions/008-unified-client.md), verify both targets, retire evaluation resources and integrate locally.
- [x] P4-A6 — Dungeon Generation, Exploration and Discovery. Implemented. Approved at 927463b.
- [x] P4-A7 — Release 4 combat corrections implemented with play v11. Approved at 927463b.
- [x] P4-A8 Live character sheet and private inspection approved at 85fb450.
- [ ] Before activating features under content/races, content/backgrounds and content/traits/starting, approve the pending capabilities, knowledge checks and both sides of each trait. Verify effects in the engine and update the sheet together. Specializations remain future progression work.
- [ ] P4-A9 Inventory, equipment and loot implemented for owner gameplay and visual review. See [handoff](docs/handoff.md) for verification limits.
- [ ] Future itemization pass, pending separate authorization. The small pool of 13 discoveries limits replay variety. Review dungeon-family drops, additional alternatives across slots, meaningful rares, class opportunities, equipment tradeoffs, consumables, implement mechanics and reward progression across repeated adventures.
- [ ] P4-A10 Implement and review encounter resolution.
- [ ] P4-A11 Implement and review expedition completion.
- [ ] P4-A12 Implement and review defeat and recovery.
- [ ] P4-A13 Implement and review settlement.
- [ ] P4-A14 Review the integrated cross-client journey and remaining gaps.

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
- [ ] P4-F1 Measure seed and class distributions for basic attacks after resources run out. A Bard fight passed round 13. Verify ordinary and boss pacing, healing, loot and survivability across custom builds.
- [x] P4-B1 Show actual attack probabilities and support one quick tonic before the main action. Check old saves, repeated use, healing caps, RNG and round continuation.
- [ ] P4-B Manual party, reserve, formations, conditions, resources, reactions, targeting, rescue and enemy decisions.
- [ ] P4-C Inventory, equipment, currency, recruitment services, storage, recovery, supplies and journal.
- [ ] P4-D Extend A6 with multi-floor generation, complex dependencies, additional families and branching objectives.
- [ ] P4-E Levels, history, injuries, exhaustion, diseases and ongoing consequences.
- [ ] P4-F Validate content targets, combat pacing, larger seed ranges, both clients and restart guarantees.

### Historical breakdown

[Roadmap](docs/roadmap.md) A–F ordering supersedes old milestone dependencies below. Apply individual criteria to each relevant increment.

- [ ] P4-01 Core d20 rolls, HP, initiative, class resources and save replay implemented. Extend skill assistance, resistance, transparency and probability coverage.
- [ ] LOC-01 (new P5) After P4-01, resolve realm-specific starting locations and persist context. Verify direct selection, real sheet access, existing character placement, restart and shared presets.
- [ ] FUNDS-01 (conditional P6 dependency) After LOC-01 and owner approval of paid hiring, implement the minimum atomic currency operation before enabling that action. Verify insufficient funds and duplicate retry. If hiring requires no payment, defer the currency work to TRADE-01.
- [ ] PARTY-01 (new P6) After LOC-01 and capacity review, persist private generated recruits, recruitment and active/reserve management. Verify duplicate and foreign rejection, solo play and resume. Paid hiring depends on FUNDS-01.
- [ ] P8-02 (P8 → P7, loot P11) After PARTY-01, extend starting possessions into inventory, storage and equipment. Test atomic moves, proficiency, custody and replay. Integrate earned loot with P11-01.
- [ ] TRADE-01 (new P7) After P8-02 deliver currency, merchant and room actions, reusing FUNDS-01 where applicable. Verify balances, insufficient funds and deliberate recovery.
- [ ] P5-02 (P5 → P8) After P4-01, LOC-01 and game master review, extend authoring schemas and registry to objectives, encounters and layouts. Check versioned loading, references, weights, constraints and diagnostics with neutral fixtures.
- [ ] P8-01 (P6 → P8) Extend A6 construction to advanced authored and procedural layouts after P5-02. Validate reachability, objective alternatives, bounded retries and reproducibility over seeds.
- [ ] BOARD-01 (new P8) After P8-01 and preparation rules, present private opportunities and barkeep information. Verify persistent choices, event refresh, acceptance and preparation with both clients.
- [ ] P5-01 (P6–P7 → P8) After BOARD-01 and P3, persist both layout sources and authoritative start. Race entries, enforce one active run, resume and replay. Extend verification to terminal history and duplicate outcome protection under P11-01.
- [ ] P6-01 (P7–P8 → P9) After P5-01 and P8-02, explore and interact through parsed commands, including inventory. Verify invalid targets, aliases, completion, contextual help, actions, journal and interruption.
- [ ] P11-01a (P11 prerequisite for playable P9) After P5-01 and approved route consequences, verify one durable terminal transaction, safe return, history and deduplication before public departure. If deferred, keep the route private to integration tests.
- [ ] P9-01 (P10 → P8 design and P9 delivery) After P6-01, expand A6 adjudication to branching objectives and party consequences. Exercise failed checks, alternate routes and an authored objective through both clients. Require P11-01a before enabling departure.
- [ ] P7-01 (P9 → P10) After P9-01, resolve turn-based encounters with creatures, effects and class abilities. Replay a fixed transcript, verify party control, resume and measure encounter lengths.
- [ ] P11-01 (P12 → P11) After P11-01a, P9-01 and P7-01 complete rewards, history, recovery, progression, specialization, reputation and permanent Hardcore memorials. Verify retries, terminal races, withdrawal, partial and failed outcomes and slot release.
- [ ] P10-01 (P11 → P12) After LOC-01, P11-01 and moderation review, implement optional location presence, tavern chat and approved realm or guild communication. Prove isolation, revocation, text safety, outage tolerance and uninterrupted input.
- [ ] P12-01 (P13) After P8-01 and P11-01, show scoped history and daily seed rankings. Test timing boundaries, privacy and duplicate submissions.
- [ ] P13-01 (P14) After P1–P13 integration, expand content and record playtests. Verify keyboard access, balance, security, load targets, backup restore and release rollback in rehearsal. Close OPS-01 and OPS-02 before release. Track developer portability separately in DX-02.
