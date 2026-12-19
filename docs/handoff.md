# Termyra · P4-A9 final owner review

The owner approved A6, A7 and remembered login at 927463b and A8 at 85fb450. The A9 architecture and visual direction are accepted. Gameplay and final visual approval remain open. A10 is unstarted. The 0.2.0 client and realm and 0.1.0 accounts development baseline already includes A9. No additional increment is due solely for approval.

## Review and operation

Open artifacts/review/index.html#inventory for the 24 paired native and browser scenes, compact, wide, zoom and monochrome samples. See title and version in the same gallery. Native images reconstruct PTY cells. Browser images use Ratzilla in Chromium. The inventory ZIP, its interactive prototype and the implementation audit were unavailable in this checkout. Existing extracted gallery references were used.

Try [cache input and comparisons](playing.md#inventory-and-loot), swap identical gear, inspect the exact worn copy, review conditional damage and check a settlement receipt. Check `/version` in tavern, exploration and combat. Review the small discovery pool separately in the [backlog](../TODO.md). Starting implements need no bonus or ability requirement. The Cinder Staff changes ability power. Tonics currently only heal.

Follow the [upgrade sequence](development.md#inventory-review) and [release workflow](development.md#application-versions). Accounts first for the optional registration metadata migration, then inventory 14 realms and clients. Retain old release records and the frozen legacy supplement. Keep the pre-upgrade backup and compatible writers.

## Evidence on 2026-12-19

Starting from 5d2bb7e, checkpoints 2abad94 and 4572b28 cover persistence and gameplay UI, d2d0fd0 consolidates the workspace, b3a865f introduces development versions and 05003ff adds runtime metadata. All checks below used local development builds or isolated resources. No release, push or replacement of installed services.

- Earlier A9 checks at handoff covered 18 starting kits, competing mutations, replay and discovery. This pass checked a simulated newer catalogue against a pre-inventory snapshot in PostgreSQL, duplicate blades across equip, drop, reload and settlement, and ordinary fights on both sides of boss defeat across 24 seeds.
- The exporter matched tests/support/inventory.json. A 17-row pack took two requests instead of four. A synthetic 54-ring pack with ten receipt rows took two instead of thirteen and avoided the one-second pause. Largest sampled envelope was 4,024 bytes of 4,096. These measurements cover request counts only.
- Workspace metadata and builds, WASM packaging, Clippy, targeted protocol and client tests, nine accounts tests with PostgreSQL and Mailpit, tooling checks and disposable version increments passed. Component-specific tags were simulated through build inputs. No tags were created.
- An isolated authenticated Chromium and PTY journey covered the cache, helmet pickup, drop and recovery, equipment and sheet agreement, combat, completion and persisted inventory equality after realm process restart. The restart used a current save. Legacy resolution was verified separately.
- The disposable deployment verified OCI labels and service --version output. Status reported the correct identified builds on four running test containers. The first run exposed an obsolete attack assertion. After confirming the target and checking round progression or resolution, the corrected run passed web replacement, provisioning during combat, certificate renewal and remote probes with Mailpit, either realm or accounts offline. An interrupted build's disposable resources were identified by Compose ownership, mounts and image labels and cleaned separately.
- The installed images predate labels. Read-only status showed unknown for all five applications. The original realm status path regenerated three local Compose files. Their original health checks were restored and status now reads Docker directly.
- No full CI, other operating systems, live migration or release publication was attempted. The release-only locked cargo-edit installation warned about yanked transitive versions of pin-project-lite, slab and zerovec. Reassess the pin before the next tooling update.
