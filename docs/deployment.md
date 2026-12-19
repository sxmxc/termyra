# Deployment and operations

## Secure local stack

Install just, Node 24+, OpenSSL 3 and Docker Compose with Linux containers and `!reset` support. Configure [.env](../.env.example) or use local defaults. Run `just setup`, `just up`, then `just status`. Setup preserves existing secrets and identities and uses the installed application images for migrations, building missing backend images as needed. Each service applies any remaining migrations before serving. Container builds supply Rust and WASM tooling.

For direct access leave EDGE_TRUSTED_PROXIES empty. For private HTTPS trust the verified public root from `just ca`. For public ACME use a reachable domain, the contact email in TLS_ISSUER and suitable ports. SMTP_MODE defaults to Mailpit. For authenticated delivery set SMTP_MODE=starttls and the [relay settings](configuration.md#account-email). DB_PORT=off disables loopback database publication independently of mail.

After settings changes use `just setup` and `just up`. Keep the same Docker context and project. Startup reconciles published ports, Caddy, Accounts, web and every managed realm. `just restart` keeps current settings and images. `just down` preserves volumes. Inspect `just logs` and `just status` even with invalid pending configuration. For coordinated updates use the [upgrade sequence](development.md#coordinated-update-and-rollback).

### Independent updates

`just rebuild` builds and replaces all applications. `just build` builds one image per application without replacing running services. `just rebuild web` and `just rebuild accounts` replace a single application. `just rebuild realms` rolls the shared realm image across locally managed deployments. Drain affected realms before planned work. Use `just realm list` and `just realm drain frosthold`, wait for zero players, take `just realm backup frosthold` and run `just realm upgrade frosthold` followed by `just realm enable frosthold`. Rebuild and upgrade force recreation. Ordinary startup may reuse a container when only build attestations changed. If the image IDs differ, verification requires Docker to resolve the exact platform manifest with `docker image inspect --platform`. If Docker cannot verify that digest, drain and upgrade the affected realm before re-enabling it. Stop and start retain the permanent identity and all database state. See the [command reference](../scripts/README.md#core-services-and-independent-realms).

### Browser releases

Use `just rebuild web` after a source update on an existing installation. Plain up reuses local image tags. The web image builds the browser library with the locked Rust toolchain image and matching wasm-bindgen CLI. The runtime contains Nginx and static files. Docker builds need network access for cold caches. The host needs no Rust toolchain for the image build.

Keep the root document revalidated and the hashed assets immutable. Preserve application/wasm, gzip negotiation and the CSP allowing WASM compilation through `script-src 'self' 'wasm-unsafe-eval'`. Preserve frame, origin, form and connection restrictions. Use the configured WSS allowlist for remote endpoints.

Before replacing a web image record its digest and keep the previous tag. To roll back a compatible UI, restore the previous image reference and recreate only web. Confirm the root and referenced modules load over trusted HTTPS. Established realm sockets are independent of web. Reload to use the new bundle. A wire version change requires the [protocol compatibility procedure](../crates/protocol/AGENTS.md) before release.

### One upstream behind a public proxy

Route the full site through bundled Caddy. Keep the existing project name, credentials, SMTP settings, CA pin and realm identities. The public certificate belongs to the outer proxy. In this example the proxy reaches Caddy at 172.30.0.22 on port 8443. Set EDGE_TRUSTED_PROXIES to the verified immediate peer, keeping the existing value when already configured.

```dotenv
PUBLIC_ORIGIN=https://termyra.voidmoose.net
HTTPS_PORT=443
EDGE_BIND=172.30.0.22
EDGE_HTTPS_PORT=8443
HTTP_PORT=off
TLS_ISSUER=internal
# Keep EDGE_TRUSTED_PROXIES set to the actual upstream peer seen by Caddy.
```

Remove duplicate assignments. HTTPS_PORT is the existing public port and in-container listener. Setup derives it when absent and rejects conflicts. EDGE_HTTPS_PORT overrides only the host publication. Require Host and TLS SNI termyra.voidmoose.net, certificate verification against the gateway root and a preserved Origin. Forward the entire site including /api/v1/ and WebSocket upgrades at /realms/SLUG/ws. Use the external HTTPS origin for accounts, links and browser access. Use wss://termyra.voidmoose.net/realms/normal/ws for a normal realm with the default route. Never expose the private service listeners.

Restrict the published port to the proxy in the host network firewall including Docker forwarding rules. Determine the actual source by correlating a controlled connection from the proxy with TCP peer metadata on the Caddy container network interface. Compare a direct test from another host. If NAT makes the peers indistinguishable, correct the routing or isolate ingress before enabling trust. Never trust a whole bridge or LAN to compensate. Default trust is empty. The outer proxy must replace untrusted forwarding data or append the observed source. Caddy uses [strict right-to-left parsing](https://caddyserver.com/docs/caddyfile/options#trusted-proxies-strict) and replaces the account forwarding header with a single resolved address. Accounts accepts the single address for public writes only from the Caddy service address on the private Docker network. Missing, duplicate and malformed addresses fail closed. Keep control of this bridge and its DNS limited to the operator. Native development trusts the local host.

With internal TLS, Caddy issues and renews a leaf for the public hostname. Its local issuer lives in the persistent ca volume under /data/caddy/pki/authorities/local. Run `just ca` after startup to export only root.crt to .runtime/caddy-root.crt. Compare its fingerprint with the upstream trust copy. Ordinary restarts and leaf renewal preserve the root. Back up the whole volume securely, preserve the Compose project name and plan a coordinated trust update for CA rotation. The independent service PKI in .runtime/pki verifies Caddy's private HTTPS connections. Its trust/ca.crt cannot verify the gateway. Native clients connecting through the public certificate use platform trust. Local route verification can connect directly to the private publication using public SNI, Host and Origin and the internal gateway root.

Verify the private leaf name, chain and renewal, the expected LAN publication and absence of public HTTP on the host. From an independent client check HTTPS without a port, title and assets, registration links, cookie persistence, login, realm selection, WSS upgrade, reconnect and native play. Check for internal names in redirects, CSP and the realm directory. Confirm forwarding from distinct clients and rejection of spoofed sources in an isolated rehearsal. Local status alone cannot verify the public route.

### Private service routing

Caddy verifies Accounts, web and realm service certificates against the private trust bundle. Keep the service listeners private. Only public account API paths, static assets and validated realm WebSocket routes belong on the gateway.

For a remote realm deploy the same realm image on its own network. Use its generated compose.json as a settings inventory. Transfer only that service's selected identity, realm.json, password and public internal trust bundle over a protected channel. Supply the remote database and account HTTPS addresses, require matching server names, and publish the private realm-SLUG DNS record for the proxy. Use private DNS aliases matching the provisioned SANs. Keep the provisioner, signing keys and Docker socket away from the public proxy. Across hosts, use the operator's deployment system for placement and replacement. Local Compose lifecycle commands manage one Docker engine.

### Native client

Install stable Rust and a native linker. Run `just cli` for the configured public origin. A direct internal issuer uses the exported Caddy root automatically. A public endpoint behind a proxy uses platform trust. Explicit ACCOUNT_ORIGIN and ACCOUNT_CA overrides take precedence. For an independent workstation use the following commands. The first installs the client from this checkout.

```sh
cargo install --locked --path apps/client
termyra --server https://game.example.org --save-server
termyra
```

For a private CA use `termyra --server https://game.lan:9443 --ca caddy-root.crt --save-server`. Omit --save-server for one run. A new explicit server takes precedence over the saved connection. The JSON stores only the HTTPS origin and optional absolute CA path under sud in APPDATA or XDG_CONFIG_HOME (default ~/.config on Linux). ACCOUNT_ORIGIN and ACCOUNT_CA are environment alternatives. Default TLS uses public roots. With Cargo alone use `cargo run --locked -p termyra-client -- --server https://game.example.org`.

### Remote deployment

For remote players use a resolvable public hostname and matching certificate. Keep EDGE_BIND separate from PUBLIC_ORIGIN. Use the operator email as TLS_ISSUER for bundled public ACME. Use authenticated STARTTLS for real email delivery. Test the public route from a client network with no private DNS or private trust. Use `just realm create frosthold normal_v1` to add a realm on the provisioner's engine. External private public-facing CAs can be supplied to Node via NODE_EXTRA_CA_CERTS.

## Database operations

`just db-status` shows connections. `just db-backup` writes a protected cluster dump. PostgreSQL uses SCRAM and hostssl for application connections. Each service connects to its own database with verify-full, and private bootstrap operations use the local socket inside the database container. DB_PORT selects optional loopback publication. Preserve the complete cluster, .env, .runtime and public CA volume together. Follow [issuer maintenance](pki.md).

### Database migrations

For a schema migration or recovery rehearsal, inventory its Compose project, volumes, registry identifiers and credentials. Schedule downtime, stop writers and stop PostgreSQL cleanly. Archive both data and ca volumes offline using read-only mounts that preserve ownership, together with private configuration, previous binaries and the operator directory. Protect, checksum and test these archives. Restore copies into a distinct project with separate ports, private image tags and no external delivery. Run setup and up there. Compare account, credential, character, item and save counts and row digests, all realm IDs and rulesets, and the original public root fingerprint. Restore a second copy with the previous version to rehearse rollback.

Keep the original project name for cutover. Use the coordinated update above. The bootstrap imports the old Normal and Hardcore credentials and IDs once. Repeated startup uses the local bindings and the account registry. Embedded SQLx migrations run before serving. Keep traffic closed until health and identity checks pass. To roll back, stop all new writers, preserve the failed state, restore the synchronized archives into separate volumes with the previous configuration and binaries, verify the fingerprints and records, then switch traffic back. Reconcile writes before rollback if any users were admitted. Never reset an existing database or replace a missing CA to unblock startup.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Setup cannot start PostgreSQL | Confirm Docker is running, Compose is available and any configured DB_PORT is free. An existing `.env` needs a nonempty `POSTGRES_PASSWORD`. |
| Database authentication fails | Check for an exported URL override and use the password that initialized the volume. Editing `.env` alone cannot rotate an existing password. Preserve the volume. |
| Startup reports a ruleset mismatch | Restore the original binding or use a distinct ID for a separate realm. Migration-only startup skips the binding check. |
| Diagnostic browser connection fails | Follow the [isolated lifecycle procedure](testing/diagnostics.md). |
| The diagnostic session ends after five minutes | The v1 session has a five-minute receive timeout. Reconnect manually. |
| Browser startup fails | Check ingress trust and HTTP status, JS and WASM MIME types, CSP, asset hashes and a fresh root request. Rebuild web or restore the previous complete image. |
| WASM tools missing | Run `node scripts/web.mjs check` then `node scripts/web.mjs setup` under the active stable toolchain. |
| Account requests are stale | Run `just generate` and review the Rust changes. |



See [operator configuration and adding realms](configuration.md) and [daily work](development.md). Routine replacements preserve the project and persistent volumes.

## Termyra installation identity

Compose defaults to `termyra` regardless of checkout name. Explicit COMPOSE_PROJECT_NAME overrides still apply. Default volumes are `termyra_data` and `termyra_ca`. Generated projects use `termyra-r-<slug>`. Fresh PostgreSQL roles and databases use `termyra_accounts` and `termyra_<slug>` with dashes normalized to underscores. Preserve .env, .runtime, both trust domains and backups together.

These names target fresh installations. Do not apply setup to an older populated SUD installation. A project override alone cannot migrate role names, verified database bindings or trust. Restore historical backups with matching software and identifiers in isolation before planning a migration. The native connection path `sud/connection.json` retains saved endpoints. Native system credentials migrate to `termyra.account`.

## Image identity

Follow the [upgrade order and release workflow](development.md#coordinated-update-and-rollback). The standard build passes revision and matching component tags without copying Git data. OCI title, version and revision identify each application. There is no canonical source URL configured. Direct Docker builds without build arguments can show unknown labels. Use `docker image inspect IMAGE_ID` to verify a specific immutable image. For future authorized releases give verified images separate immutable names such as termyra-web:0.3.0, termyra-realm:0.3.0 and termyra-accounts:0.1.1. Record digests and never reuse published versions.

`just status` reads the images of running containers independently, including each local realm. Health is separate from version differences. Older images may show unknown. `just rebuild web`, `just rebuild accounts` and `just rebuild realms` replace their respective local groups. Independently hosted realms follow their own maintenance windows. Refresh directory data after replacement. Clients use protocol support for admission and commands, including when application versions differ.
