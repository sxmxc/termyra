# P1 · Client connectivity

**Next implementation task** — [P1-03](../TODO.md). Automate both real client lifecycles in CI. Read the [verification procedures](testing/checks.md) and affected scoped guides first. No product decision blocks P1-03.

## Working baseline and evidence

The local server migrates PostgreSQL, binds a realm ID to a versioned ruleset, serves probes and negotiates v1. Both clients offer manual connect, disconnect and retry. No authentication, characters or simulation exist.

- **Documentation refinement.** Reviewed the root and component guides, checked Markdown links, compared README examples and commands with source and scripts, and checked diff whitespace. No application changes or runtime tests.
- **Prior targeted checks.** Rust formatting, protocol, CLI and configuration tests, generated type comparison, web lint, decoder tests and browser build passed.
- **Prior bootstrap evidence.** Linux setup, migration, full check and release build passed. A temporary pseudo-terminal and Chromium harness exercised connection, retry and unavailability. Both probes returned 200 and a conflicting realm binding failed startup. Those runtime checks were not repeated in the documentation review.

## Constraints and decisions

- The smoke harness is outside the repository. CI currently exercises a real server socket with a test peer, CLI helpers and browser decoding. Hosted Actions and Windows remain unverified.
- Use Node 24. This host needed /tmp/sud-tools/bin on PATH during review. That location is temporary. Full SQLx tests need a disposable PostgreSQL instance with database creation rights.
- P1-04 covers fixed loopback endpoints, global admission limits, five-minute expiry, active socket shutdown and probe load. Keep this plaintext service local.
- Before P2 settle account identifiers, recovery and session policy. Naming, class roster, balance and Normal death penalties remain open for later milestones.
