---
title: Backups and restoration
slug: backups
---

## Database operations

`just db-status` shows connections. `just db-backup` writes a protected cluster dump. PostgreSQL uses SCRAM and hostssl for application connections. Each service connects to its own database with verify-full, and private bootstrap operations use the local socket inside the database container. DB_PORT selects optional loopback publication. Preserve the complete cluster, .env, .runtime and public CA volume together. Follow [issuer maintenance](/termyra/certificates/).

## Database migrations

For a schema migration or recovery rehearsal, inventory its Compose project, volumes, registry identifiers and credentials. Schedule downtime, stop writers and stop PostgreSQL cleanly. Archive both data and ca volumes offline using read-only mounts that preserve ownership, together with private configuration, previous binaries and the operator directory. Protect, checksum and test these archives. Restore copies into a distinct project with separate ports, private image tags and no external delivery. Run setup and up there. Compare account, credential, character, item and save counts and row digests, all realm IDs and rulesets, and the original public root fingerprint. Restore a second copy with the previous version to rehearse rollback.

Keep the original project name for cutover. Follow [the upgrade sequence](/termyra/updates/#packaged-upgrades). Startup uses the local bindings and the account registry. Embedded SQLx migrations run before serving. Keep traffic closed until health and identity checks pass. To roll back, stop all new writers, preserve the failed state, restore the synchronized archives into separate volumes with the previous configuration and binaries, verify the fingerprints and records, then switch traffic back. Reconcile writes before rollback if any users were admitted. Never reset an existing database or replace a missing CA to unblock startup.
