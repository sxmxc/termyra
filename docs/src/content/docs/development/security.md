---
title: Security and persistence
---

Start by identifying which service owns the data and who can change it. [Follow a session](/termyra/development/architecture/#follow-a-session) to see where authority changes hands. Use this checklist when changing listeners, credentials, storage or logs.

## Service and client boundaries

| Boundary | Review and evidence |
| --- | --- |
| Startup | Use private listeners and isolated secrets under [ADR 004](https://github.com/sxmxc/termyra/blob/main/docs/decisions/004-environment-independence.md). Verify disposable ownership before automated migrations or tests. Reject inherited database targets. Reject unknown configuration and ruleset drift. Verify a failed registration preserves the existing row. |
| WebSocket upgrade | Test allowed, disallowed and duplicate Origin headers. Native clients can omit Origin, so it cannot prove identity. Check capacity exhaustion and release after failed negotiation. Review HTTP probes separately from socket admission. |
| Messages | Bound byte length before expensive parsing where possible. Validate type, version, fields and legal session state. Bound command length and rate when adding commands. Check malformed, oversized, repeated and late input. |
| Output | Use structured errors with actionable public wording. Never reveal SQL, stack traces or credentials. Reject control sequences before terminal output and use text nodes in the browser. Verify errors and tracing with synthetic sensitive values. |

Keep secrets out of tracked fixtures, process arguments, screenshots and test logs. Use .env.example for names only. If a secret leaks, stop propagation, report the affected location without reproducing the value and arrange revocation or rotation. Preserve evidence without publishing it.

## Schema changes

Keep [account migrations](https://github.com/sxmxc/termyra/tree/main/apps/accounts/migrations) separate from [realm migrations](https://github.com/sxmxc/termyra/tree/main/migrations). A table change and a change to [saved game compatibility](/termyra/development/architecture/#save-and-catalogue-compatibility) need separate review.

1. Add an ordered migration. Never rewrite an applied file to evade checksum validation. Consider current readers and writers, locks, backfill cost and a recovery path before changing constraints.
2. Test a fresh database and a populated current database. Apply migrations again and verify data, constraints and application startup. Exercise conflicting IDs and unsupported rule versions. Preserve developer volumes.
3. Bind SQL values. Use keys, foreign keys, unique and check constraints for invariants. Keep realm identifiers in realm-local references and queries. A character ID alone cannot authorize access.
4. For incompatible changes document sequencing, backup and restore verification before rollout. Do not silently drop data on migration or configuration failure.

## Before adding credentials

Define the TLS boundary, trusted origins and session storage for each client. Use a maintained password-hashing library with per-password salts and reviewed cost parameters. Bound expensive work off networking workers. Never store plaintext passwords. Throttle abuse and avoid account enumeration. Define issuance, rotation, expiry, logout, revocation and reconnect behavior. Keep tokens out of URLs and logs.

Authenticate before realm selection. Validate intended realm, account and grant lifetime on entry. Verify ownership again on protected operations. Test wrong-owner, wrong-realm, expired, revoked and replayed grants independently of client navigation.

## Durable gameplay

Derive the authorized realm, character and adventure from trusted state. Reject stale or illegal transitions. Use a transaction with locking or a checked revision to serialize writes. Scope deduplication to the authorized operation and reject reuse with different input. Atomically record the result, RNG state, history, progression, rewards and any death or slot change that applies.

Test two simultaneous resolutions, disconnect after commit before reply, and a failure midway through the transaction. Verify one durable outcome, safe retry and no partial rewards. A transport acknowledgment alone proves none of these.

Run the relevant [isolated tests](/termyra/development/testing/#secure-stack-and-test-ownership) on disposable databases. Check the committed state after a restart, including the next random draw and the number of settlement receipts.
