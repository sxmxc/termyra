# Current runtime

One Tokio/Axum process serves a single configured realm behind a private TLS listener. PostgreSQL 18 runs in Compose with a named volume. SQLx applies embedded migrations. Normal startup then registers the realm in a separate transaction. Migration-only startup exits before registration. Conflicting IDs are checked against the locked row. An incompatible version requires an explicit migration. The initial table stores only the ID and versioned ruleset key. Titles and slot limits are startup settings.

GET /health returns 200 while serving. GET /ready checks the matching database row within two seconds and returns 200 or 503. JSON tracing records startup metadata and protocol negotiation. These probes do not authenticate users. Caddy provides optional HTTPS and WSS for the isolated stack.

## Diagnostic connection lifecycle

The v1 diagnostic client is limited to loopback test listeners. The isolated lifecycle harness bridges v1 to the real realm over verified TLS. A diagnostic hello grants no account or character access.

The Rust protocol crate defines the JSON contract. The client sends `{"type":"hello","version":1}`. A compatible server sends a welcome with version, title, realm and ruleset. A mismatch yields incompatible with the server version and a close. Malformed input and repeated hellos terminate the session. Clients validate messages before rendering. The browser handles page exit and the native client restores terminal state on normal exit.

## Account foundations

The independent [accounts library](../../crates/accounts/) validates identifiers, inserts inside a caller-owned transaction and looks up identity by username or email. PostgreSQL generates unique lowercase keys under C for ASCII usernames and pg_unicode_fast for the complete email. Lookup uses matching collations. Original strings remain intact. The separate account migration runs in disposable SQLx databases during tests. Realm startup never applies it.

The library sends verification and reset messages via configurable asynchronous SMTP with a ten-second total deadline. The development overlay provides Mailpit on the trusted bridge and publishes its development ports on host loopback. The independent Axum service in apps/accounts serves the [account API](../api/openapi.json) privately behind Caddy. It accepts a single configured HTTPS origin or native requests without Origin, rejects query strings, caps requests at 32 concurrent handlers and sets a 15 second deadline. Caddy proxies static assets and proxies the configured WSS paths, stripping cookies and Authorization. [ADR 003](../decisions/003-accounts.md) specifies protected transport, independent databases, session and realm authorization. The diagnostic scripts share the bootstrap registry. The isolated launchers use separate roles and databases.

## Deployment and authorized entry

