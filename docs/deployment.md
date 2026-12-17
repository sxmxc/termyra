# Deployment and operations

## Secure local stack

Use Node.js 24 and recent Docker Compose with Linux containers and support for YAML reset tags. Run from the root in PowerShell or a Linux shell. Setup generates secrets, explicitly selects the development files for setup, provisions roles and checks isolation. The first build downloads the pinned build images and locked dependencies. The host needs neither Caddy nor Rust for browser play. The account and realm images copy the distribution CA bundle from the pinned Rust builder. Native service hosts also need a system CA bundle because reqwest initializes platform trust when creating its HTTP client, including for readiness checks.

```sh
node scripts/setup.mjs --database-only
node scripts/setup.mjs --check
docker compose -f compose.yaml -f compose.dev.yaml up -d --build --wait
node scripts/dev.mjs ca
```

Verify the SHA-256 fingerprint of `target/development-root.crt` with the operator. Trust only this public root in a dedicated development browser profile. Never copy the CA private key. Open [the game](https://localhost:8443/) and [Mailpit](http://127.0.0.1:8025/). Keep both -f arguments for development updates and shutdown. Use `docker compose -f compose.yaml -f compose.dev.yaml down` to stop. Plain `docker compose up -d --build` runs the base stack with external SMTP. Preserve the data and ca volumes with the matching ignored .env. Setup preserves standard legacy passwords, refuses conflicts and verifies logins before removing matching old service files. Back up existing configuration and databases first. Do not copy blank example secrets over working values.

### Independent updates

For migration, stop the old edge service using the previous Compose files before starting Caddy on the same ports. Keep the project name, .env, data and ca volumes. Never use down -v for an upgrade. Compare the public CA fingerprint and known login before and after. Plan a reconnect when replacing ingress.

Use these commands after base setup. For development replace each `docker compose` with `docker compose -f compose.yaml -f compose.dev.yaml`.

```sh
docker compose up -d --build
docker compose up -d --build --no-deps web
docker compose up -d --build --no-deps accounts
docker compose up -d --build --no-deps normal
docker compose up -d --no-deps hardcore
docker compose ps
docker compose logs --tail 100 web
```

Normal and Hardcore use the same sud-realm:local tag. Rebuilding Normal leaves the running Hardcore container on its old image until the last update command. Compose names the other application images by project (sud-web and sud-accounts here). Caddy reads mounted configuration on startup. Replace only caddy for ingress changes. Mailpit belongs to the development overlay. Optional SMTP_MODE must match the selected stack (mailpit for development, starttls for base). Omit it to switch stacks without editing .env.

### Operator-managed ingress

After provisioning, run `docker compose up -d --build db accounts normal hardcore web` and attach your trusted proxy to the private network. Supply public DNS, trusted certificates with renewal, HTTP redirection and the exact PUBLIC_ORIGIN. Clients verify HTTPS and WSS. Use authenticated TLS for upstream hops outside an isolated trusted bridge. Restrict direct access and overwrite untrusted forwarding headers. Preserve Host and Origin. Re-resolve service DNS on new connections.

Mirror [Caddyfile](../Caddyfile) including CSP with explicit WSS origins, nosniff and no-referrer. Forward only /api/v1/* to accounts:8090 unchanged with a 4096-byte body limit, retaining cookies and request headers. Keep internal redemption and renewal private. Forward GET WebSocket upgrades on /realms/normal/ws and /realms/hardcore/ws to /ws on normal:8080 and hardcore:8080 respectively. Preserve Upgrade and Connection, support long-lived sockets and strip Cookie and Authorization. Match advertised WSS overrides and origin checks at each external realm. Send remaining static requests to web:8080 without credentials and preserve cache headers. Avoid logging secrets or caching API responses. See [ADR 005](../docs/decisions/005-deployment.md).

### Native client

Install stable Rust and a native linker. Run `node scripts/dev.mjs cli` for the local Compose server. This copies its public CA automatically in internal TLS mode. For an independent workstation use the following commands. The first installs the client from this checkout.

```sh
cargo install --locked --path apps/cli
sud --server https://game.example.org --save-server
sud
```

For a private CA use `sud --server https://game.lan:9443 --ca development-root.crt --save-server`. Omit --save-server for one run. A new explicit server takes precedence over the saved connection. The JSON stores only the HTTPS origin and optional absolute CA path under sud in APPDATA or XDG_CONFIG_HOME (default ~/.config on Linux). ACCOUNT_ORIGIN and ACCOUNT_CA are environment alternatives. Default TLS uses public roots. With Cargo alone use `cargo run --locked -p cli -- --server https://game.example.org`.

### Remote deployment

1. For private development run the local setup on the server. For the base stack copy .env.example to .env on a clean host, supply SMTP settings and run `node scripts/setup.mjs --base` then `node scripts/setup.mjs --base --check`. This provisions the private database alone. Stop the development overlay before switching to base. Keep the same project, .env secrets and volumes.
2. Set PUBLIC_ORIGIN to the exact URL players use, such as https://game.lan:9443 or https://192.0.2.5:9443. Set HTTPS_PORT to 9443 and EDGE_BIND to the server interface address. Restrict access to intended players. Use a resolvable DNS name or the certificate's exact IPv4 address. The edge checks the port and uses this host for TLS clients that omit the server name. For private trust transfer the public root securely. Access development mail from the workstation using `ssh -L 8025:127.0.0.1:8025 user@game.lan` and the local Mailpit URL.
3. For a public domain use https://game.example.org, HTTPS_PORT=443, HTTP_PORT=80 and TLS_ISSUER set to the ACME contact email. Configure DNS, firewall and authenticated SMTP. Run `docker compose up -d --build --wait`. Behind an upstream proxy preserve Host, Origin and WebSocket upgrades. Forward HTTPS with verified SNI to Caddy on the canonical port, restrict ingress to the proxy and arrange certificate challenge forwarding or explicitly trusted private upstream TLS. Use the public URL on both clients.
4. To change a host or port, update the origin and matching listener settings, then repeat the appropriate base or development up command without --build. Check /api/v1/ready and both realms. Never expose the internal databases, redemption API or mail catcher.



## Database operations

Back up before changing credentials, applying migrations or replacing infrastructure. Quiesce writers for a consistent cross-database cut. Development operators can use `just db-status` and `just db-backup`. The private dump includes password verifiers and user data. Protect the directory with restrictive ACLs, encrypt off-host copies and keep the matching .env and separate protected snapshots of CA storage. A .partial file is incomplete. For base deployments run pg_dumpall as the cluster owner using a secure binary-safe output stream. Keep retention and restoration drills independent of the application host.

Restore first to a clean isolated compatible PostgreSQL cluster with a different bootstrap administrator. Inspect trusted SQL and existing roles before using psql -X with ON_ERROR_STOP. Resolve ownership collisions explicitly. Restore certificates and environment separately. Verify counts, role isolation, login, bindings and CA fingerprint before switching traffic. Preserve the previous cluster for rollback. Never replay over live data.

Apply ordered migrations from migrations/ and crates/accounts/migrations separately. Test fresh and populated upgrades, then repeat. Start compatible writers first and delay incompatible removals until old readers retire. Deploy realms before clients using new character commands. Migrate via native launchers or `docker compose run --rm --no-deps normal migrate` with the intended image and running db. Repeat for accounts and each realm. Startup applies migrations too. Roll back to compatible images or restore the rehearsed snapshot if the schema cannot be read.

### Database migrations

```sh
node scripts/dev.mjs normal migrate
```

This optional command validates the realm configuration, applies embedded migrations and exits before realm registration. Normal startup also applies migrations. Use a regular server start to check an existing realm binding.


## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Setup cannot start PostgreSQL | Confirm Docker is running, Compose is available and port 55432 is free. An existing `.env` needs a nonempty `POSTGRES_PASSWORD`. |
| Database authentication fails | Check for an exported URL override and use the password that initialized the volume. Editing `.env` alone cannot rotate an existing password. Preserve the volume. |
| Startup reports a ruleset mismatch | Restore the original binding or use a distinct ID for a separate realm. Migration-only startup skips the binding check. |
| Diagnostic browser connection fails | Check server readiness and use the documented HTTP origin on port 5173. The server accepts browser origins at localhost or 127.0.0.1 on that port. |
| The diagnostic session ends after five minutes | The v1 session has a five-minute receive timeout. Reconnect manually. |
| Generated types are stale | Follow the [protocol change procedure](../crates/protocol/AGENTS.md) to regenerate and review the declarations. |



See [operator configuration and adding realms](configuration.md) and [daily work](development.md). When switching from the old edge use the migration paragraph under Independent updates once. Routine replacements preserve the project and persistent volumes.
