---
title: Updates and compatibility
slug: updates
---

Choose the procedure for the change. A browser rebuild can leave established realm connections running. A migration can make the previous software unable to open a save.

- If upgrading from the previous Compose service, start with the [Gateway transition](#gateway-transition).
- For a published bundle, follow [packaged upgrades](#packaged-upgrades).
- For one application, check [compatibility](#independent-updates) before replacing it.
- For an older incompatible realm, preserve its data and matching software. [Fresh initialization](#fresh-initialization-for-incompatible-development-builds) is for separate data or disposable development characters.

## Gateway transition

If your current Compose service is `caddy`, perform this once **before replacing the operator files**. Schedule maintenance, close traffic and drain realms. Keep the same shell, project, Docker context, directory and public addresses throughout. With the old files, inspect the installation and confirm the project and the named volume mounted at /data.

```sh
docker context show
just status
just realm list
project=$(node --input-type=module -e 'import {project} from "./scripts/lib/provision.mjs"; console.log(project())')
docker compose -p "$project" -f compose.yaml ps -a caddy
docker inspect --format '{{range .Mounts}}{{.Name}} {{.Destination}}{{println}}{{end}}' "$(docker compose -p "$project" -f compose.yaml ps -q caddy)"
```

Stop if the identity differs or a realm already uses the newly reserved slug `gateway`. Resolve the collision with the operator before upgrading. For internal TLS run `just ca` and record `openssl x509 -in .runtime/caddy-root.crt -noout -fingerprint -sha256`. Keep that export for saved client paths. After confirming zero players, release the old ports, back up and stop the installation.

```sh
docker compose -p "$project" -f compose.yaml rm --stop --force caddy
just db-backup
just down
snapshot=$(mktemp -d ../termyra-backup.XXXXXXXX)
cp -a .env .runtime "$snapshot/"
```

Verify the [offline backup](/termyra/backups/#preserve-the-rest-of-the-installation), including both named volumes and the old software. Keep the `ca` volume intact. Install the compatible source or verified archive in place. In .env and any exported settings rename only existing keys, keeping values unchanged.

| Old | New |
| --- | --- |
| EDGE_BIND | GATEWAY_BIND |
| EDGE_HTTPS_PORT | GATEWAY_HTTPS_PORT |
| EDGE_TRUSTED_PROXIES | GATEWAY_TRUSTED_PROXIES |

Keep HTTPS_PORT, HTTP_PORT and PUBLIC_ORIGIN. Check for duplicate assignments. **Source installs must run `just build` now.** The updated Accounts image trusts the new service DNS name. Archive installs use the matching bundled images. Continue with

```sh
just setup
just up
just status
just realm list
docker compose -p "$project" -f compose.yaml ps gateway
docker ps -a --filter "label=com.docker.compose.project=$project" --filter label=com.docker.compose.service=caddy
```

Expect healthy Gateway with the original ports and no old container rows. For internal TLS run `just ca` and compare `openssl x509 -in .runtime/gateway-root.crt -noout -fingerprint -sha256` against the recorded root before trusting it. While public traffic stays closed, re-enable each previously enabled realm with `just realm enable SLUG`. Open PUBLIC_ORIGIN, sign in, check the realm list and enter a realm in the browser. Repeat from the native client with the same trusted origin. Confirm the expected characters and a working WSS session before reopening traffic. On failure keep traffic closed and restore the matching software, configuration and data together.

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
(umask 022 && tar -xzf "$archive")
cd termyra-server
just setup
just up
just status
just realm list
```

Extract over the existing operator files, keeping the directory and Docker project stable. Never copy the new example over .env. Setup runs migrations with the new images. Verify fingerprints, login and saved state before reopening traffic. Use `just realm enable west` for each previously enabled realm you drained. On failure keep traffic closed. For compatible schemas stop services and repeat with the prior archive and pinned images. Otherwise [restore the complete snapshot](/termyra/backups/#database-migrations), including the matching configuration and images. A database dump alone cannot restore TLS trust.

## Independent updates

Pair the realm and both clients on character 5, roster 10, gameplay 37, inspection 22 and inventory 26. Upgrade the browser bundle and native client with the realm. Earlier clients cannot exchange the new item actions and character projections. The public account API is unchanged. The separate [Gateway transition](#gateway-transition) requires updated Accounts.

When updating from Alpha.1, update both Accounts and the realm server so accepted player requests count toward account activity at lease renewal. Leaving a connection open or receiving messages does not count as activity. The 12-hour session limit and revocation still apply.

### Check an existing realm

Alpha.4 uses play release 33, save format 19 and a fresh realm schema starting at SQLx migration 0023. **Alpha.3 realm databases are incompatible.** Keep those databases with Alpha.3 if players need their existing characters. For Alpha.4, initialize fresh realm databases. This change does not require an Accounts reset.

Before stable 1.0.0, a development build may require fresh realm data. Startup checks the applied migration history and the catalogue. On each load the realm validates the character and current save, including any expedition in progress. It never automatically resets a database or converts historical gameplay saves. Do not change version numbers, edit migration records or delete a volume to bypass rejection.

Keep the matching builds, content, configuration, identities and [backup](/termyra/backups/) together. Rehearse any compatible update on an isolated restore. Sign in, compare characters and their equipment, resume an active expedition and check a previous decision after a reconnect. If data is incompatible, keep using the matching build, initialize a separate installation or deliberately [reset only the affected development databases](#fresh-initialization-for-incompatible-development-builds).

### Compatible catalogue changes

Within play 33 an edited menu can resume at a retained exchange. A removed or unusable exchange closes on load. Retired personal memories and obsolete text variation can fall away. Accepted decisions, checks and rewards persist. Replacing an existing gameplay operation or its direct gate fails registration. Verify changes on a restored copy before applying a compatible update.

### Choose what to replace in a source checkout

| Command | Scope |
| --- | --- |
| `just build` | Build one image per application without replacing services |
| `just rebuild web` or `just rebuild accounts` | Replace just the named application |
| `just rebuild gateway` | Recreate Gateway from the pinned Caddy image, keeping its CA volume |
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

For a new installation, use the [installation procedure](/termyra/self-hosting/). Choose a separate directory, project, volumes and ports if keeping an old installation. Reserve the destructive procedure below for an existing source installation whose selected realm data you intend to discard.

For compatible additions within this release, back up, rebuild affected realms and restart normally. Startup checks the pinned digest and repins compatible saves atomically. An incompatible catalogue stops startup. Restore matching software and data together.

### Reset disposable development data

> **Permanent data loss.** This destructive option is for source checkouts only. It drops entire databases. Every affected realm loses its characters, companions, equipment, progression, adventures, history, social preferences, blocks, reports, staff roles and moderation records.

Run `just db-reset` to list local targets. Choose **one** scope.

| Command | Permanent deletion |
| --- | --- |
| `just db-reset normal` | Only the Normal realm database. Substitute a bound local slug. Accounts and other realms survive. |
| `just db-reset realms` | Every local realm database. Accounts, credentials, invitations and registration state survive. |
| `just db-reset all` | Every local realm database **and all account identities, passwords, sessions and invitations**. Recreates an empty Accounts database and enrolls the local realm definitions as enabled. |

All scopes keep database roles, installation credentials, .env, .runtime, realm definitions, certificates, both authorities, volumes, proxy settings and previous backups.

Close access to affected realms. Stop native writers and avoid concurrent maintenance. Use the same installation directory, Docker context, project name and environment throughout. Run each step only after the previous one succeeds. Start with a clean checkout at the desired revision.

#### One incompatible realm

For example, to reset only Normal while leaving Accounts and other realms running, first record which realms are enabled.

```sh
just status
just db-reset
just build
just realm list
just realm drain normal
```

Wait for zero players in `just realm list`, then run `just realm stop normal`. Wait for its lease to expire. Check the selected project, slug and database before typing `RESET normal` at the prompt.

```sh
just db-reset normal
just realm upgrade normal
just realm status normal
```

Once healthy, use `just realm enable normal` if it was enabled before maintenance. Sign in and check that the realm has an empty roster. Reconfigure realm staff as needed.

#### All incompatible local realms

Use this only if **every** local realm can lose its data. The registry must match the local realm inventory. For an installation with Normal and Hardcore enabled, close external access, run `just status`, `just db-reset` and `just realm list`, then drain both.

```sh
just build
just realm drain normal
just realm drain hardcore
```

Wait for zero players in both, run `just down` and wait for leases to expire. Confirm the list at the reset prompt with `RESET realms`. This keeps Accounts.

```sh
just db-reset realms
just setup
just up
just status
just realm list
```

Check health and registration before running `just realm enable normal` and `just realm enable hardcore` for previously enabled realms. Test sign-in and the empty rosters before reopening access. Resetting Accounts with `all` is unnecessary for a gameplay format change. If you also intend to discard Accounts, stop it along with all realms before using `just db-reset all`. Confirm `RESET all` only after checking every listed database.

The reset checks local image revisions, starts only PostgreSQL if needed and requires the displayed phrase (for example `RESET realms`). It checks bindings, ownership and connections, backs up before deletion and applies current embedded migrations to the new databases.

A single realm produces a private `backups/SLUG-TIMESTAMP.dump` checked by reading it with pg_restore. Group resets produce one `backups/TIMESTAMP.sql` checked for successful completion and the cluster trailer. Both require a private backups directory (0700 on Unix). Keep the printed file with matching software and trust material.

### Recover an interrupted reset

Database drops are **not atomic**. On interruption keep access closed and check the reported drops. Recover a single custom dump with pg_restore into an empty database owned by the original role, or restore the cluster SQL with psql into an isolated matching cluster with the bootstrap role. Verify ownership, identities and records before [cutover](/termyra/backups/#database-migrations).