Optional Caddy proxies web:8080, /api/v1/* to accounts:8090 and exact /realms/SLUG/ws upgrades to realm-SLUG:8080/ws. Each upstream uses TLS with private trust and verified service DNS names. The proxy removes account cookies and authorization from realm and static requests. See [ingress operations](../deployment.md#operator-managed-ingress).

The core Compose project owns PostgreSQL, accounts and web. Development and ingress overlays independently add Mailpit, loopback database access and Caddy. Provisioning deploys each realm as an independent project on the private bridge. Applications receive a dedicated restricted login and verify the PostgreSQL server certificate. The issuer key is outside all runtime mounts.

Accounts serves authenticated six-entry pages ordered by ID from the registry. Both clients combine pages, order by display name and retain selection by stable ID. The private registration API authorizes a realm by its enrolled client certificate fingerprint, immutable binding and instance lease. Registration lasts 60 seconds, with heartbeats every ten seconds and stale status at 30 seconds. A delayed heartbeat cannot replace the current owner. New admissions require a ready, enabled realm with capacity. The server exchanges a short-lived, one-use ticket over mutual TLS, supplying its instance ID. A conditional SQL update binds the account and rotates the grant digest. See [ADR 007](../decisions/007-realm-provisioning.md).

Leases last at most 30 seconds, bounded by instance expiry, session idle and absolute expiry. Renewal starts ten seconds before expiry. Logout, reset and suspension block redemption and renewal. An active socket can therefore survive revocation for the balance of one lease. Outage or lost renewal closes the session. Disconnection discards the in-memory lease and a new selection gets a new ticket. After Entered the client may send [versioned character requests](../../crates/protocol/src/roster.rs). Each nonzero request number correlates a reply on the same socket. The server accepts up to 16 commands per second per connection. An extra request receives rate_limited, continued excess closes the socket. Reads and writes share a five-second deadline capped by lease expiry. Unknown shapes close the connection. Unsupported versions and invalid cursors receive typed errors. After transport loss, reauthorize before retrying a read.

The list command takes an archive flag and an empty initial cursor or the last visible decimal character key. A repeatable-read snapshot supplies active slot usage and up to eight entries within 4096 bytes. Missing legacy labels or levels remain absent. No owner or realm is accepted from the client. Deploy servers first. Older v2 clients remain compatible because no extra frames are unsolicited. Older realms close on a list request. Diagnostic v1 is unchanged.

## Character storage and content

Native and container startup load the same [source tree](../../content/README.md) from the working directory. After registration, game-content checks the manifest, discovers sources, decodes closed types and validates IDs, references, combinations, text and limits. It publishes immutable, deterministically ordered definitions. The engine resolves recommendations and reviews drafts without file access. Data from client protocols must be mapped to domain commands independently.

The storage library accepts a trusted realm and account. A transaction takes a realm/account advisory lock before receipt lookup and slot counting. A partial unique index arbitrates case-insensitive names across owners. A new claim releases expired reservations or a same-owner Hardcore reservation in that transaction. Expired deletions remain historical rows with no right to restore. Terminal rows, ownership, original snapshots and release references are protected by a trigger. Companies and item instances remain attached to the immutable founder even after archival.

Creation stores the exact release digest, snapshot, company, owned items and history receipt atomically. Receipt keys are scoped to realm and account. Matching retries return the original ID. Changed input is rejected. Last committed character entry wins. Each authorized gameplay transaction must lock the current epoch. Replacement, lifecycle changes and matching disconnect invalidate older capabilities. Read operations filter by the same realm and owner. Active and archive pages use an immutable ID cursor. They resolve race and class names from the pinned release in the same bounded query. Legacy releases without labels yield absent names. Internal IDs remain separate. Inspection separates original grants from current owned items. Suggestions check a race pool in draw order against held names and do not reserve them. Storage tests cover the invariants independently of the authenticated socket. Only trusted adventure resolution may finalize Hardcore death.

Character selection creates a server-held session. Listing releases it conditionally. Closing the socket drops the capability. Lease renewal checks replacement, and every future gameplay transaction must independently lock the capability. Inspection alone leaves control unchanged. A lifecycle review binds the owner, character, action and session epoch to one opaque confirmation on that connection. The next non-confirmation command cancels it. Repeating a successful confirmation returns its durable receipt, including after subsequent lifecycle changes. Reconnect and inspect the roster after a lost acknowledgment.

## Character creation

The admitted socket holds at most one uncommitted build and one pending confirmation. Both disappear on disconnect. [Choice pages and previews](../../crates/protocol/src/creation.rs) use indices local to the immutable catalog on that socket. Clients keep identity input editable and never persist confirmation tokens. Quick and Custom both require an explicit race and class. The server recommends a build and resolves every edit before replacing it. Character protocol v3 adds slot-aware explore requests, structured choice context, training sources, trait trade-offs, item groups, roster summaries and pinned profiles. Admission stays at v2. Deploy realms first. Version 2 character requests retain their earlier shapes. With v3, changing race, class or background keeps compatible choices. Listing clears the draft. Features without implemented mechanics remain descriptive. Legacy or oversized profiles fall back to the bounded basic inspection fields.

Review validates the complete identity and build. The server retains the exact reviewed draft for confirmation, using a fresh UUID as the receipt key. Confirm revalidates and writes through the same store. Only retry that token on its original socket. On transport loss check the roster before starting another creation. A reply that cannot fit the wire budget is rejected. Current content is checked against the budget by the server suite.

## Private solo play

After v2 admission and v3 selection the corrected clients use play v6. Deploy matching realm and clients together after migration review. Unsupported play versions receive an incompatible response when decodable. An unknown command shape can close the socket. A null action and revision read the current state. First controlled entry under lock creates the private board from saved grants, the pinned release and a server seed. Roster inspection has no such effect.

The [home and board](../design/gameplay/README.md) use typed services, rest terms and visible contract facts. Navigation stays local. A departure carries the persistent company-scoped opportunity ID and revision. The release specifies tier order and count within the projection budget. Returning from a resolved run replaces opportunities. Play v6 adds visited coordinates relative to the hero and a structured single-enemy battle projection. Unknown exits come from legal moves. Narrative, choice descriptions and log lines are display text.

Save v2 separates the board from location and expedition context. A v1 reader preserves saved offers in order, active dungeon state, combat, release digest and RNG. Conversion remains in memory until a successful mutation. History retains its original v1 snapshots and commands. Do not use a v1-only writer after v2 writes begin. Rehearse restore of the complete pre-upgrade database before rollout. No automatic release upgrade occurs at home.

Each action names the selected character and prior decimal revision. The realm checks the account lease, locks the current epoch, resolves against the pinned play release and commits state, events, history and any lifecycle change before reply. An identical retry of the last accepted decision returns the current view. Conflicting or older decisions fail. After interruption reselect to read current state. Terminal Hardcore death closes control and remains visible in archives.

Migration 0004 adds release, current state and history tables. Keep the three together in realm backups. The history stores initial and departure snapshots plus ordered commands and results. [ADR 002](../decisions/002-content.md) governs construction and [ADR 006](../decisions/006-location-and-time.md) governs context and time. The engine owns combat and the adventure module orchestrates it. Only visible facts and actions leave the realm.

## Registration

[OpenAPI](../api/openapi.json) owns closed account request shapes. Run `node scripts/lib/account-types.mjs` after changes. CI checks generated Rust account requests. Both clients use server validation. POSTs have a 4096 byte limit. Caddy replaces the forwarded source address on untrusted connections. One process limits each source to 30 POSTs per minute, each email to five registrations and ten pending checks, and authenticated resends to three. Fixed windows reset at restart. Use one account instance on the trusted proxy host.

Registration accepts 15–128 Unicode scalar values without controls. Four blocking workers at most perform salted Argon2id hashing or comparison, including dummy comparisons for missing addresses. One transaction inserts identity, password hash and the SHA-256 digest of a 128-bit random verification code. SMTP runs after commit. On uncertain delivery, use password-protected resend. Only the latest code is valid for 30 minutes. Conditional updates consume it once. Verification grants no session. Legacy identity rows without credentials cannot authenticate.

## Password recovery

The service queues up to 32 requests in memory before looking up recipients. Known and unknown addresses receive the same public response. A worker issues fresh 15-minute codes for eligible accounts and sends them through SMTP. Only the newest digest survives. An interrupted queue or SMTP failure can require another request. Reset checks the digest and expiry, replaces the password hash, clears the digest and revokes all sessions in one transaction.

## Sessions

Login accepts either identifier. Wrong credentials and suspended accounts receive 401. Correct credentials on an unverified account receive 403. Login locks the verified credential and rechecks the hash before issuing a random 128-bit session. The account store retains its digest and timestamps. The browser receives a Secure, HttpOnly, SameSite Strict host cookie. Native keeps that cookie in memory. Session checks enforce suspension, a 30-minute idle window and 12-hour absolute expiry. Login cleans expired sessions and caps active sessions at 32 per account. Logout deletes the current session. Logout everywhere revokes all sessions atomically. Both require a custom request header alongside same-origin restrictions. Optional remembering uses a second random credential in a persistent HttpOnly cookie or OS keyring. Refresh rotates both credentials under a row lock and records spent digests until session deletion. Replay revokes the replacement. The original 30-day deadline never moves. Expired access is never renewed by a gameplay command.

[ADR 004](../decisions/004-environment-independence.md) governs deployment portability and environment independence.

## Configuration ownership

Operators set the public origin, published interfaces, TLS issuer, relay and credentials in one .env. The base stack uses STARTTLS. The explicit development overlay substitutes Mailpit and loopback port publication. Internal listener addresses, service DNS, upstream mappings and probes belong to deployment configuration. Public branding includes the title and optional X-Game-Abbr header. The protected directory response adds X-Account-Username alongside the unchanged realm array. Derive it from the authenticated session in the same update. Older clients ignore both headers. New clients can omit the username when an older service supplies none. No email address or display name is sent to a realm through this mechanism. The compiled browser receives no environment map.

A realm has a stable ID, unique routing slug, display name, service DNS identity, versioned ruleset, slot count, capacity and optional public URL. The source examples seed the first migration. The provisioner owns enrollment and the account database owns the durable directory and process leases. Rulesets are independent of deployment identity.

## Shared player application

[ADR 008](../decisions/008-unified-client.md) describes the shared Ratatui application. Both builds use crates/protocol directly. The [native adapter](../../apps/cli/src/accounts/native.rs) manages terminal I/O and native sessions. The [browser adapter](../../apps/cli/src/accounts/web.rs) binds the same form, directory and roster to Ratzilla. [Browser integration](../../apps/web/public/platform.js) handles native input, fetch, WebSockets, resize and teardown. The web service serves a static shell and content-addressed modules at the normal public origin.

## Realm social events

[Social v1](../../crates/protocol/src/social.rs) shares the admitted socket with play v6. Each realm owns a process-local directory keyed by controlled character. The server reads public name, class and level from the owner-scoped inspection. A successful play response enrolls the character, changes its location or removes a memorial. The directory counts distinct controlled characters. Account directory capacity still counts admitted connections. Socket release, epoch replacement and lease loss remove membership.

Clients send `social_version`, nonzero `request`, `channel` and `body`. Tavern delivery requires the same current home. Realm broadcasts reach controlled characters. Whisper addresses one character in the same directory. The server stamps the sender and UTC minute. Presence snapshots use chunks of at most 12 players, beginning with `first`. Each inbox holds 32 events. Slow broadcast consumers can miss messages. A full or unavailable whisper inbox produces a correlated failure. An echo confirms enqueue only. Nonblank text is limited to 320 UTF-8 bytes without controls. The per-socket window allows three messages per second. No replay, durable chat or body logging. Mute filters locally.

Both adapters separate events from pending replies. The browser queues at most 128 events during an asynchronous operation. Native reads interleaved events during command exchange. A fresh selection clears conversations. Social operations never call the game engine.

### Roster readiness

List v7 extends the character summary with the saved HP, armor, resource pool and expedition flag. The bounded page reads the owner and realm scoped play state and its pinned class release in the same read-only snapshot. Missing saves and archived rows omit readiness. No inspection takes control or advances time. Class exploration also supports v7 to show the release ability, cost and effect. The server sizes pages after enrichment. Strict v3 readers receive neither extension. The client retries these reads once with v3 on a correlated incompatible response. Other editor operations remain v3 and play remains v6.
