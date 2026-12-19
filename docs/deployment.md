# Deployment and operations

## Secure local stack

Use Node 24+, OpenSSL 3 and Docker Compose with Linux containers and reset support. From the checkout run `node scripts/setup.mjs --database-only` then `node scripts/stack.mjs up` for development with Mailpit. Full `just setup` also runs native migrations and installs WASM build tools. `just up` builds missing images and waits for health and registration. `just ca` copies the public development root. Protect the issuer private keys and avoid publishing the database or account and realm listeners. The Compose helper expects a local Docker engine with access to operator-owned bind mounts.

### Independent updates

`just build` builds one image per application without replacing running services. `just rebuild web` and `just rebuild accounts` replace a single application. `just rebuild realms` rolls the shared realm image across locally managed deployments. Drain affected realms before planned work. Use `just realm list` and `just realm drain frosthold`, wait for zero players, take `just realm backup frosthold` and run `just realm upgrade frosthold` followed by `just realm enable frosthold`. Rebuild and upgrade force recreation. Ordinary startup may reuse a container when only build attestations changed. If the image IDs differ, verification requires Docker to resolve the exact platform manifest with `docker image inspect --platform`. If Docker cannot verify that digest, drain and upgrade the affected realm before re-enabling it. Stop and start retain the permanent identity and all database state. See the [command reference](../scripts/README.md#core-services-and-independent-realms).

### Browser releases

Use `node scripts/stack.mjs rebuild web` after a source update on an existing installation. Plain up reuses local image tags. The web image builds the browser library with the locked Rust toolchain image and matching wasm-bindgen CLI. The runtime contains Nginx and static files. Docker builds need network access for cold caches. The host needs no Rust toolchain for the image build.

Keep the root document revalidated and the hashed assets immutable. Preserve application/wasm, gzip negotiation and the CSP allowing WASM compilation through `script-src 'self' 'wasm-unsafe-eval'`. Preserve frame, origin, form and connection restrictions. Use the configured WSS allowlist for remote endpoints. For [external Nginx](../config/docker/external-nginx.conf) keep those origins synchronized with the advertised realm directory.

Before replacing a web image record its digest and keep the previous tag. To roll back a compatible UI, restore the previous image reference and recreate only web. Confirm the root and referenced modules load over trusted HTTPS. Established realm sockets are independent of web. Reload to use the new bundle. A wire version change requires the [protocol compatibility procedure](../crates/protocol/AGENTS.md) before release.

### One upstream behind a public proxy

Keep bundled Caddy. Use the normal stack without --external. Keep the existing project name, credentials, SMTP settings, CA pin and realm identities. The public certificate belongs to the outer proxy. The following host and proxy LAN addresses are examples. Replace both addresses with the actual host interface and verified immediate peer.

```dotenv
PUBLIC_ORIGIN=https://termyra.voidmoose.net
HTTPS_PORT=443
EDGE_BIND=192.168.1.50
EDGE_HTTPS_PORT=8443
HTTP_PORT=off
TLS_ISSUER=internal
EDGE_TRUSTED_PROXIES=192.168.1.10/32
```

Remove duplicate assignments. HTTPS_PORT is the existing public port and in-container listener. Setup derives it when absent and rejects conflicts. EDGE_HTTPS_PORT overrides only the host publication. The private upstream is HTTPS at 192.168.1.50 port 8443. Require Host and TLS SNI termyra.voidmoose.net, certificate verification against the gateway root and a preserved Origin. Forward the entire site including /api/v1/ and WebSocket upgrades at /realms/SLUG/ws. Use the external HTTPS origin for accounts, links and browser access. Use wss://termyra.voidmoose.net/realms/normal/ws for a normal realm with the default route. Check existing independent endpoint overrides before migrating. Never expose the private service listeners.

Restrict the published port to the proxy in the host network firewall including Docker forwarding rules. Determine the actual source by correlating a controlled connection from the proxy with TCP peer metadata on the Caddy container network interface. Compare a direct test from another host. If NAT makes the peers indistinguishable, correct the routing or isolate ingress before enabling trust. Never trust a whole bridge or LAN to compensate. Default trust is empty. The outer proxy must replace untrusted forwarding data or append the observed source. Caddy uses [strict right-to-left parsing](https://caddyserver.com/docs/caddyfile/options#trusted-proxies-strict) and replaces the account forwarding header with a single resolved address. Setup generates EDGE_INGRESS_KEY for authenticated forwarding when trusted peers are enabled. Keep it private and synchronized between Accounts and Caddy. Public account writes reject missing, malformed or duplicate addresses and incorrect configured credentials.

With internal TLS, Caddy issues and renews a leaf for the public hostname. Its local issuer lives in the persistent ca volume under /data/caddy/pki/authorities/local. Run `just ca` after startup to export only root.crt to .runtime/development-root.crt. Compare its fingerprint with the upstream trust copy. Ordinary restarts and leaf renewal preserve the root. Back up the whole volume securely, preserve the Compose project name and plan a coordinated trust update for CA rotation. The independent service PKI in .runtime/pki verifies Caddy's private HTTPS connections. Its trust/ca.crt cannot verify the gateway. Native clients connecting through the public certificate use platform trust. Local route verification can connect directly to the private publication using public SNI, Host and Origin and the internal gateway root.

For direct development keep the defaults in [.env.example](../.env.example). For standalone public HTTPS set the public hostname, HTTPS_PORT=443, HTTP_PORT=80, an appropriate EDGE_BIND and a TLS_ISSUER contact email for automatic public issuance. Leave EDGE_HTTPS_PORT and EDGE_TRUSTED_PROXIES unset. Keep ACME challenges reachable. HTTP_PORT=off removes HTTP publication from the bundled Compose service.

Follow the [coordinated update](development.md#coordinated-update-and-rollback) for development. For an existing base installation using external SMTP, confirm vacancy and preserve the same backups before editing settings. Run these in order, stopping on error.

```sh
just realm list
node scripts/stack.mjs --base db-backup
# Update the network settings in .env here.
node scripts/setup.mjs --base
node scripts/setup.mjs --base --check
node scripts/stack.mjs --base rebuild accounts
node scripts/stack.mjs --base start caddy
node scripts/stack.mjs --base rebuild realms
node scripts/stack.mjs --base rebuild web
node scripts/stack.mjs --base status
just ca
```

Verify the private leaf name, chain and renewal, the expected LAN publication and absence of public HTTP on the host. From an independent client check HTTPS without a port, title and assets, registration links, cookie persistence, login, realm selection, WSS upgrade, reconnect and native play. Check for internal names in redirects, CSP and the realm directory. Confirm forwarding from distinct clients and rejection of spoofed sources in an isolated rehearsal. Local status alone cannot verify the public route.

### Operator-managed ingress

For deployment with external SMTP set SMTP_MODE=starttls and the [mail settings](configuration.md#account-email). Run `node scripts/setup.mjs --base` then `node scripts/stack.mjs --base --external up`. Use the same switches for subsequent stack operations. Omit --external for bundled Caddy. The core publishes no ports without an overlay. Attach the proxy to the private project bridge or provide private DNS and firewall-restricted routes to the upstreams. Publish only your public HTTPS listener and any HTTP listener needed for ACME. Set PUBLIC_ORIGIN to the exact HTTPS origin, including non-default port. Supply the public ingress certificate separately from the internal trust bundle.

The [tested Caddy configuration](../Caddyfile) uses accounts:8090, web:8080 and realm-SLUG:8080. Mount only the exported internal CA at /trust/ca.crt. Use [edge.sh](../config/docker/edge.sh) with the [ingress overlay](../compose.caddy.yaml) for the bundled configuration. For replacement ingress, public account writes require one normalized X-Forwarded-For address supplied by the private gateway. Overwrite client input and supply the configured private ingress credential if retained. The [Nginx routing example](../config/docker/external-nginx.conf) uses Docker DNS and requires this forwarding change. Adapt the resolver and public certificate paths, verify with `nginx -t` and reload. Both proxies preserve Origin, pass account cookies only to /api/v1/, and route WebSocket upgrades directly to /ws. Never publish /internal/, /ready or database sockets. Keep CSP connect-src restricted to self and explicitly authorized alternate WSS origins.

For a remote realm deploy the same realm image on its own network. Use its generated compose.json as a settings inventory. Transfer only that service's selected identity, realm.json, password and public internal trust bundle over a protected channel. Supply the remote database and account HTTPS addresses, require matching server names, and publish the private realm-SLUG DNS record for the proxy. Use private DNS aliases matching the provisioned SANs. Keep the provisioner, signing keys and Docker socket away from the public proxy. Across hosts, use the operator's deployment system for placement and replacement. Local Compose lifecycle commands manage one Docker engine.

### Native client

Install stable Rust and a native linker. Run `node scripts/dev.mjs cli` for the local Compose server. This copies its public CA automatically in internal TLS mode. For an independent workstation use the following commands. The first installs the client from this checkout.

```sh
cargo install --locked --path apps/client
termyra --server https://game.example.org --save-server
sud
```

For a private CA use `termyra --server https://game.lan:9443 --ca development-root.crt --save-server`. Omit --save-server for one run. A new explicit server takes precedence over the saved connection. The JSON stores only the HTTPS origin and optional absolute CA path under sud in APPDATA or XDG_CONFIG_HOME (default ~/.config on Linux). ACCOUNT_ORIGIN and ACCOUNT_CA are environment alternatives. Default TLS uses public roots. With Cargo alone use `cargo run --locked -p termyra-client -- --server https://game.example.org`.

### Remote deployment

For remote players use a resolvable public hostname and matching certificate. Keep EDGE_BIND separate from PUBLIC_ORIGIN. Use the operator email as TLS_ISSUER for bundled public ACME. Provide authenticated SMTP with verified STARTTLS. Test the public route from a client network with no private DNS or private trust. Use `node scripts/realm.mjs create frosthold normal_v1` to add a realm on the provisioner's engine. External private public-facing CAs can be supplied to Node via NODE_EXTRA_CA_CERTS.

## Database operations

`just db-status` shows connections. `just db-backup` writes a protected cluster dump. PostgreSQL uses SCRAM and hostssl for application connections. Each service connects to its own database with verify-full, and private bootstrap operations use the local socket inside the database container. The development overlay alone publishes the loopback port. Preserve the complete cluster, .env, .runtime and public CA volume together. Follow [issuer maintenance](pki.md).

### Database migrations

Before upgrading an existing installation, inventory its Compose project, volumes, registry identifiers and credentials. Schedule downtime, stop writers and stop PostgreSQL cleanly. Archive both data and ca volumes offline using read-only mounts that preserve ownership, together with private configuration, previous binaries and the operator directory. Protect, checksum and test these archives. Restore copies into a distinct project with separate ports, private image tags and no external delivery. Run setup and up there. Compare account, credential, character, item and save counts and row digests, both realm IDs and rulesets, and the original public root fingerprint. Restore a second copy with the previous version to rehearse rollback.

Keep the original project name for cutover. Stop the old stack using its original Compose file without deleting volumes. Run setup and up with the new files. The bootstrap imports the old Normal and Hardcore credentials and IDs once. Repeated startup uses the local bindings and the account registry. Embedded SQLx migrations run before serving. Keep traffic closed until health and identity checks pass. To roll back, stop all new writers, preserve the failed state, restore the synchronized archives into separate volumes with the previous configuration and binaries, verify the fingerprints and records, then switch traffic back. Reconcile writes before rollback if any users were admitted. Never reset an existing database or replace a missing CA to unblock startup.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Setup cannot start PostgreSQL | Confirm Docker is running, Compose is available and port 55432 is free. An existing `.env` needs a nonempty `POSTGRES_PASSWORD`. |
| Database authentication fails | Check for an exported URL override and use the password that initialized the volume. Editing `.env` alone cannot rotate an existing password. Preserve the volume. |
| Startup reports a ruleset mismatch | Restore the original binding or use a distinct ID for a separate realm. Migration-only startup skips the binding check. |
| Diagnostic browser connection fails | Follow the [isolated lifecycle procedure](testing/diagnostics.md). |
| The diagnostic session ends after five minutes | The v1 session has a five-minute receive timeout. Reconnect manually. |
| Browser startup fails | Check ingress trust and HTTP status, JS and WASM MIME types, CSP, asset hashes and a fresh root request. Rebuild web or restore the previous complete image. |
| WASM tools missing | Run `node scripts/web.mjs check` then `node scripts/web.mjs setup` under the active stable toolchain. |
| Account requests are stale | Run `just generate` and review the Rust changes. |



See [operator configuration and adding realms](configuration.md) and [daily work](development.md). When switching from the old edge use the migration paragraph under Independent updates once. Routine replacements preserve the project and persistent volumes.

## Termyra installation identity

Compose defaults to `termyra` regardless of checkout name. Explicit COMPOSE_PROJECT_NAME overrides still apply. Default volumes are `termyra_data` and `termyra_ca`. Generated projects use `termyra-r-<slug>`. Fresh PostgreSQL roles and databases use `termyra_accounts` and `termyra_<slug>` with dashes normalized to underscores. Preserve .env, .runtime, both trust domains and backups together.

These names target fresh installations. Do not apply setup to an older populated SUD installation. A project override alone cannot migrate role names, verified database bindings or trust. Restore historical backups with matching software and identifiers in isolation before planning a migration. The native connection path `sud/connection.json` retains saved endpoints. Native system credentials migrate to `termyra.account`.

## Image identity

Follow the [upgrade order and release workflow](development.md#coordinated-update-and-rollback). The standard build passes revision and matching component tags without copying Git data. OCI title, version and revision identify each application. There is no canonical source URL configured. Direct Docker builds without build arguments can show unknown labels. Use `docker image inspect IMAGE_ID` to verify a specific immutable image. For future authorized releases give verified images separate immutable names such as termyra-web:0.3.0, termyra-realm:0.3.0 and termyra-accounts:0.1.1. Record digests and never reuse published versions.

`just status` reads the images of running containers independently, including each local realm. Health is separate from version differences. Older images may show unknown. `just rebuild web`, `just rebuild accounts` and `just rebuild realms` replace their respective local groups. Independently hosted realms follow their own maintenance windows. Refresh directory data after replacement. Clients use protocol support for admission and commands, including when application versions differ.
