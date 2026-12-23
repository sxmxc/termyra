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
| Restart | `just restart` | Interrupts connections and keeps existing settings and images. |
| Stop the installation | `just down` | Removes containers and networks. Database and CA volumes survive. Treat Mailpit messages as disposable. |

## Accounts and realms

Set [registration policy and mail delivery](/termyra/configuration/#account-email) before inviting players. Use `just account invite` privately and `just account revoke 42` with the printed ID.

Use `just realm list` to check names, administrative state and availability. To add a Normal realm, run `just realm create west normal_v1`. Check `just realm status west` and verify that players can join through the advertised address. Preserve the new identity in your [backups](/termyra/backups/).

For planned maintenance run `just realm drain west`, wait for zero players and run `just realm backup west`. Use `just realm stop west` and `just realm start west` to interrupt only that realm. Verify health and registration before `just realm enable west`. For image changes follow [independent updates](/termyra/updates/#independent-updates).

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Setup cannot start PostgreSQL | Confirm Docker is running, Compose is available and any configured DB_PORT is free. An existing `.env` needs a nonempty `POSTGRES_PASSWORD`. |
| Database authentication fails | Check for an exported URL override and use the password that initialized the volume. Editing `.env` alone cannot rotate an existing password. Preserve the volume. |
| Startup reports a ruleset mismatch | Restore the original binding or use a distinct ID for a separate realm. Migration-only startup skips the binding check. |
| Browser startup fails | Check ingress trust and HTTP status, JS and WASM MIME types, CSP, asset hashes and a fresh root request. Rebuild web or restore the previous complete image. |
| Verification mail is missing | Check registration policy and the configured provider. Request a fresh code after correcting delivery. |
| One realm is offline | Check administrative state, realm logs, database binding, private TLS and the public WSS route. Other realms should remain available. |
| Service certificate mismatch | Check `just pki status` and [verify the active identities](/termyra/certificates/#maintenance). Preserve the original issuer. |
