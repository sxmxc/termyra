# Approved direction

Players use a keyboard-first native or browser terminal to play private, action-driven adventures and join a shared realm community. Prioritize enjoyable play, reliability, maintainability, extensibility, client parity, operational simplicity and accessibility.

## Intended flow

Local menu → connect → register or authenticate → choose a realm → select or create a character → Adventurers’ Guild → adventure or social activity. Account registration, verification, login, logout and recovery work in the secure stack. Realm connections remain diagnostic and grant no access to characters.

- One account spans official realms. Each realm has persistent identity, independent state, community and a predefined versioned ruleset. No transfers, cross-realm trading, inventories or progression.
- Allow multiple persistent characters within realm slot limits. Players explicitly choose a class. Validate names, ownership and identifying data server-side.
- Normal permits recovery from death. Hardcore permanently archives dead characters in a memorial, freeing active slots. Gameplay flags cannot override these rules.
- Each character initially has at most one active solo adventure. Generate from a seed, define an objective and completion conditions, save and resume without offline progress. Apply outcomes once, transactionally. Retain completed, failed and abandoned history.
- An authored, rule-driven game master responds to deterministic commands. Support contextual help, aliases, autocomplete and available actions. Keep social state separate. No LLM, continuous shared simulation or synchronous group runs.
- Both clients need persistent drafts, history, scrollback, independent adventure/chat/status areas, resize support, visible focus and reconnection. Use structured events and readable typography. Never fabricate activity.

## Accounts and realm access

One account spans all official realms. Both the username and the private email address must be globally unique. Accept either at login. Reserve @ for email and use the same validated canonical keys for registration, login, recovery and uniqueness. Account usernames and character names are separate identities. Character names must be unique within a realm.

Account usernames preserve capitalization for display. Require 3–24 ASCII letters, digits or underscores, starting with a letter. Reject consecutive or trailing underscores. Reserve admin, administrator, moderator, system, server, gamemaster and support regardless of case. Apply identical registration validation in both clients with clear feedback and authoritative server enforcement. Character naming has a separate realm policy.

Enforce globally unique lowercase keys in PostgreSQL for both identifiers. Lowercase the entire email including the local part. Preserve the original validated address for delivery, including dots and plus tags. Never apply provider-specific transformations. Use the same normalization for verification, recovery and future email changes.

Both clients must support keyboard-driven registration, verification, protected resend, login, forgotten password, reset, optional remembered login, logout and realm selection. Show actionable account and connection errors. Keep sensitive input out of ordinary output, history, diagnostics and logs. Never persist plaintext passwords or expose private email or authentication data.

Require verified email before public gameplay. Recovery uses expiring single-use email credentials, indistinguishable responses for unknown accounts, secure password replacement and session revocation. Local and production flows must exercise real SMTP delivery and redemption.

Allow concurrent account sessions with expiration and revocation. Use platform-secure storage for remembered authentication. Recover gracefully after interruption. Only one active gameplay connection may control each character. Prevent concurrent mutation.

Authenticate with the account service before accessing its official directory. Authorize entry server-side before character selection. Realm servers never receive passwords. Characters stay in their originating realm under its independently configured ruleset.

## Content ownership and layouts

The development agent implements systems and original content under the owner’s creative direction. The owner can author and extend content independently without engine changes within supported mechanics. Support explicitly authored and procedurally generated layouts through common definitions, construction, validation and simulation. Reproduce seeded construction under compatible versions. See [ADR 002](../decisions/002-content.md).

## Character and party direction

Use traditional structured classes with specializations and tabletop mechanics comparable in complexity to D&D 5e. Persistent conditions should require little routine upkeep. Private solo adventures must accommodate one player character and multiple recruitable NPC companions. Share actor mechanics where appropriate. This remains single-player. Creation details, companion rules, numerical mechanics, setting and progression remain open.

## Deferred and open

Guild, tavern, presence, messaging, discoveries, memorials, rankings, shared seeds and daily challenges follow core play. Seasons remain an independent future option. Open decisions include character naming syntax, class roster, progression, equipment retention, Normal penalties and moderation. See [mechanics](mechanics.md). Local limits and example slot counts are engineering defaults.
