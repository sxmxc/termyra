---
title: Backups and restoration
slug: backups
---

A database dump protects records. To recover the installation you also need the configuration, the identities that own those records and the keys that let services trust one another. Keep those copies together on protected storage away from the host.

## Database operations

Run commands in the installation directory with the original Docker context and Compose project. PostgreSQL must be running. Check the project and volume before proceeding, especially on a host with more than one installation.

| Scope | Command | Output under the installation directory |
| --- | --- | --- |
| Whole local PostgreSQL cluster | `just db-backup` | `backups/TIMESTAMP.sql` from `pg_dumpall`. Includes roles, Accounts, the realm registry and databases in this cluster. |
| One local realm, here called west | `just realm backup west` | `backups/west-TIMESTAMP.dump` from `pg_dump -Fc`. Includes that database’s schema and records. You need the matching owner role and Accounts registry separately. |

> **Protect the dump.** A cluster dump can contain password hashes and live session data.

### Take and verify a backup

1. Run `just db-status` to check connections. For a coordinated recovery point, close traffic, drain the affected realms and stop application writers, including native or remote ones. Keep PostgreSQL available for the dump. Separate database dumps can reflect different times if writers remain active.
2. Run the command for the scope you need. You can take a cluster dump before setup even if pending application settings are invalid. Back up independently hosted databases on their own hosts.
3. Record the printed filename, revision, image digests, realm IDs and rulesets. On Unix the operator must own the private backups directory (0700). The file is created at 0600. Treat it as secret.
4. Accept only a successful command and the final filename. The tool checks for a nonempty dump and a completion trailer for SQL or reads the custom archive through `pg_restore`. A partial file is unusable. Checksum the completed backup and verify the off-host copy. Rehearse a restore before depending on it.

## Preserve the rest of the installation

Neither dump includes the following files and volumes.

- The private `.env`, including database and mail credentials, issuer pin and public settings. Preserve external secrets and upstream proxy configuration too.
- The complete `.runtime` directory, including realm settings and passwords, service identities, previous certificate generations and private signing state. Save the operator files, configuration, exact software and release manifest together.
- Caddy’s **ca** volume. A copy of the exported public root cannot issue replacement certificates. Preserve the service issuer independently. Record both trust fingerprints outside the backup. See [certificate maintenance](/termyra/certificates/).
- The physical PostgreSQL **data** volume. For rollback across a migration, take a synchronized offline snapshot as well.

## Database migrations

1. Before an [upgrade](/termyra/updates/#packaged-upgrades), record which realms were enabled. Keep traffic closed after the dump.
2. Stop the installation with `just down` and confirm that PostgreSQL stopped cleanly.
3. Identify the **data** and **ca** volumes by their project labels. Archive both offline from read-only mounts preserving ownership and permissions.
4. Save matching private files at this same point. Encrypt, checksum and test the set.

## Restore in isolation

To restore a realm from a single dump, check its permanent identity and the Accounts registry first. A matching display name alone cannot establish that this is the same realm.

Use a different project with fresh volumes, separate ports, private image tags, no external delivery and no route to live services. Restore copies. Keep the original archives intact. Check every database target before connecting. Never start setup with missing credentials or a missing issuer.

| Backup | Restoration procedure |
| --- | --- |
| Coordinated volume snapshot | With all services stopped, restore both volumes into empty destinations with the original ownership. Restore configuration and private state before starting the matching database version. |
| Cluster SQL | Use `psql` with the bootstrap administrator against an isolated matching cluster. Review the script’s role and database creation before loading. Account for pre-existing bootstrap objects such as the `game` role. Check the entire restore log for errors, including ownership and grants. |
| Single realm archive | First restore or verify the matching Accounts registry, role and credentials. Create an empty database with the original name and owner. Use `pg_restore --exit-on-error --dbname=DATABASE FILE.dump` with the isolated connection settings and sufficient privileges to restore ownership. Replace both placeholders. Check that account IDs referenced by the realm still exist. |

Use PostgreSQL tools compatible with the dump. A custom archive goes to `pg_restore`, plain SQL to `psql`. If a load stops partway, preserve the errors and retry in a fresh isolated destination.

> **Do not load over a populated realm.**

## Verify recovery and roll back

1. Before allowing migrations, compare database names, owners, account and credential counts, characters, items, saves and row digests with the recovery point. Verify every permanent realm ID and ruleset. Investigate discrepancies before continuing.
2. Verify the private issuer and identities with `just pki verify`. In the isolated installation run `just setup`, then `just up`. Setup and startup can apply migrations. Check `just status`, `just realm list` and `just pki verify --live`. Compare the internal pin and, for internal ingress, the public root from `just ca` with the recorded fingerprints.
3. Test login, joining each enabled realm and resuming a known save on the disposable copy. Restore a second copy with the previous software to rehearse rollback.
4. For cutover retain the original project identity. Keep access closed until the same health and identity checks pass. Re-enable only realms previously enabled.

### Roll back a failed upgrade

1. Stop new writers and preserve the failed state.
2. Restore the synchronized set into separate volumes with its previous configuration and binaries.
3. Verify again before switching traffic.

> **Risk of lost progress.** If players were admitted, reconcile later writes before rolling back. An older snapshot alone loses that progress.
