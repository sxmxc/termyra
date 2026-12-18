# Daily development

From the root run `just` for discovery and `just --show rebuild` to inspect a recipe. Install OpenSSL 3, Node 24+, rustup, stable Rust with linker, rustfmt and Clippy, Docker Compose with Linux containers and !reset, and just. See [browser-only setup](deployment.md#secure-local-stack) for the smaller play-only installation.

## Container workflow

1. On first checkout use `just doctor` to inventory prerequisites. Missing .env is expected. Run `just setup` once, and again for reconciliation or lockfile installs. It starts db and Mailpit, verifies service credentials and applies migrations. Preserve existing .env and volumes. Run `node scripts/setup.mjs --check` for read-only validation.
2. After a reboot run `just doctor`, `just up`, `just status`. Up waits for container health, builds absent application images and reconciles configuration. Use `just ca` to obtain the public trust root and `just cli` for native play. Use [player instructions](playing.md) for browser and mail.
3. Use `just logs accounts` or `just realm-logs normal`. Omit the service for core services. Ctrl+C stops following. Check db health with `just db-status`. Fix the first failing service. Restore a protected configuration backup on validation failure and resolve port conflicts before retrying. Never rotate passwords by editing .env alone.
4. `just restart` reuses existing containers. Check status until healthy. `just build` updates tags only. `just rebuild` builds and replaces web, accounts and all directory realms, waits and checks running image IDs. Limit interruption with `just rebuild accounts`, `just rebuild web` or `just rebuild realms`. The latter builds once and replaces every realm using that tag. Active connections to replaced services can drop.
5. `just down` explicitly removes the development containers and network. Database and CA volumes remain. Store backups separately. See [operations](deployment.md) for recovery and base deployment.

Use `just start web` or `just stop web` for individual core services. `just realm-create frosthold normal_v1` creates an independent deployment. Refresh the realm list in either client. Inspect `just realm-status frosthold` and `just realm-logs frosthold`. For planned maintenance drain, wait for players, then stop, upgrade or restart that deployment. See the [lifecycle commands](../scripts/README.md#core-services-and-independent-realms). Keep .runtime and the internal CA pin with your backups. Enable [scheduled renewal](pki.md#maintenance).

## Iterative workflow

Use a trusted private development host. The browser upstream serves compiled static assets. Keep access limited to developers and use internal TLS. Choose this workflow instead of running competing service processes on the same ports. To switch deliberately from containers run `just down`, then `just setup`. Leave db and Mailpit running. Install Caddy 2.11 on the host.

Run each in its own terminal with the same listener overrides, if any.

```sh
just dev-accounts
just dev-realm normal
just dev-realm hardcore
just dev-web
just dev
```

The last command expands the current bindings into native loopback routes for Caddy. Restart that native proxy after adding a binding. The container proxy discovers new routes automatically. The private static server listens on 127.0.0.1:8091 by default. Open PUBLIC_ORIGIN over HTTPS for accounts and WSS. Caddy verifies upstream TLS. Native Caddy has its own storage. Locate the data directory with `caddy environ` privately, verify pki/authorities/local/root.crt and trust it in the browser. For the CLI use [just cli with a custom origin and CA](../scripts/README.md#just-cli) or `node scripts/dev.mjs cli --server https://localhost:8443 --ca path/to/root.crt` with actual origin and public root. The Compose CA command applies only to container ingress.

Ctrl+C stops a foreground process. Restart affected native services after source changes and reconnect after realm restarts.

For SSH, run commands on the service host. Tunnel HTTPS and mail with `ssh -L 8443:127.0.0.1:8443 -L 8025:127.0.0.1:8025 user@host` for a localhost origin at those ports. For a separate workstation on a private network use the [remote procedure](deployment.md#remote-deployment), matching browser and CLI origin, DNS, binding, certificate and advertised WSS endpoints. Keep db, mail and the static upstream private. Use [configuration](configuration.md) for listener, upstream and service URL overrides. Use protected authenticated links across hosts.

## Change impact

Generate only where indicated. Commands below use just unless prefixed with another executable. Select relevant cases from [verification](testing/checks.md).

| Edit | Iterative | Container action | Evidence |
| --- | --- | --- | --- |
| Shared client or browser adapter | build-web and reload | rebuild web | test-cli and test-web |
| CSS or HTML | build-web and reload | rebuild web | inspect affected width and zoom, keyboard focus |
| CLI Rust | cli or explicit native target | local Cargo rebuild only | test-cli FILTER, affected PTY interaction |
| Account Rust | restart dev-accounts | rebuild accounts | test-accounts FILTER, test-integration accounts FILTER for storage |
| Realm Rust | restart dev-realm normal | rebuild realms | test-server FILTER, or cargo test --locked -p server closed_configuration |
| Shared model or protocol | test-protocol for wire edits, restart consumers | rebuild affected apps, realms before clients | check, test-protocol FILTER, affected decoders and compatibility |
| Engine Rust | test-engine then restart realms | rebuild realms | deterministic and rejected commands |
| Character JSON | test-content then restart realms | rebuild realms | validate tree and pinned releases per [authoring](../content/README.md) |
| New realm | provision a binding, then restart the native proxy | realm-create SLUG RULESET | check registry, verified upgrade and both clients |
| Existing identity | restore the original binding or plan an explicit migration | drain and back up before changes | verify account registry, database ownership and saved ruleset |
| Ordered migrations | db-backup then db-migrate, restart owner | rebuild owner after upgrade rehearsal | test-integration on disposable prior and clean schemas |
| Caddyfile or edge.sh | restart native proxy for Caddyfile | docker compose -f compose.yaml -f compose.dev.yaml -f compose.caddy.yaml up -d --force-recreate --no-deps --wait caddy | TLS, redirects and socket routing |
| .env | setup --check via Node, relaunch consumers | up recreates changed environment | doctor and relevant origin or credential checks |
| Dockerfile | no native update | rebuild affected scope | status, image check and relevant deployment probes |
| Compose | review resolved names privately | up, rebuild for build inputs | status, affected isolation or outage probes |
| Account API | generate-accounts, restart consumers | rebuild accounts and web, rebuild CLI locally | check and affected clients against HTTP |

Use `just check-full` for combined local coverage when justified. Linux journeys and deployment remain explicit. See [command reference](../scripts/README.md).

The [private PKI commands](pki.md) require OpenSSL 3. Keep deployment state outside target and source control.

## Shared client iteration

Run `node scripts/web.mjs setup` once when upgrading a checkout or changing Rust toolchains. It installs the wasm32-unknown-unknown target and a matching wasm-bindgen CLI. Use `node scripts/web.mjs check` to diagnose a missing target or tool. See the [command reference](../scripts/README.md#just-build-web).

Edit the shared views and controllers under apps/cli/src/accounts. `just cli` rebuilds and runs the terminal. `just build-clients` builds the release binary and browser assets without launching services. For Compose, run `just rebuild web` and refresh the public root. In the foreground workflow leave `just dev-web` running, use `just build-web` in another terminal and refresh. Browser code is loaded once per page. Return to character selection before switching targets. See [controls](playing.md).

## Termyra visual checks

Use `just check` for formatting and documentation, `just test-web` for the optimized browser artifact and `node scripts/check.mjs --social` for the [paired capture procedure](testing/checks.md). Run `just review` for the full account and solo journey. Use `just up` for the fresh development installation after setup. The explicit project default survives a directory rename.
