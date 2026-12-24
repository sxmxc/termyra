---
title: Updates and compatibility
slug: updates
---

Choose the procedure for the change. A browser rebuild can leave established realm connections running. A migration can make the previous software unable to open a save.

- For a published bundle, follow [packaged upgrades](#packaged-upgrades).
- For one application, check [compatibility](#independent-updates) before replacing it.
- For an older incompatible realm, preserve its data and matching software. [Fresh initialization](#fresh-initialization-for-incompatible-development-builds) is for separate data or disposable development characters.

## Packaged upgrades

For compatible releases only, check the next release notes and verify the new checksum before stopping services. Keep traffic closed during the change. Drain enabled realms where needed, wait for zero players and record which realms to re-enable. Preserve the previous archive, image digests, .env, .runtime, backups and both Docker volumes. From the existing termyra-server directory, with the next file in its parent, run each step only after the preceding step succeeds.

```sh
archive=termyra-server-REVISION-HASH.tar.gz
(cd .. && sha256sum -c "$archive.sha256")
just realm list
just db-backup
just down
```

> **Stop here for the [offline snapshot](/termyra/backups/#database-migrations).** Include both volumes and the private files. Resume from the same directory and shell after verifying the copies.

```sh
cd ..
tar -xzf "$archive"
cd termyra-server
just setup
just up
just status
just realm list
```

Extract over the existing operator files, keeping the directory and Docker project stable. Never copy the new example over .env. Setup runs migrations with the new images. Verify fingerprints, login and saved state before reopening traffic. Use `just realm enable west` for each previously enabled realm you drained. On failure keep traffic closed. For compatible schemas stop services and repeat with the prior archive and pinned images. Otherwise [restore the complete snapshot](/termyra/backups/#database-migrations), including the matching configuration and images. A database dump alone cannot restore TLS trust.

## Independent updates

Pair matching realm and client sources for character 5, roster 10, gameplay 34, inspection 20 and inventory 25. Update the native executable and browser bundle together. Accounts needs no change. For play 24 or earlier follow [fresh initialization](/termyra/updates/#fresh-initialization-for-incompatible-development-builds). Text corrections alone do not require a reset.

Play 28 replaces dialogue resources with YAML. Standard play 27 realms keep save 13, including current conversations, check results and rewards. First back up the populated installation and keep the exact previous build. For play 25 or 26, use the matching intermediate releases in order through play 27 before this upgrade.

Use the coordinated procedure above with the shipped catalogue. Startup verifies the previous dialogue fingerprint and other mechanical definitions, then updates the release and saved conversation references in one transaction. Resume an existing conversation and check the journal before reopening access. Apply optional dialogue additions after this upgrade.

If the pinned play 27 dialogue differs from the shipped version, even by wording, or other mechanics conflict, startup can reject the upgrade. Preserve the data and investigate on a restored copy. For rollback use the matching pre-upgrade backup and build together. Restoring that backup would lose later progress.

### Choose what to replace in a source checkout

| Command | Scope |
| --- | --- |
| `just build` | Build one image per application without replacing services |
| `just rebuild web` or `just rebuild accounts` | Replace just the named application |
| `just rebuild realms` | Replace locally managed realms using the shared image |
| `just rebuild` | Build and replace all applications |

Drain affected realms before planned work. Rebuild and upgrade force recreation.

### Upgrade one local realm

1. Check `just realm list`, then `just realm drain frosthold`. Wait for zero players.
2. Take `just realm backup frosthold`. For a migration first complete the [coordinated snapshot](/termyra/backups/).
3. With the replacement image built, run `just realm upgrade frosthold`. Verify registration and health before `just realm enable frosthold`.

### When image IDs differ

Ordinary startup may reuse a container when only build attestations changed. If the image IDs differ, verification requires Docker to resolve the exact platform manifest with `docker image inspect --platform`. If Docker cannot verify that digest, drain and upgrade the affected realm before re-enabling it. Stop and start retain the permanent identity and all database state. See the [command reference](/termyra/commands/).

## Browser releases

Use `just rebuild web` after a source update on an existing installation. Plain up reuses local image tags. The web image builds the browser library with the locked Rust toolchain image and matching wasm-bindgen CLI. The runtime contains Nginx and static files. Docker builds need network access for cold caches. The host needs no Rust toolchain for the image build.

Keep the root document revalidated and the hashed assets immutable. Preserve application/wasm, gzip negotiation and the CSP allowing WASM compilation through `script-src 'self' 'wasm-unsafe-eval'`. Preserve frame, origin, form and connection restrictions. Use the configured WSS allowlist for remote endpoints.

### Roll back a compatible browser release

Before replacing a web image record its digest and keep the previous tag. To roll back a compatible UI, restore the previous image reference and recreate only web. Confirm the root and referenced modules load over trusted HTTPS. Established realm sockets are independent of web. Reload to use the new bundle. When the protocol changes, check the release notes for the required client and realm versions before reopening access.

## Image identity

The standard build passes revision and matching component tags without copying Git data. OCI title, version and revision identify each application. Published images use the source https://github.com/sxmxc/termyra and the repositories ghcr.io/sxmxc/termyra-web, ghcr.io/sxmxc/termyra-server and ghcr.io/sxmxc/termyra-accounts. Direct builds without arguments can show unknown labels. Record digests and never reuse published versions.

`just status` reads version and revision labels from each running container, including each local realm. This works even when a rebuild has moved the tag and Docker can no longer inspect the original image ID. Health is separate from version differences. Older images may show unknown. `just rebuild web`, `just rebuild accounts` and `just rebuild realms` replace their respective local groups. Independently hosted realms follow their own maintenance windows. Refresh directory data after replacement. Clients use protocol support for admission and commands, including when application versions differ.

## Fresh initialization for incompatible development builds

Pair these client and realm sources on gameplay 34, play release 28 and save 13. Migration 0014 rejects earlier snapshots. They lack per-caster recovery state and expedition findings. New material pools and supplies change seeded generation. Gameplay 34 identifies additional speakers during a conversation. Clients and realms reject mismatched gameplay versions before play. Inspection 20 carries training rank and effective ability power. Inventory 25 permits signed mastery power comparisons that older validators reject. Keep those realms on their matching software with their backups. Use separate fresh realm data for incompatible builds. The account API is unchanged. Character creation, class browsing and inspection carry stable class identities. Changes to opening prose alone need no reset. Remove retired starting_location settings from custom realm files.

For `compatible additions` within this release, back up, rebuild affected realms and restart normally. Startup checks the pinned digest and repins compatible saves atomically. An incompatible catalogue stops startup. Restore matching software and data together.

### Reset disposable development data

> **Permanent data loss.** This destructive option is for disposable development characters in source checkouts only.

Run `just db-reset` to list local targets. Choose **one** scope.

| Command | Permanent deletion |
| --- | --- |
| `just db-reset normal` | Characters, companions, inventory, progression, expeditions and history in Normal. Substitute any bound realm slug. |
| `just db-reset realms` | The same gameplay data across all configured realms. Accounts, credentials, invitations and registration state survive. |
| `just db-reset all` | All gameplay **and all account identities, passwords, sessions and invitations**. Recreates an empty Accounts database and enrolls the local realm definitions as enabled. |

All scopes keep database roles, installation credentials, .env, .runtime, realm definitions, certificates, both authorities, volumes, proxy settings and previous backups.

1. Close access and avoid concurrent maintenance.
2. For running realms check `just realm list`, drain each affected realm with `just realm drain normal` and wait for zero players.
3. Use `just realm stop normal` for one or `just down` for the installation. Stop native writers too. Wait for outstanding leases to expire.

For incompatible gameplay data with Accounts retained, run these steps from the same clean checkout and project. Stop on any error.

```sh
just build
just db-reset realms
just setup
just up
just status
just realm list
just cli
```

The reset checks local image revisions, starts only PostgreSQL if needed and requires the displayed phrase (for example `RESET realms`). It checks bindings, ownership and connections, backs up before deletion and applies current embedded migrations. Re-enable any previously enabled realms you drained with `just realm enable normal` before login.

A single realm produces a private `backups/SLUG-TIMESTAMP.dump` checked by reading it with pg_restore. Group resets produce one `backups/TIMESTAMP.sql` checked for successful completion and the cluster trailer. Both require a private backups directory (0700 on Unix). Keep the printed file with matching software and trust material.

### Recover an interrupted reset

Database drops are **not atomic**. On interruption keep access closed and check the reported drops. Recover a single custom dump with pg_restore into an empty database owned by the original role, or restore the cluster SQL with psql into an isolated matching cluster with the bootstrap role. Verify ownership, identities and records before [cutover](/termyra/backups/#database-migrations).
