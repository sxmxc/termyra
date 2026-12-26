---
title: System architecture
description: Follow a player from login through Gateway and Accounts to a turn in a private adventure, a database commit and a reconnect.
---

A player can close the browser in the middle of a fight and finish the turn in a terminal. Accounts establishes who the player is. The selected realm keeps the character, the fight and the exact point at which the engine needs another decision. Either client can display that state.

## Where requests go

In the bundled installation, both clients reach Gateway (Caddy) at the public HTTPS origin. The browser also downloads its application there. Gateway sends each request to the appropriate private service.

```text
Browser or native terminal
          │ HTTPS or secure WebSocket
          ▼
    Gateway (Caddy)
          ├── assets ──► Web (HTML, JS, WASM)
          ├── API ─────► Accounts ──► Accounts database
          ├── WSS ─────► Realm A ───► Realm A database
          └── WSS ─────► Realm B ───► Realm B database

Each realm ── private mutual TLS ──► Accounts
             registration, admission and renewal
```

The databases can share one PostgreSQL server. Each service has a separate login and database. A realm contacts Accounts privately to register and redeem player tickets. It never queries the Accounts database directly. The game engine runs inside each realm process. It has no network or database access.

| Change | Start here |
| --- | --- |
| Login, email or account access | [Accounts and authentication](#account-foundations) |
| Wrong realm shown or admission fails | [Directory and admission](#deployment-and-authorized-entry) |
| Lost progress or duplicate actions | [Private company play](#private-company-play) and [persistence checks](/termyra/development/security/#durable-gameplay) |
| Screen controls or playback | [Shared client development](/termyra/development/client/) |
| Conversations, encounters and rewards | [Content authoring](/termyra/authoring/) and [the engine](#gameplay-engine) |

## Follow a session

1. **Authenticate.** The client sends credentials to Accounts over HTTPS. A successful login establishes a session. Account passwords never go to realms.
2. **Discover realms.** Accounts returns the directory from its registry. An unavailable realm can remain visible while players join another one.
3. **Enter a realm.** The client requests a one-use ticket for that realm and sends it in the first frame on the advertised secure WebSocket. The realm redeems it with Accounts for a renewable authorization called a lease.
4. **Choose a character.** The realm lists only that account’s characters here. Selecting one gives the connection control. Its control number, or epoch, invalidates the previous connection’s authority over the character.
5. **Submit a decision.** For example, the player selects an attack and target. The client sends the action with the character and the revision of the state it displayed.
6. **Resolve the turn.** The realm locks the character, verifies control and revision, and passes a domain command to the engine. The engine checks the target and resources, rolls when required and produces a new state and events.
7. **Commit.** The realm records the action, result, random generator state and any rewards or lifecycle changes in one transaction. It checks that the reply fits the protocol before committing.
8. **Present the result.** The client displays only information the realm disclosed. Playing or skipping the combat animation cannot change the roll.
9. **Resume.** After a lost connection, obtain fresh admission and select the character again. Read the committed state before issuing another command. The adventure took no turns while disconnected.

## Protocols and APIs

The [Accounts OpenAPI document](https://github.com/sxmxc/termyra/blob/main/docs/api/openapi.json) defines the public HTTP contract. Run `node scripts/lib/account-types.mjs` after changing request shapes. Run it with `--check` to verify the generated Rust requests used by both clients.

The [realm protocol](https://github.com/sxmxc/termyra/tree/main/crates/protocol/src) exchanges versioned JSON over WebSockets. A request number matches a reply on that socket. It cannot prevent the same purchase or attack from taking effect twice. For that, the realm checks the revision and recorded command.

| Identity | What it controls |
| --- | --- |
| Application version | Which client, realm server or Accounts build is installed. See [release preparation](/termyra/development/releases/). |
| Protocol version | Whether the two ends understand an operation. Admission, roster, creation, gameplay, inspection and inventory can evolve independently. |
| Catalogue release and digest | Which definitions give saved identities and actions their meaning. See [content compatibility](/termyra/authoring/validation/). |
| Save version | Whether the engine can decode and validate the stored game. |
| Database migration | Which tables, constraints and indexes the service can use. Accounts and each realm apply their own migrations. |

Use `just version` to inspect the contracts of a checkout. A matching application label alone cannot establish compatibility.

The [shared protocol](https://github.com/sxmxc/termyra/blob/main/crates/protocol/src/lib.rs) limits a complete UTF-8 JSON WebSocket message to **8 KiB from client to realm** and **256 KiB from realm to client**. The realm and native client enforce both frame and reassembled message sizes. The browser checks complete messages before dispatch. Senders check serialized bytes, including the envelope. The realm checks a gameplay reply before committing the mutation. Oversized or malformed messages can end the connection. Reopen the character to read authoritative state. HTTP limits are independent.

## Diagnostic connection lifecycle

The v1 diagnostic client is limited to loopback test listeners. The isolated lifecycle harness bridges v1 to the real realm over verified TLS. A diagnostic hello grants no account or character access.

The client sends `{"type":"hello","version":1}`. A compatible server sends a welcome with version, title, realm and ruleset. A mismatch yields incompatible with the server version and a close. Malformed input and repeated hellos terminate the session. Clients validate messages before rendering. The browser handles page exit and the native client restores terminal state on normal exit.

See [diagnostic connections](/termyra/development/testing/#getting-started-with-diagnostic-connections) for the isolated lifecycle harness.

## Account foundations

The [accounts service](https://github.com/sxmxc/termyra/tree/main/apps/accounts) validates identifiers, inserts inside a caller-owned transaction and looks up identity by username or email. PostgreSQL generates unique lowercase keys under C for ASCII usernames and pg_unicode_fast for the complete email. Lookup uses matching collations. Original strings remain intact. The separate account migration runs in disposable SQLx databases during tests. Realm startup never applies it.

Accounts serves the HTTP API privately behind Gateway. It accepts the configured browser origin or native requests without an Origin header, rejects query strings and limits concurrent handlers to 32. The request deadline is 15 seconds. Mail delivery uses asynchronous SMTP with a ten-second deadline. The optional Mailpit service publishes its ports on host loopback. See [account email and registration](/termyra/configuration/#account-email).

### Registration

The [registration policy](/termyra/configuration/#account-email) may allow open registration, require a one-use invitation or block creation. In invitation mode, registration consumes the invitation in the transaction that creates the account.

POSTs have a 4096 byte limit. Caddy replaces the forwarded source address on every request after resolving trusted peers. One process limits each source to 30

A password must contain 15–128 Unicode scalar values without controls. Four blocking workers at most perform salted Argon2id hashing or comparison, including dummy comparisons for missing addresses. One transaction inserts identity, password hash and the SHA-256 digest of a 128-bit random verification code. SMTP runs after commit. On uncertain delivery, use password-protected resend. Only the latest code is valid for 30 minutes. Conditional updates consume it once. Verification grants no session.

### Password recovery

The service queues up to 32 requests in memory before looking up recipients. Known and unknown addresses receive the same public response. A worker issues fresh 15-minute codes for eligible accounts and sends them through SMTP. Only the newest digest survives. An interrupted queue or SMTP failure can require another request. Reset checks the digest and expiry, replaces the password hash, clears the digest and revokes all sessions in one transaction.

### Sessions

Players can log in by username or email. Wrong credentials and suspended accounts receive 401. Correct credentials on an unverified account receive 403. Login locks the verified credential and rechecks the hash before issuing a random 128-bit session. The account store retains its digest and timestamps. The browser receives a Secure, HttpOnly, SameSite Strict host cookie. Native keeps that cookie in memory. Session checks enforce suspension, a 30-minute idle window and 12-hour absolute expiry. Login cleans expired sessions and caps active sessions at 32 per account. Logout deletes the current session. Logout everywhere revokes all sessions atomically. Both require a custom request header alongside same-origin restrictions.

Remember me uses a second random credential in a persistent HttpOnly cookie or [native storage](/termyra/accounts/#remember-me). Refresh rotates both credentials under a row lock and records spent digests until session deletion. Replay revokes the replacement. The original 30-day deadline never moves. Expired access is never renewed by a gameplay command.

## Deployment and authorized entry

Bundled Caddy proxies static requests to `web:8080`, `/api/v1/*` to `accounts:8090` and exact `/realms/SLUG/ws` upgrades to `realm-SLUG:8080/ws`. Each upstream uses TLS with private trust and verified service DNS names. The proxy removes account cookies and authorization from realm and static requests. See [ingress operations](/termyra/networking/#private-service-routing).

The core Compose project owns PostgreSQL, Accounts, web and Gateway (Caddy). The Compose service is `gateway` and its `ca` volume persists at `/data`. Optional overrides independently add Mailpit, loopback database access and HTTP publication. Caddy replaces the forwarded address after applying strict upstream trust. Accounts checks the immediate connection against Gateway service DNS before accepting a single client address for rate limiting. Native development trusts the local host. Provisioning deploys each realm as an independent project on the private bridge. Applications receive a dedicated restricted login and verify the PostgreSQL server certificate. The issuer key is outside all runtime mounts.

Realms report build and content with optional X-Termyra-Contracts on authenticated registration. Accounts migration 0008 stores the contract set with the instance. Directory v2 clients request X-Termyra-Software 1. The UI checks advertised versions for relevant operations. Service validation remains authoritative.

Accounts serves authenticated pages of six entries (four with optional software metadata) ordered by ID from the registry. Both clients combine pages, order by display name and retain selection by stable ID.

The private registration API authorizes a realm by its enrolled client certificate fingerprint, immutable binding and instance lease. Registration lasts 60 seconds, with heartbeats every ten seconds and stale status at 30 seconds. A delayed heartbeat cannot replace the current owner. New admissions require a ready, enabled realm with capacity. The server exchanges a short-lived, one-use ticket over mutual TLS, supplying its instance ID. A conditional SQL update binds the account and rotates the grant digest. See [ADR 007](https://github.com/sxmxc/termyra/blob/main/docs/decisions/007-realm-provisioning.md).

Leases last at most 30 seconds, bounded by instance expiry, session idle and absolute expiry. Renewal normally starts ten seconds before expiry. A final short lease can run to its deadline. New input during that interval allows another renewal attempt. Logout, reset and suspension block redemption and renewal. An active socket can therefore survive revocation for the balance of one lease. Outage or lost renewal closes the session. Disconnection discards the in-memory lease and a new selection gets a new ticket.

At renewal the realm reports the age in milliseconds of the most recent accepted character, gameplay, chat or staff request since the previous exchange. Accounts checks the existing session and grant deadlines before rotating the grant and recording that activity atomically. The report carries no commands or message content. Pings, rejected input, incoming events and unattended renewals leave the idle deadline unchanged. Updating both services enables this behavior. With only one service updated, realm activity still leaves the account idle deadline unchanged.

After `Entered` the client may send [versioned character requests](https://github.com/sxmxc/termyra/blob/main/crates/protocol/src/roster.rs). Each nonzero request number correlates a reply on the same socket. The server accepts up to 16 character requests per second per connection. An extra request receives `rate_limited`. Continued excess closes the socket. Reads and writes share a five-second deadline capped by lease expiry. Unknown shapes close the connection. Unsupported versions and invalid cursors receive typed errors. After transport loss, reauthorize before retrying a read.

## Configuration ownership

Operators set the public origin, published interfaces, TLS issuer, relay and credentials in one .env. SMTP_MODE selects Mailpit (default) or authenticated STARTTLS. DB_PORT controls loopback database publication independently. Internal listener addresses, service DNS, upstream mappings and probes belong to deployment configuration. Public branding includes the title and optional X-Game-Abbr header. The protected directory response adds X-Account-Username alongside the unchanged realm array. Derive it from the authenticated session in the same update. No email address or display name is sent to a realm through this mechanism. The compiled browser receives no environment map.

A realm has a stable ID, unique routing slug, display name, service DNS identity, versioned ruleset, slot count, capacity and optional public URL. The source examples seed the first migration. The provisioner owns enrollment and the account database owns the durable directory and process leases. Rulesets are independent of deployment identity.

[ADR 004](https://github.com/sxmxc/termyra/blob/main/docs/decisions/004-environment-independence.md) governs deployment portability and environment independence.

### Realm startup and health

One Tokio/Axum process serves a single configured realm behind a private TLS listener. PostgreSQL 18 runs in Compose with a named volume. SQLx applies embedded migrations. Normal startup then registers the realm in a separate transaction. Migration-only startup exits before registration. Conflicting IDs are checked against the locked row. An incompatible version requires an explicit migration. The initial table stores only the ID and versioned ruleset key. Titles and slot limits are startup settings.

GET /health returns 200 while serving. GET /ready checks the matching database row within two seconds and returns 200 or 503. JSON tracing records startup metadata and protocol negotiation. These probes do not authenticate users.

## Character storage and content

Native and container startup load the same [source tree](/termyra/authoring/) from the working directory. After registration, `termyra-content` checks the manifest, discovers sources, decodes closed types and validates IDs, references, combinations, text and limits. It publishes immutable, deterministically ordered definitions. The engine resolves recommendations and reviews drafts without file access. Data from client protocols must be mapped to domain commands independently.

The storage library accepts a trusted realm and account. A transaction takes a realm/account advisory lock before receipt lookup and slot counting. A partial unique index arbitrates case-insensitive names across owners. A new claim releases expired reservations or a same-owner Hardcore reservation in that transaction. Expired deletions remain historical rows with no right to restore. Terminal rows, ownership, original snapshots and release references are protected by a trigger. Companies and item instances remain attached to the immutable founder even after archival.

Creation stores the exact release digest, snapshot, company, owned items and history receipt atomically. Receipt keys are scoped to realm and account. Matching retries return the original ID. Changed input is rejected.

Last committed character entry wins. Each authorized gameplay transaction must lock the current epoch. Replacement, lifecycle changes and matching disconnect invalidate older capabilities. Read operations filter by the same realm and owner. Active and archive pages use an immutable ID cursor. They resolve race and class names from the pinned release in the same bounded query. Internal IDs remain separate. Inspection separates original grants from current owned items. Suggestions check a race pool in draw order against held names and do not reserve them. Storage tests cover the invariants independently of the authenticated socket. Only trusted adventure resolution may finalize Hardcore death.

Character selection creates a server-held session. Listing releases it conditionally. Closing the socket drops the capability. Lease renewal checks replacement, and every future gameplay transaction must independently lock the capability. Inspection alone leaves control unchanged. A lifecycle review binds the owner, character, action and session epoch to one opaque confirmation on that connection. The next non-confirmation command cancels it. Repeating a successful confirmation returns its durable receipt, including after subsequent lifecycle changes. Reconnect and inspect the roster after a lost acknowledgment.

## Character creation

The admitted socket holds at most one uncommitted build and one pending confirmation. Both disappear on disconnect. [Choice pages and previews](https://github.com/sxmxc/termyra/blob/main/crates/protocol/src/creation.rs) use indices local to the immutable catalogue on that socket. Clients keep identity input editable and never persist confirmation tokens. Quick and Custom both require an explicit race and class. The server recommends a build and resolves every edit before replacing it. The character protocol includes slot-aware explore requests, structured choice context, training sources, trait trade-offs, item groups, roster summaries and pinned profiles. Changing race, class or background keeps compatible choices. Listing clears the draft. Features without implemented mechanics remain descriptive.

Review validates the complete identity and build. The server retains the exact reviewed draft for confirmation, using a fresh UUID as the receipt key. Confirm revalidates and writes through the same store. Only retry that token on its original socket. On transport loss check the roster before starting another creation. A reply that cannot fit the wire budget is rejected. Current content is checked against the budget by the server suite.

### Roster readiness

The list command takes an archive flag and an empty initial cursor or the last visible decimal character key. A repeatable-read snapshot supplies active slot usage and up to eight entries per page. The client supplies neither owner nor realm. Diagnostic v1 is unchanged.

List v10 includes saved HP, armor, resource pool and expedition state when available. Use the saved points and the pinned discipline’s capacity at the applied level. Unspent advancement does not raise the maximum. These reads never acquire control or advance time.

## Private company play

Each action names the selected character and prior decimal revision. The realm checks the account lease, locks the current epoch, resolves against the pinned play release and commits state, events, history and any lifecycle change before reply. An identical retry of the last accepted decision returns the current view. Conflicting or older decisions fail. After interruption reselect to read current state. Terminal Hardcore death closes control and remains visible in archives.

For example, suppose the player submits an attack at revision 12. The [play transaction](https://github.com/sxmxc/termyra/blob/main/apps/server/src/characters/play.rs) records the attack and advances the revision to 13. If the reply is lost, an identical retry against 12 while still at 13 returns the current view without spending another action. A different attack against 12 conflicts. Once the game advances to 14, even the original request is too old.

Migration 0004 adds release, current state and history tables. Keep the three together in realm backups. The history stores initial, departure and terminal snapshots plus ordered commands and results. [ADR 002](https://github.com/sxmxc/termyra/blob/main/docs/decisions/002-content.md) governs construction and [ADR 006](https://github.com/sxmxc/termyra/blob/main/docs/decisions/006-location-and-time.md) governs context and time. The engine owns combat and the adventure module orchestrates it. Only visible facts and actions leave the realm.

### What the client can read

Deploy matching clients and realms. Gameplay v36 supplies cumulative XP thresholds for client animation and projects visible conversation targets, dialogue service openings, expedition levels, enemy levels, ranks, roles and visible variants alongside deployed members and persistent conditions. Unsupported versions return incompatible when decodable. Unknown shapes can close the socket. A null action and revision read current state. First controlled entry creates the board under lock with saved grants, the pinned release and a server seed.

[Inspection v21](https://github.com/sxmxc/termyra/blob/main/crates/protocol/src/inspection.rs) reads ownership, creation provenance and play state in one repeatable snapshot. It includes training rank, resource gain conditions and whether a battle resets the resource. Promotion previews resolve mastery, capstone and equipped effects on the proposed wearer. The realm uses the combat power calculation for each target pattern. Roster reads derive starting values without acquiring control or generating a board. Controlled reads require the session epoch, character, exact revision and, for companions in the field, membership in the frozen lineup. The engine projects initiative, checks, action availability and damage without disclosing hidden targets.

Tabs, filters and dialogs use the correlated report locally. Closing or disconnecting discards it. Refused reads never retry mutations.

The private company directory pages candidate and member builds under the controlling epoch and play revision. Gameplay v36 uses stable founder-scoped identities between runs. Each expedition locks the lineup. Only deployed members appear in field management. Ranks and loans can change between fights. Its initiative queue uses formation aliases for the three companions, disjoint from enemy and summon IDs. Companions have no public presence. Each tactical decision advances only to the next player choice. An ally target uses the formation alias followed by 1 in the decision target pair. Ordinary paired attacks require two distinct living enemies.

## Gameplay engine

The engine receives validated definitions, game state and a command. To reproduce an expedition, keep the initial state, seed, random generator algorithm and state, compatible engine, catalogue and ruleset versions, and commands in order. A seed by itself cannot reproduce choices. Cosmetic variation uses separate draws. [Replay tests](/termyra/development/testing/#private-expeditions) check that a save boundary does not change the result.

### Departure and exploration

The [board](/termyra/interface/board/) combines destinations, optional quests and authored expeditions. Browsing consumes no game randomness. The client sends an opportunity or story ID and the current revision. The engine checks availability, locks in the deployed company and builds the expedition. Each direct preview derives a name, size, threat and seed from the family ID and a copy of the next opportunity draw. Departure advances the stream. The destination carries optional quest terms. Issued requests retain their terms, including target identities.

The [Dungeon Master](/termyra/authoring/dungeon-master/) draws topology, room details, encounters and treasure separately. Quest targets and optional sites bind to real people and objects in reachable rooms. Local references identify the actual obstruction, witness or possession. The shared client resolves a typed name against disclosed actions and sends the verb and slot. The realm checks custody, permissions and the current state again. The client receives only known passages, observations, available choices and the results of play.

The active expedition owns its rooms, objects, passages and groups. A passage has two ends and one barrier. A gate or lever points to the passage it changes. The same open links determine travel, pursuit and the spread of sound. Observations exclude obscured or unavailable approaches, including routes ruled out by a prior decision. The current movement report survives reconnects until the next accepted action. [Inhabitants](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/inhabitants.rs) decide from a common snapshot after field actions and advancing combat rounds. Resolution uses stable group order. A reaction cannot start another turn. No elapsed wall time, social message or inspection request moves an inhabitant.

A group keeps its home and current room separately. The display identifies living members. Rewards still use the original lead. It lends its roster to one active encounter. Fleeing returns the interrupted encounter to that group. A rival clash uses those same wounds and its own random stream. Displacing a group or losing it to a rival cannot grant player victory credit. Scripted encounters stay in their authored rooms.

### Combat and playback

Tactical encounters use a separate Combat scene. Decide carries the encounter room, a typed skill and two actor slots at the current revision. Zero denotes the founder or an unused slot. Encounter foes use increasing IDs below 65533. The last three IDs alias the frozen deployment order for the full expedition. A support target uses its alias and a second-slot marker of one. Town actions use permanent companion IDs. Ability IDs belong to the pinned discipline and drink IDs address the pinned tonic catalog. The engine computes legal targets, preview chances in basis points and ordinary damage bounds using discovered traits. Only disclosed facts leave the realm. At most 48 structured records survive in the encounter. The projection includes that whole window. A reconnect reads the pending queue, conditions, quick action, committed intent and RNG without advancing them. Recontact resumes the same group at its current location. If a counterattack defeats the last foe before the next decision, combat resolves the victory immediately.

The realm projects the current round suffix and next order separately. A record counter lets the client merge overlapping windows. Names of retired actors are retained while records reference them. A finishing reply carries final opponent state and the last decision’s records or the death roll and counts. The client keeps the committed scene while presenting the new records against the prior visible state. A single cursor advances recorded changes without simulating actions. Skipping or losing continuity selects the committed scene. Closing the result reveals the committed scene. Reconnecting goes straight to the current decision without replaying events.

### Inventory and custody

[Inventory v25](https://github.com/sxmxc/termyra/blob/main/crates/protocol/src/inventory.rs) pages up to 48 rows by character, revision and offset. Consecutive duplicates may reference the previous row with a distinct key. Clients advance by decoded count and join pages only after checking correlation and revision. History selects one of eight read-only settlement receipts, newest first. Market requests include stock, sales and storage. A member ID selects a kit or comparison subject. Purchases belong to the player. Loans change carriers. The engine rechecks quote, quantity, custody and capacity at commit. Comparisons spend no action. Signed changes include effective power on mastered attacks and active equipment triggers for the selected wearer. Play mutations use the same inventory version. Combat drinks use encounter decisions and identify remedies for the acting member.

Each hero owns their origin, proficiency and training. Equipment applies to those capabilities. Inventory owns custody, including loans. Ordered tonic doses preserve combat selection and the boundary between secured and at-risk supplies. Opened positions belong to the expedition. Each battle participant keeps their own effects as initiative changes. [Save validation](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/save.rs) checks the whole game.

Outside combat a tonic row lists eligible recipients with projected HP, class points and Fever relief. The server rechecks membership, consciousness, available stock and benefit at the supplied revision. Combat drinks target the acting member through a quick action.

### Conversations and Dramaturge

The realm resolves greetings, responses, checks and quest changes in the same revisioned transaction as other play actions. The save holds stable contact, discovery, choice and outcome IDs, check results and stream state, and an optional current speaker and node. The client keeps scrollback only while connected. Only available contacts, visible replies and known journal entries cross the wire. Social state and the bounded expedition receipts have separate lifetimes.

The [content loader](https://github.com/sxmxc/termyra/blob/main/crates/content/src/dialogue.rs) parses [one Dramaturge YAML file per NPC](/termyra/authoring/dialogue/). Dramaturge 0.3.1 lowers and validates each graph. Its runtime selects entries, resolves scripted exchanges and filters choices. The [engine](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/dialogue.rs) binds gameplay predicates to live facts and stages typed outcomes on the command candidate. Only an accepted command commits inventory, rolls, receipts, progression, conversational memory and text progress together. A failed skill roll is a recorded result. Rejected commands discard the candidate.

A saved exchange starts at a symbolic node. Pure automatic lines can be resolved again without replaying grants. Saves retain author keys for recollections, keyed text progress and script and option keys for check results and mechanical receipts. Character knowledge owns meetings, permanent discoveries and quest history. Procedural testimony still requires its own world interaction. Gameplay 36 uses symbolic reply keys to the visible projection. Graphs, predicates and undisclosed alternatives stay in the realm.

### Settlement and rewards

[Settlement](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/settlement.rs) checks the exit and any objective against the resulting state. The engine applies earnings, possessions, permanent decisions, quest outcomes and a receipt exactly once in the accepted command. An independent return keeps field earnings. Only quest completion can add completion XP, a bounty, favor or referral. Abandonment and defeat forfeit the bounty. Completing an objective or returning with a credited discovery or battle refreshes offers, recruitment and merchant stock. The expedition records credited slots. For a fixed authored object the character also records the adventure and object IDs. Rereading can satisfy the objective again but earns no second discovery credit. Early abandonment cannot cycle the board. After settlement the game retains the receipt and permanent changes. A later visit has no access to the departed instance.

## Save and catalogue compatibility

Creation rows seed inventory once. The save retains opening completion, original scores, earned ranks, path direction, technique improvement indices and first retraining use per applicable character. Opening prose is reconstructed from identity outside the catalogue digest. Inspection projects an ordered plan on a copy. A revision-bound command repeats that projection under lock and reapplies equipment before committing the member and fee together. The save stores individual receipt entries and optional unique IDs on inventory stacks. It requires private story knowledge, inventory, company state with complete companion builds and a separate expedition record. It stores resolved equipment, conditions, the board and the active context.

Each realm pins the exact creation catalogue and a digest-verified play baseline. Startup compares [play mechanics and references](/termyra/authoring/validation/) under a row lock. Editorial changes and current market quotes use the loaded book. Additions update the baseline and its save references in one transaction.

The current pair is save version 16 and play release 30. The realm discards obsolete conversational positions, removed recollections and incompatible cosmetic progress on read. Gameplay receipts still have to resolve. Completion saves resolved merchant consignments and quotes alongside the refreshed company. Field targets follow ordinary room objects in the scene. The engine reconstructs them from the current room and private facts when validating an interaction. The engine uses sorted enemy IDs from already placed patrols when choosing the next formation. Saves retain each group's roster. Battles retain newly applied protection across reconnects.

On resume, the realm compares an active expedition with its latest checkpoint in play history. [Validation](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/world/validate.rs) checks the original groups, homes, passage endpoints, room layout and object placements against that record. The engine checks current positions, casualties, barriers and other mutable state against world rules. Neither check rerolls the expedition.

The [one-time upgrade](https://github.com/sxmxc/termyra/blob/main/apps/server/src/upgrade.rs) checks the prior catalogue, converts save 14 through save 15 when necessary and upgrades save 15 to 16. It restores fixed discovery credit from accepted history in the same transaction. It records a fresh replay checkpoint for the new rules and retains previous history. Older history needs the matching software and catalogue. Player sessions consume only the current format. See [populated realm upgrades](/termyra/updates/#upgrade-a-populated-play-29-or-30-realm).

If the realm refuses incompatible data, preserve the database and matching configuration and binaries. Check [upgrade compatibility](/termyra/updates/#independent-updates) before retrying. Rehearse [restoration in isolation](/termyra/backups/#restore-in-isolation) before changing a populated installation.

## Shared player application

[ADR 008](https://github.com/sxmxc/termyra/blob/main/docs/decisions/008-unified-client.md) describes the shared Ratatui application. Both builds use crates/protocol directly. The [native adapter](https://github.com/sxmxc/termyra/blob/main/apps/client/src/accounts/native.rs) manages terminal I/O and native sessions. The [browser adapter](https://github.com/sxmxc/termyra/blob/main/apps/client/src/accounts/web.rs) binds the same form, directory and roster to Ratzilla. [Browser integration](https://github.com/sxmxc/termyra/blob/main/apps/web/public/platform.js) handles native input, fetch, WebSockets, resize and teardown. The web service serves a static shell and content-addressed modules at the normal public origin.

The Cargo workspace uses the termyra- prefix throughout. Client depends on protocol. Accounts depends on protocol and transport. Server depends on protocol, transport, content and engine. Content depends on engine. Engine and protocol share game-types. Accounts owns its identity, mail and migration modules directly.

## Realm social events

[Social v1](https://github.com/sxmxc/termyra/blob/main/crates/protocol/src/social.rs) shares the admitted socket with play v35. Each realm owns a process-local directory keyed by controlled character. The server reads public name, class and level from the owner-scoped inspection. A successful play response enrolls the character, updates its home status or removes a memorial.

The private admission lease supplies the public username. The directory counts participating controlled characters. Realm-scoped preferences and independently owned account blocks survive character changes. Routing checks both accounts before enqueue and filters presence. Account directory capacity still counts admitted connections. Socket release, epoch replacement and lease loss remove membership.

Clients send `social_version`, nonzero `request`, `channel` and `body`. Tavern delivery requires both characters to be home in this realm. Display names have no role in membership. Realm broadcasts reach controlled characters. Whisper addresses one character in the same directory. The server stamps the sender and UTC minute.

Presence snapshots use chunks of at most 12 players, beginning with `first`. Each inbox holds 32 events. Slow broadcast consumers can miss messages. A full or unavailable whisper inbox produces a correlated failure. An echo confirms enqueue only. Nonblank text is limited to 320 UTF-8 bytes without controls. The socket and account windows each allow three sends per second.

Ordinary delivery has no durable archive. The realm holds up to 512 recent messages in memory for verification, checking the recipient account, message ID, subject and 30-minute expiry. Only a reported message can become durable evidence. Blocks filter both directions across characters. See [retention and staff operations](/termyra/commands/#realm-staff-and-maintenance).

The shared password library verifies individually provisioned administrator credentials. Admission ties the public username to the authorized account. Staff commands recheck its realm role and the current credential generation under a transaction lock. Elevation lives only in the socket task. The realm monitor broadcasts committed notices and closes targeted connections. A scheduled stop persists in the realm database independently of directory controls.

Both adapters separate events from pending replies. The browser queues at most 128 events during an asynchronous operation. Native reads interleaved events during command exchange. A fresh selection clears conversations. Social operations never call the game engine.
