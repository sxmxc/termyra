# P3 · Character creation, storage and management

P2 is accepted. Both clients support account registration, verification, login, recovery, optional remembered sessions, realm selection and authorized WSS v2 entry. Lease renewal enforces revocation. Diagnostic v1 grants no access. The owner approved the P3 roster, creation choices, name policy and reuse rules in [requirements](product/requirements.md). Preserve the open P2 platform tasks and historical IDs in [TODO](../TODO.md).

## Current boundaries

- Setup reconciles old settings and preserves credentials and protected backups. See [deployment instructions](../README.md#secure-local-stack). Use both Compose files for development. Preserve the ignored .env and the data and ca volumes. The existing directory can advertise multiple instances of a ruleset with distinct identities, keys, routes and databases.
- The engine and [source collection](../content/README.md) cover the approved roster. game-content loads the manifest and validates independent files before serving. The old flat document was authoritative and has been retired. The registry is derived at startup. Pinned releases and original character snapshots remain in PostgreSQL. Presets and authoring choices are provisional. Future mechanics and descriptive effects are identified in the authoring guide.
- The realm storage library implements transactional creation, ownership, name claims, equipment, company ownership, history and timed recovery. It enforces terminal archives and adventure restrictions. Hardcore death requires a matching active adventure and trusted server resolution. Actual adventures are future work. Last committed entry wins at the database layer. A stale epoch cannot acquire the character lock or revoke a replacement.
- P3-10 is in progress. Storage can page active and archived entries, inspect a pinned creation snapshot and current inventory, and find available suggestions without claiming names. No wire command or client currently exposes these operations. There are no character screens to capture yet.

## Verification this session

- Local setup, repeated reconciliation, check mode, six preserved credentials, database continuity and failure cases were checked. The final local development rebuild retained all 65 account IDs and both ruleset bindings. All six services became healthy, both realm databases recorded eight races in schema 1 and verified HTTPS readiness returned 204.
- The source migration was compared field by field against d08f78e. All original IDs, grants, text, name lists and choice ordering were accounted for. The independent game-content tests exercise malformed data, deterministic file moves, extensions, all 72 pairs and 864 triples with both kits.
- The full workspace check passed after the split and again after the storage reads. PostgreSQL tests cover migration from populated P2, rollback, races, replacement, stale disconnect, prior releases, reservation expiry and exhausted suggestions. One earlier run encountered PostgreSQL recovery during a concurrent Docker build. The database recovered and separate reruns passed without resetting volumes.
- The isolated deployment suite passed with the split sources, including separate-network admission, hostname changes, unavailable dependencies and restart. The Linux browser and terminal suite passed through authenticated realm entry with a disposable Secret Service. These journeys exercise P2. The storage read increment has no UI. Hosted CI, physical Windows, public DNS, external relay and ACME remain unverified. See OPS-01, OPS-02 and TEST-01.

## Continue

Complete P3-10 with bounded, versioned authenticated commands and mapping to the storage and engine interfaces. Derive owner and realm from the current lease and configuration. Require explicit confirmations, stable retry keys, content release binding across review and commit, session fencing and safe expiry. Preserve v1 diagnostics and existing v2 renewal. Then implement the keyboard flows in both clients and capture P3-11/12 runtime evidence. Keep unresolved combat, progression and companion mechanics open.
