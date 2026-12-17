# P2 · Account foundations

**Next task** is [P2-06](../TODO.md). Establish a dedicated account service with protected transport, separate database configuration and both-client certificate checks before handling credentials. Follow [ADR 003](decisions/003-accounts.md). No product decision currently blocks this step.

## Working functionality and evidence

- Inherited P0 and P1-01/02 include migrations, persistent realm bindings, probes and manual protocol v1 connections. This session completed P1-03/04 with configurable loopback endpoints, bounded readiness, control frames and Ctrl+C draining.
- This session ran the migration command, full Node check and Linux lifecycle harness with Node 24, PostgreSQL 18, Mailpit, Chromium and a pseudo-terminal. Verified unavailable and incompatible servers, cancellation, clean close, retry after process loss, resize, focus, terminal restoration, simultaneous realms and active shutdown. See [checks](testing/checks.md) for baseline and prerequisites. Invalid listen and origin settings failed startup.
- P2-01/04/05 cover approved decisions, SMTP delivery and account identity storage. Checked both synthetic message bodies in Mailpit. SQLx tests exercised fresh and populated migrations, lookup, rollback and concurrent collisions. One global username and private email per account, both case-insensitive and case-preserving. See [requirements](product/requirements.md).
- The accounts library has no network entry point. No registration UI, credentials, verification redemption, recovery, sessions, directory, characters or simulation yet. Both clients still connect only to local diagnostic realms. The handshake grants no access.

## Limitations and decisions

- Hosted Actions, Windows, external SMTP and production TLS remain unverified. This host used /tmp/sud-tools/bin for Node and a local Chromium executable. Follow documented setup elsewhere.
- The bootstrap realm registry still shares one database. Split and verify existing bindings before realm authorization in P2-03. Prevent credentials from entering realm processes. No public plaintext exposure.
- Character naming syntax, class roster, balance, Normal death consequences and moderation await owner decisions. [ADR 002](decisions/002-content.md) records content ownership and shared construction before exploration.
