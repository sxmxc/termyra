# Current runtime

One Tokio/Axum process serves a single configured realm over loopback HTTP. PostgreSQL 18 runs in Compose with a named volume. SQLx applies embedded migrations. Normal startup then registers the realm in a separate transaction. Migration-only startup exits before registration. Conflicting IDs are checked against the locked row. An incompatible version requires an explicit migration. The initial table stores only the ID and versioned ruleset key. Titles and slot limits are startup settings.

GET /health returns 200 while serving. GET /ready checks the matching database row within two seconds and returns 200 or 503. JSON tracing records startup metadata and protocol negotiation. These probes do not authenticate users. Caddy provides optional HTTPS and WSS for the isolated stack.

## Connection lifecycle

Ratatui/Crossterm and the Vite browser app default to ws://127.0.0.1:8080/ws. Configure independent IPv4 loopback endpoints and explicit local origins as described in [README](../../README.md#environment-variables). By default the server accepts an absent Origin for native clients or exactly one HTTP origin at localhost or 127.0.0.1 on port 5173. Origin filtering cannot establish identity. After the origin check, the server admits at most 32 upgrade attempts per one-second global window and holds at most 64 socket permits. Health is static. Readiness admits four simultaneous database checks and returns 503 on saturation. Frames and messages are capped at 4096 bytes. The first receive has a five-second deadline. After welcome, the server waits up to five minutes for one more application message or closure. Ping and pong preserve the deadline. Writes have five-second deadlines. Ctrl+C signals upgraded sessions, allows one second for close writes and bounds HTTP and socket draining together at four seconds. No further application messages are accepted. Clients time out after six seconds and allow manual retries.

The Rust protocol crate defines the JSON contract. The client sends `{"type":"hello","version":1}`. A compatible server sends a welcome with version, title, realm and ruleset. A mismatch yields incompatible with the server version and a close. Malformed input and repeated hellos terminate the session. Clients validate messages before rendering. The browser handles page exit and the native client restores terminal state on normal exit.

## Account foundations

The independent [accounts library](../../crates/accounts/) validates identifiers, inserts inside a caller-owned transaction and looks up identity by username or email. PostgreSQL generates unique lowercase keys under C for ASCII usernames and pg_unicode_fast for the complete email. Lookup uses matching collations. Original strings remain intact. The separate account migration runs in disposable SQLx databases during tests. Realm startup never applies it.

The library sends verification and reset messages via configurable asynchronous SMTP with a ten-second total deadline. Compose provides loopback Mailpit. The independent Axum service in apps/accounts serves the [account API](../api/openapi.json) on loopback behind Caddy. It accepts a single configured HTTPS origin or native requests without Origin, rejects query strings, caps requests at 32 concurrent handlers and sets a 15 second deadline. Caddy serves static assets and proxies the two diagnostic WSS paths, stripping cookies and Authorization. [ADR 003](../decisions/003-accounts.md) specifies protected transport, independent databases, session and realm authorization. The diagnostic scripts share the bootstrap registry. The isolated launchers use separate roles and databases.

## Future boundaries

[ADR 002](../decisions/002-content.md) defines one construction and validation path for both layout sources.

The future headless Rust engine takes validated commands and returns state and structured domain events. Persist initial state, seed, RNG algorithm and state, engine/content/ruleset versions and ordered commands for reproducibility. Isolate presentation randomness. Save on suspension and resume without time simulation. Serialize mutations and atomically commit final history, rewards and death with deduplication before acknowledgment. Future deployments may split account and realm roles.

## Registration

[OpenAPI](../api/openapi.json) owns closed account request shapes. Run `node scripts/lib/account-types.mjs` after changes. CI checks generated Rust and TypeScript. Both clients use server validation. POSTs have a 4096 byte limit. Caddy replaces the forwarded source address on untrusted connections. One process limits each source to 30 POSTs per minute, each email to five registrations and ten pending checks, and authenticated resends to three. Fixed windows reset at restart. Use one account instance on the trusted proxy host.

Registration accepts 15–128 Unicode scalar values without controls. Four blocking workers at most perform salted Argon2id hashing or comparison, including dummy comparisons for missing addresses. One transaction inserts identity, password hash and the SHA-256 digest of a 128-bit random verification code. SMTP runs after commit. On uncertain delivery, use password-protected resend. Only the latest code is valid for 30 minutes. Conditional updates consume it once. Verification grants no session. Legacy identity rows without credentials cannot authenticate.

## Password recovery

The service queues up to 32 requests in memory before looking up recipients. Known and unknown addresses receive the same public response. A worker issues fresh 15-minute codes for eligible accounts and sends them through SMTP. Only the newest digest survives. An interrupted queue or SMTP failure can require another request. Reset checks the digest and expiry, replaces the password hash, clears the digest and revokes all sessions in one transaction.

## Sessions

Login accepts either identifier. Wrong credentials and suspended accounts receive 401. Correct credentials on an unverified account receive 403. Login locks the verified credential and rechecks the hash before issuing a random 128-bit session. The account store retains its digest and timestamps. The browser receives a Secure, HttpOnly, SameSite Strict host cookie. Native keeps that cookie in memory. Session checks enforce suspension, a 30-minute idle window and 12-hour absolute expiry. Login cleans expired sessions and caps active sessions at 32 per account. Logout deletes the current session. Logout everywhere revokes all sessions atomically. Both require a custom request header alongside same-origin restrictions. Optional remembering uses a second random credential in a persistent HttpOnly cookie or OS keyring. Refresh rotates both credentials under a row lock and records spent digests until session deletion. Replay revokes the replacement. The original 30-day deadline never moves. Expired access is never renewed by a gameplay command.

[ADR 004](../decisions/004-environment-independence.md) governs deployment portability and environment independence.
