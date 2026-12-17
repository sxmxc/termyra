# Backlog

States are [ ] pending, [~] active, [x] verified and [!] blocked. Work top to bottom within each milestone. See [roadmap](docs/roadmap.md).

- [x] P0-01 Initialize the workspace. Locked Rust and web builds succeed, the operating guides and handoff exist, and a CI workflow invokes the local checks.
- [x] P0-02 Establish storage. Compose becomes healthy, migrations apply on clean and initialized PostgreSQL, and configuration rejects unknown keys, rules and conflicting realm bindings.
- [x] P1-01 After P0, expose probes and versioned WebSockets. Verify readiness failures, serialized messages, origin rejection, mismatch, malformed and repeated hello, and generated type consistency.
- [x] P1-02 After P1-01, connect both clients. Show genuine realm data and version, disconnect, reconnect and report unavailable servers. Verify with a terminal and browser.
- [ ] P1-03 After P1-02, automate client lifecycle regression checks. Exercise both real clients against a disposable server in CI, including rejected versions, interrupted connections, retries, resize, focus and a clean close. Keep test-only fixtures out of shipped programs.
- [ ] P1-04 After P1-01, harden transport. Make listen address, allowed origins and client endpoints configurable with safe defaults. Demonstrate two simultaneous isolated realm servers. Test saturation, idle handling, graceful shutdown and bounded probe load. Record baseline latency.
- [ ] P2-01 After P1-03, settle account identifier and recovery policy. Document threat model, TLS boundary, credential handling and session revocation before collecting passwords.
- [ ] P2-02 After P2-01 and P1-04, add registration and login on both clients with established password hashing. Test duplicate registration, invalid login, throttling, logout and secret redaction.
- [ ] P2-03 After P2-02, expose the realm directory and realm authorization. Reject unauthenticated, expired, replayed and wrong-realm access.
- [ ] P3-01 After P2, create, list, manage and select characters with explicit class and validated names. Test ownership, concurrent slot limits and realm isolation.
- [ ] P4-01 Create headless dice and check resolution after mechanics review. Verify bounds, modifiers, invalid syntax, overflow prevention and deterministic RNG continuation.
- [ ] P5-01 After P3–P4, run an authored objective via parsed commands. Verify legal transitions, resume, replay, terminal history, one active run and duplicate outcome protection.
- [ ] P6-01 After P5, explore rooms and manipulate inventory. Reject invalid targets and offer contextual actions, aliases and help.
- [ ] P7-01 After P6, resolve turn-based encounters with selected class abilities. Replay a fixed transcript.
- [ ] P8-01 After P7, generate reproducible seeded adventures and validate reachability across a seed corpus.
- [ ] P9-01 After P8, produce authored consequences with alternate routes for failed checks.
- [ ] P10-01 After P2–P3, implement moderated realm-local guild and tavern messaging. Prove social events cannot mutate adventures or interrupt input.
- [ ] P11-01 After P5 and P7, apply progression and rewards once. Verify Normal recovery and Hardcore memorial archival with slot release.
- [ ] P12-01 After P8 and P11, show scoped history and daily seed rankings. Test boundaries and duplicate submissions.
- [ ] P13-01 After integrated play, verify balance, accessibility, security, load targets, backup restore and release rollback.
