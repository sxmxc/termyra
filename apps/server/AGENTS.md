# Realm server

Read [security and persistence](../../docs/src/content/docs/development/security.md) before changing handlers, startup, SQL or tracing. See [runtime limits](../../docs/src/content/docs/development/architecture.md) for the current contract.

## Startup and storage

- Keep router composition separate from session transitions and database operations. Test configuration rejection without starting a listener or database.

- Keep parsing and validation in Realm::parse. Check both example configurations and reject unknown fields, unsupported versions and invalid labels. A new option must have a real consumer.
- Startup validates configuration and runs the current embedded schema. Reject incompatible development histories with targeted reset guidance. The migrate argument exits before registration or serving. Keep build.rs watching the migration directory. Test the actual startup path for binding changes.
- Preserve the transactional insert and locked comparison in Realm::register. A concurrent startup must never overwrite the winning ruleset. Scope all queries, joins and uniqueness checks to the configured realm.
- Keep global authentication and realm authorization distinct. No v1 message establishes identity. Do not accept a client-supplied owner, realm grant or ruleset.

## HTTP and socket lifecycle

- Preserve cheap liveness and bounded database readiness. Check non-success responses as well as positive probes. A healthy HTTP listener can have an unavailable database.
- Reject disallowed or multiple origins before upgrading. Maintain explicit admission limits and keep the semaphore permit through the entire socket lifetime. Releasing it when the HTTP response returns breaks the cap.
- Keep diagnostic v1 hello and incompatibility separate from admitted sessions. Require a valid grant, lease and control epoch for private play. Validate revisions and deduplicate accepted commands. Reject malformed, oversized, repeated and out-of-order messages. Bound reads, writes and closing. Distinguish control frames from application commands.
- Give spawned work a tracked owner. Cancel outstanding work on disconnect or shutdown, preserve transactional outcomes and release permits on timeout and error. Do not hold a blocking lock across an await. Test shutdown with an active socket before claiming graceful draining.
- Use structured tracing with safe operation and correlation fields. Keep identifiers out of metric labels. Exclude raw requests, secrets and database URLs. Distinguish expected disconnects from operational failures.

## Verify from the root

Run `cargo test --locked -p termyra-server closed_configuration` without a database or `node scripts/check.mjs --integration server` with the [test database prerequisites](../../docs/src/content/docs/development/testing.md). Use an isolated launcher for startup, probe and live-client changes. Check both clients after handshake changes. Test timeouts, resource release and rejection paths affected by the change.

Keep social membership tied to the admitted owner, selected epoch and realm. Derive Tavern access from authorized home state, independently of display labels. Keep message bodies out of logs. Verify routing, replacement and departure using `cargo test -p termyra-server social` and the three-account journey.

Project only the speakers, lines and available choices in the current exchange. Register compatible script additions and repin saved references in the same transaction. Check interrupted dialogue and duplicate grants against disposable PostgreSQL.
