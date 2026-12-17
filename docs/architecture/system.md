# Current runtime

One Tokio/Axum process serves a single configured realm behind a private HTTP listener. PostgreSQL 18 runs in Compose with a named volume. SQLx applies embedded migrations. Normal startup then registers the realm in a separate transaction. Migration-only startup exits before registration. Conflicting IDs are checked against the locked row. An incompatible version requires an explicit migration. The initial table stores only the ID and versioned ruleset key. Titles and slot limits are startup settings.

GET /health returns 200 while serving. GET /ready checks the matching database row within two seconds and returns 200 or 503. JSON tracing records startup metadata and protocol negotiation. These probes do not authenticate users. Caddy provides optional HTTPS and WSS for the isolated stack.

## Diagnostic connection lifecycle

With SERVER_ADDR=127.0.0.1:8080 the terminal uses the same diagnostic socket as Vite development. Configure independent IPv4 loopback endpoints and explicit local origins as described in [README](../../README.md#environment-variables). By default the server accepts an absent Origin for native clients or exactly one HTTP origin at localhost or 127.0.0.1 on port 5173. Origin filtering cannot establish identity. After the origin check, the server admits at most 32 upgrade attempts per one-second global window and holds at most 64 socket permits. Health is static. Readiness admits four simultaneous database checks and returns 503 on saturation. Frames and messages are capped at 4096 bytes. The first receive has a five-second deadline. After welcome, the server waits up to five minutes for one more application message or closure. Ping and pong preserve the deadline. Writes have five-second deadlines. Ctrl+C signals upgraded sessions, allows one second for close writes and bounds HTTP and socket draining together at four seconds. No further application messages are accepted. Clients time out after six seconds and allow manual retries.

The Rust protocol crate defines the JSON contract. The client sends `{"type":"hello","version":1}`. A compatible server sends a welcome with version, title, realm and ruleset. A mismatch yields incompatible with the server version and a close. Malformed input and repeated hellos terminate the session. Clients validate messages before rendering. The browser handles page exit and the native client restores terminal state on normal exit.

## Account foundations

The independent [accounts library](../../crates/accounts/) validates identifiers, inserts inside a caller-owned transaction and looks up identity by username or email. PostgreSQL generates unique lowercase keys under C for ASCII usernames and pg_unicode_fast for the complete email. Lookup uses matching collations. Original strings remain intact. The separate account migration runs in disposable SQLx databases during tests. Realm startup never applies it.

The library sends verification and reset messages via configurable asynchronous SMTP with a ten-second total deadline. The development overlay provides Mailpit on the trusted bridge and publishes its development ports on host loopback. The independent Axum service in apps/accounts serves the [account API](../api/openapi.json) privately behind Caddy. It accepts a single configured HTTPS origin or native requests without Origin, rejects query strings, caps requests at 32 concurrent handlers and sets a 15 second deadline. Caddy proxies static assets and proxies the configured WSS paths, stripping cookies and Authorization. [ADR 003](../decisions/003-accounts.md) specifies protected transport, independent databases, session and realm authorization. The diagnostic scripts share the bootstrap registry. The isolated launchers use separate roles and databases.

## Deployment and authorized entry

Caddy proxies web:8080 (unprivileged Nginx) to serve the compiled browser over HTTPS, forwards /api/v1 to accounts and upgrades /realms/normal/ws and /realms/hardcore/ws to the configured private /ws handlers. It removes account cookies and authorization headers on realm routes. Internal redemption and renewal have no public route. Caddy probes its private /health independently of the web root probe. Accounts exposes /api/v1/health for liveness and /api/v1/ready for database readiness. Neither requires a running realm. Stop and recreate any realm independently.

The base Compose stack publishes only caddy. Each container has a distinct namespace on the project bridge. Caddy uses web:8080, accounts:8090, normal:8080 and hardcore:8080. Each application receives one restricted database login for db:5432. The bootstrap role remains in db. Private HTTP assumes a trusted single-host bridge. Never attach untrusted containers. Use authenticated HTTPS for cross-host service links. See [deployment settings](../../README.md#environment-variables).

Accounts loads the official directory from validated operator JSON. The authenticated response combines configured identity, ruleset and public WSS URL with concurrent readiness checks of each registered ID and ruleset. The browser uses same-origin API requests. The native client takes an explicit or saved HTTPS origin. Both obtain a one-use ticket by authenticated POST and send it only in the first WSS v2 frame. The corresponding realm exchanges it using its own key. One conditional SQL update binds the account and rotates the grant digest. Each renewal rotates it again. No client-supplied account ID is trusted.

Leases last at most 30 seconds, bounded by session idle and absolute expiry. Renewal starts ten seconds before expiry. Logout, reset and suspension block redemption and renewal. An active socket can therefore survive revocation for the balance of one lease. Outage or lost renewal closes the session. Disconnection discards the in-memory lease and a new selection gets a new ticket. The socket does not yet expose character commands.

## Character storage and content

Native and container startup load the same [source tree](../../content/README.md) from the working directory. After registration, game-content checks the manifest, discovers sources, decodes closed types and validates IDs, references, combinations, text and limits. It publishes immutable, deterministically ordered definitions. The engine resolves recommendations and reviews drafts without file access. Data from client protocols must be mapped to domain commands independently.

The storage library accepts a trusted realm and account. A transaction takes a realm/account advisory lock before receipt lookup and slot counting. A partial unique index arbitrates case-insensitive names across owners. A new claim releases expired reservations or a same-owner Hardcore reservation in that transaction. Expired deletions remain historical rows with no right to restore. Terminal rows, ownership, original snapshots and release references are protected by a trigger. Companies and item instances remain attached to the immutable founder even after archival.

Creation stores the exact release digest, snapshot, company, owned items and history receipt atomically. Receipt keys are scoped to realm and account. Matching retries return the original ID. Changed input is rejected. Last committed character entry wins. Each authorized gameplay transaction must lock the current epoch. Replacement, lifecycle changes and matching disconnect invalidate older capabilities. Read operations filter by the same realm and owner. Active and archive pages use an immutable ID cursor. They resolve race and class names from the pinned release in the same bounded query. Legacy releases without labels yield absent names. Internal IDs remain separate. Inspection separates original grants from current owned items. Suggestions check a race pool in draw order against held names and do not reserve them. The storage contract is tested independently of the pending socket integration. Only trusted adventure resolution may finalize Hardcore death.

## Future boundaries

[ADR 002](../decisions/002-content.md) defines one construction and validation path for both layout sources.

The adventure engine will take validated commands and returns state and structured domain events. Persist initial state, seed, RNG algorithm and state, engine/content/ruleset versions and ordered commands for reproducibility. Isolate presentation randomness. Save on suspension and resume without time simulation. Serialize mutations and atomically commit final history, rewards and death with deduplication before acknowledgment.

## Registration

[OpenAPI](../api/openapi.json) owns closed account request shapes. Run `node scripts/lib/account-types.mjs` after changes. CI checks generated Rust and TypeScript. Both clients use server validation. POSTs have a 4096 byte limit. Caddy replaces the forwarded source address on untrusted connections. One process limits each source to 30 POSTs per minute, each email to five registrations and ten pending checks, and authenticated resends to three. Fixed windows reset at restart. Use one account instance on the trusted proxy host.

Registration accepts 15–128 Unicode scalar values without controls. Four blocking workers at most perform salted Argon2id hashing or comparison, including dummy comparisons for missing addresses. One transaction inserts identity, password hash and the SHA-256 digest of a 128-bit random verification code. SMTP runs after commit. On uncertain delivery, use password-protected resend. Only the latest code is valid for 30 minutes. Conditional updates consume it once. Verification grants no session. Legacy identity rows without credentials cannot authenticate.

## Password recovery

The service queues up to 32 requests in memory before looking up recipients. Known and unknown addresses receive the same public response. A worker issues fresh 15-minute codes for eligible accounts and sends them through SMTP. Only the newest digest survives. An interrupted queue or SMTP failure can require another request. Reset checks the digest and expiry, replaces the password hash, clears the digest and revokes all sessions in one transaction.

## Sessions

Login accepts either identifier. Wrong credentials and suspended accounts receive 401. Correct credentials on an unverified account receive 403. Login locks the verified credential and rechecks the hash before issuing a random 128-bit session. The account store retains its digest and timestamps. The browser receives a Secure, HttpOnly, SameSite Strict host cookie. Native keeps that cookie in memory. Session checks enforce suspension, a 30-minute idle window and 12-hour absolute expiry. Login cleans expired sessions and caps active sessions at 32 per account. Logout deletes the current session. Logout everywhere revokes all sessions atomically. Both require a custom request header alongside same-origin restrictions. Optional remembering uses a second random credential in a persistent HttpOnly cookie or OS keyring. Refresh rotates both credentials under a row lock and records spent digests until session deletion. Replay revokes the replacement. The original 30-day deadline never moves. Expired access is never renewed by a gameplay command.

[ADR 004](../decisions/004-environment-independence.md) governs deployment portability and environment independence.

## Configuration ownership

Operators set the public origin, published interfaces, TLS issuer, relay and credentials in one .env. The base stack uses STARTTLS. The explicit development overlay substitutes Mailpit and loopback port publication. Internal listener addresses, service DNS, upstream mappings and probes belong to deployment configuration. Public branding is an independently validated account response. The compiled browser receives no environment map.

The directory maps deployment service names to player-facing labels and paths. Each service's realm file owns its stable ID, ruleset and slot count. Accounts reads that binding and checks live readiness headers before advertising availability. Deployment prefixes identify secret references and private endpoints. The supplied Normal and Hardcore names are examples. Many independently named instances can share each ruleset. Additional services require explicit infrastructure mappings and credentials. The current directory limit is nine entries and 4096 encoded bytes.
