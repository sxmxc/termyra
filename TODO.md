# Backlog

States are [ ] pending, [~] active, [x] verified and [!] blocked. Work top to bottom within each milestone. Keep IDs stable and record blockers with a resume condition. See [roadmap](docs/roadmap.md).

- [x] P0-01 Initialize the workspace. A locked Rust build and a web build after npm ci succeed, the operating guides and handoff exist, and a CI workflow invokes the local checks.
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

- [ ] OPS-01 Before public release, exercise the installed sud client and saved preferences on a separate Windows workstation with Credential Manager available and locked. Verify private CA rejection and trusted restoration on restart. Linux PTYs cannot establish Windows behavior.
- [ ] OPS-02 Before public release, verify external DNS, ACME renewal, any upstream proxy and actual STARTTLS relay delivery and redemption in a controlled deployment. Requires a domain, ingress and operator-managed mail credentials. Check rate limits with actual forwarded client addresses and audit service exposure from a separate network.
- [ ] TEST-01 The Linux service suite uses the standard host Mailpit and database port defaults. Parameterize the remaining test fixtures before running parallel host suites on alternate ports. Verify two isolated runs without shared messages or database access. The deployment suite already selects ephemeral ports.

## P3–P14 · Stable IDs retained across roadmap moves

- [ ] P3-01 (P3) After P2 and agreement on classes and character naming, create, list, manage and select characters with explicit class and realm-unique names. Verify ownership, concurrent slot limits, realm isolation and one active gameplay connection per character with stale mutations rejected.
- [ ] P4-01 (P4) After mechanics review, implement headless attributes, dice and check resolution. Verify bounds, modifiers, invalid syntax, overflow prevention and deterministic RNG continuation.
- [ ] P5-02 (P5) After P4, deliver authoring schemas, versioned loading, registry and diagnostics. Validate references, weights and constraints with neutral fixtures.
- [ ] P8-01 (P6) After P5-02, construct authored and procedural layouts through common operations. Validate reachability and objective solvability across a seed corpus. Reproduce identical layouts.
- [ ] P5-01 (P6–P7) After P8-01 and P3, persist both layout sources. Verify one active run, legal transitions, resume, replay, terminal history and duplicate outcome protection. Exercise an authored objective via P7 commands.
- [ ] P6-01 (P7–P8) After P6 persistence, explore and interact through parsed commands. Reject invalid targets and offer contextual actions, aliases and help. Extend to inventory in P8.
- [ ] P8-02 (P8) After exploration, complete inventory, equipment and loot. Verify atomic transfers and replay.
- [ ] P7-01 (P9) After P8, resolve turn-based encounters with creatures, effects and selected class abilities. Replay a fixed transcript.
- [ ] P9-01 (P10) After P9, resolve game master objectives and authored consequences with alternate routes for failed checks.
- [ ] P10-01 (P11) After P3 and moderation review, implement realm-local guild and tavern messaging. Prove social events cannot mutate adventures or interrupt input.
- [ ] P11-01 (P12) After P5-01 and P7-01, apply progression and rewards once. Verify Normal recovery and Hardcore memorial archival with slot release.
- [ ] P12-01 (P13) After P8-01 and P11-01, show scoped history and daily seed rankings. Test boundaries and duplicate submissions.
- [ ] P13-01 (P14) After P1–P13 integration, record playtest findings and verify keyboard access, balance, security, agreed load targets, backup restore and release rollback in a rehearsal.
