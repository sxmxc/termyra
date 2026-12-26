---
title: Administration and troubleshooting
slug: commands
---

Run commands in the installation directory with the same Docker context and project name you used for setup. Start with `just status` for health, ports and image versions. Use `just doctor` for prerequisite and settings checks.

## Services

| Task | Command | What changes |
| --- | --- | --- |
| Follow output | `just logs accounts` or `just realm logs normal` | Ctrl+C ends the stream. Services keep running. |
| Apply settings | `just setup` then `just up` | Validates configuration and starts the selected services. Migrations may run. |
| Gateway (Caddy) | `just logs gateway` or `just restart gateway` | Restart disconnects sockets. In a source checkout, `just rebuild gateway` recreates only this service from the pinned image. |
| Restart | `just restart` | Interrupts connections and keeps existing settings and images. |
| Stop the installation | `just down` | Removes containers and networks. Database and CA volumes survive. Treat Mailpit messages as disposable. |

## Accounts and realms

Set [registration policy and mail delivery](/termyra/configuration/#account-email) before inviting players. Use `just account invite` privately and `just account revoke 42` with the printed ID.

### Add a Normal realm

1. Use `just realm list` to check names, administrative state and availability.
2. To add a Normal realm, run `just realm create west normal_v1`.
3. Check `just realm status west` and verify that players can join through the advertised address.
4. Preserve the new identity in your [backups](/termyra/backups/).

### Take one realm out of service

1. Record the current state and run `just realm drain west`. Wait for zero players. Other realms can keep running.
2. Run `just realm backup west`. This covers one database. For a migration follow [coordinated backup](/termyra/backups/#database-migrations).
3. Run `just realm stop west`. For image changes follow [independent updates](/termyra/updates/#independent-updates).
4. After maintenance use `just realm start west`. Check health and registration with `just realm status west`. If it was enabled before the drain, run `just realm enable west` and test a connection.

## Realm staff and maintenance

Use a trusted installation terminal. Replace `normal` with the realm slug and the usernames with existing account names. Check the selected project and realm first.

```sh
just realm list
just realm grant normal alice moderator
just realm grant normal devadmin administrator
just realm admin-password normal devadmin
just realm roles normal
```

Granting the administrator role gives `devadmin` ordinary moderator access immediately. For administrator actions, `devadmin` must also elevate in the client. Use `just realm admin-password normal devadmin` to set or rotate the **separate** administrator credential. Enter 15–128 characters twice at the masked terminal prompt. Never pass it on the command line or in chat. Changing role or rotating this credential invalidates prior elevation. Use `just realm revoke normal alice moderator` or `just realm revoke normal devadmin administrator` to remove privileges.

### Review reports privately

For the private queue and in-game actions, follow [moderation in the client](/termyra/moderation/). The commands below run on the installation host.

| Task | Installation command |
| --- | --- |
| Open queue and detail | `just realm reports normal` and `just realm report normal 42` |
| Warn | `just realm warn normal alice Respect other players` |
| Restrict sending | `just realm silence normal alice 24h Repeated spam` |
| Deny realm access | `just realm ban normal alice 7d Repeated harassment` |
| Lift restrictions | `just realm unsilence normal alice` or `just realm unban normal alice` |
| Review active restrictions and recent actions | `just realm restrictions normal` and `just realm history normal` |
| Close with a reason | `just realm resolve normal 42 Warning issued` or `just realm dismiss normal 42 Insufficient evidence` |

### Operate a live realm

```sh
just realm announce normal "Maintenance in 15 minutes"
just realm shutdown normal 15m "Scheduled maintenance"
just realm shutdown-cancel normal
```

The last line cancels a pending shutdown. Scheduling closes admission and sends countdown notices. Cancellation preserves any independent drain. At the deadline the realm stops and keeps a durable stop flag through automatic restarts. Run `just realm start normal` and check `just realm status normal`. Use `just realm enable normal` to reopen a drained realm. Expeditions resume from committed state.

Use `just realm kick normal alice REASON` to disconnect one player. Directory controls can prevent entry independently of the live realm.

### Data retention

The realm keeps at most 512 recent messages in memory for verification, for up to 30 minutes. Restart clears this evidence. Only submitted evidence persists with a report. Open reports remain until review. The realm removes closed reports after 90 days. Restrictions last until expiry or removal. Concluded actions and restrictions remain for 90 more days. Cleanup runs hourly or on `just realm cleanup normal`. Blocks remain until removed. Character retirement leaves account-level controls intact.

Protect backups and limit access to staff output. Cleanup does not change older backups. Restoring a database can restore earlier roles, credentials, reports, blocks and restrictions. Recheck them before reopening. Handle appeals outside the game through your public support address.

## Troubleshooting

Start with `just status`. If only one realm is affected, compare `just realm status west` and `just realm logs west` before interrupting anything else. If nobody can sign in, check the public route and `just logs accounts` first. Keep private diagnostics out of public reports.

| Symptom | What to check |
| --- | --- |
| Setup cannot start PostgreSQL | Confirm Docker is running, Compose is available and any configured DB_PORT is free. An existing `.env` needs a nonempty `POSTGRES_PASSWORD`. |
| Database authentication fails | Check for an exported URL override and use the password that initialized the volume. Editing `.env` alone cannot rotate an existing password. Preserve the volume. |
| Startup reports a ruleset mismatch | Restore the original binding or use a distinct ID for a separate realm. Migration-only startup skips the binding check. |
| Browser startup fails | Check ingress trust and HTTP status, JS and WASM MIME types, CSP, asset hashes and a fresh root request. Rebuild web or restore the previous complete image. |
| Verification mail is missing | Check registration policy and the configured provider. Request a fresh code after correcting delivery. |
| One realm is offline | Check administrative state, realm logs, database binding, private TLS and the public WSS route. Other realms should remain available. |
| Service certificate mismatch | Check `just pki status` and [verify the active identities](/termyra/certificates/#maintenance). Preserve the original issuer. |
