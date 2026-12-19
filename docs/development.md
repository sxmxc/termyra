# Daily development

From the root run `just` for discovery and `just --show rebuild` to inspect a recipe. Install OpenSSL 3, Node 24+, rustup, stable Rust with linker, rustfmt and Clippy, Docker Compose with Linux containers and !reset, and just. See [browser-only setup](deployment.md#secure-local-stack) for the smaller play-only installation.

## Container workflow

1. On first checkout use `just doctor` to inventory prerequisites. Missing .env is expected. Run `just setup` once, and again for reconciliation or lockfile installs. It starts db and Mailpit, verifies service credentials and applies migrations. Preserve existing .env and volumes. Run `node scripts/setup.mjs --check` for read-only validation.
2. After a reboot run `just doctor`, `just up`, `just status`. Up waits for container health, builds absent application images and reconciles configuration. Use `just ca` to obtain the public trust root and `just cli` for native play. Use [player instructions](playing.md) for browser and mail.
3. Use `just logs accounts` or `just realm logs normal`. Omit the service for core services. Ctrl+C stops following. Check db health with `just db-status`. Fix the first failing service. Restore a protected configuration backup on validation failure and resolve port conflicts before retrying. Never rotate passwords by editing .env alone.
4. `just restart` reuses existing containers. Check status until healthy. `just build` updates tags only. `just rebuild` builds and replaces web, accounts and all directory realms, waits and verifies running images. Limit interruption with `just rebuild accounts`, `just rebuild web` or `just rebuild realms`. The latter builds once and forces replacement of every vacant configured realm even after a cached build. It stops before building if a realm has connected players. Active connections to replaced services can drop.
5. `just down` explicitly removes the development containers and network. Database and CA volumes remain. Store backups separately. See [operations](deployment.md) for recovery and base deployment.

Use `just start web` or `just stop web` for individual core services. `just realm create frosthold normal_v1` creates an independent deployment. Refresh the realm list in either client. Inspect `just realm status frosthold` and `just realm logs frosthold`. For planned maintenance drain, wait for players, then stop, upgrade or restart that deployment. See the [lifecycle commands](../scripts/README.md#core-services-and-independent-realms). Keep .runtime and the internal CA pin with your backups. Enable [scheduled renewal](pki.md#maintenance).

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
| Shared client or browser adapter | build-web and reload | rebuild web | test cli and verify wasm |
| CSS or HTML | build-web and reload | rebuild web | inspect affected width and zoom, keyboard focus |
| CLI Rust | cli or explicit native target | local Cargo rebuild only | test cli FILTER, affected PTY interaction |
| Account Rust | restart dev-accounts | rebuild accounts | test accounts FILTER, test-integration accounts FILTER for storage |
| Realm Rust | restart dev-realm normal | rebuild realms | test-integration server FILTER, or cargo test --locked -p termyra-server closed_configuration |
| Shared model or protocol | test protocol for wire edits, restart consumers | rebuild affected apps, realms before clients | check, test protocol FILTER, affected decoders and compatibility |
| Engine Rust | test engine then restart realms | rebuild realms | deterministic and rejected commands |
| Character JSON | test content then restart realms | rebuild realms | validate tree and pinned releases per [authoring](../content/README.md) |
| New realm | provision a binding, then restart the native proxy | realm create SLUG RULESET | check registry, verified upgrade and both clients |
| Existing identity | restore the original binding or plan an explicit migration | drain and back up before changes | verify account registry, database ownership and saved ruleset |
| Ordered migrations | db-backup then db-migrate, restart owner | rebuild owner after upgrade rehearsal | test-integration on disposable prior and clean schemas |
| Caddyfile or edge.sh | restart native proxy for Caddyfile | docker compose -f compose.yaml -f compose.dev.yaml -f compose.caddy.yaml up -d --force-recreate --no-deps --wait caddy | TLS, redirects and socket routing |
| .env | setup --check via Node, relaunch consumers | up recreates changed environment | doctor and relevant origin or credential checks |
| Dockerfile | no native update | rebuild affected scope | status, image check and relevant deployment probes |
| Compose | review resolved names privately | up, rebuild for build inputs | status, affected isolation or outage probes |
| Account API | generate, restart consumers | rebuild accounts and web, rebuild CLI locally | check and affected clients against HTTP |

Use `just check-full` for combined local coverage when justified. Linux journeys and deployment remain explicit. See [command reference](../scripts/README.md).

The [private PKI commands](pki.md) require OpenSSL 3. Keep deployment state outside target and source control.

## Shared client iteration

Use `TERMYRA_CREDENTIAL_STORE=disabled just cli` to skip saved credentials. See [native storage](playing.md#account-and-realm-access) for backend selection. The Linux client journey isolates file storage in a private temporary state directory and disconnects Secret Service. Only enable real system integration on a disposable test account with an isolated keyring. Keep credential tests out of the checkout.

Use `just preview login`, `just preview login-file` and `just preview login-consent` for the native options without connecting. Use `just preview fight-08` for a fixed combat feedback frame.

Run `node scripts/web.mjs setup` once when upgrading a checkout or changing Rust toolchains. It installs the wasm32-unknown-unknown target and a matching wasm-bindgen CLI. Use `node scripts/web.mjs check` to diagnose a missing target or tool. See the [command reference](../scripts/README.md#just-build-web).

Edit the shared views and controllers under apps/client/src/accounts. `just cli` rebuilds and runs the terminal. `just build-clients` builds the release binary and browser assets without launching services. For Compose, run `just rebuild web` and refresh the public root. In the foreground workflow leave `just dev-web` running, use `just build-web` in another terminal and refresh. Browser code is loaded once per page. Return to character selection before switching targets. See [controls](playing.md).

## Termyra visual checks

Use `just check` for formatting and documentation, `just verify wasm` for WASM lint, `just build-web` for the optimized browser artifact and `node scripts/check.mjs --social` for the [three-account journey](testing/checks.md). Run `just verify e2e` for the full account and solo journey. Use `just up` for the fresh development installation after setup. The explicit project default survives a directory rename.

## Scene previews

Native previews require stable Rust, Python 3 and just. Run `just preview tavern` and use the player keys. Resize normally and press Ctrl+C to exit. Fixtures support local navigation. Requests requiring a server have no effect. Never ship the preview feature.

For browser previews install the pinned tool once with `node scripts/web.mjs setup`. The executable lives under Cargo home in termyra/0.2.130/bin. Run `just preview combat browser` and open the printed private URL. Ctrl+C releases the port and temporary site. This leaves apps/web/dist untouched.

For captures follow the [Linux Python setup](testing/checks.md#linux-client-lifecycle). Use the system Python venv package, system Chromium libraries and DejaVu Sans Mono. Playwright keeps Chromium in its user cache. Integrated HTTPS journeys additionally need certutil from libnss3-tools and Caddy 2.11 on PATH. A standalone Caddy binary may live in ~/.local/bin. Add that directory to PATH in the developer shell if needed. Run `just doctor` before diagnosing service failures.

```sh
. .venv/bin/activate
just capture class
just capture board 100 30
just review
```

Open artifacts/review/index.html. Run `python3 tests/preview.py --help` for scene names. Default pairs use native 80×24 and Ratzilla 112×30. Review replaces named captures. Reference images remain linked in docs/design.

Use `just preview sheet` or `just preview sheet browser` to navigate the live sheet locally. Run `just capture sheet-10` for Brand and `just review` for the full gallery. The optional owner ZIP under docs/design/gameplay/references supplies the comparison images. Generate the fixture from the repository root with `cargo run --locked -q -p termyra-server --features preview --example sheet` and compare its output to tests/support/sheet.json.

Use `just preview exploration`, `just preview exploration browser` or `just capture exploration`. Additional selectors include explore-entry, explore-secret, explore-map, explore-success, explore-failure, explore-hazard, explore-treasure, explore-back, explore-complete, explore-ambiguous and explore-chat. Use combat for the manual battle transition.

## Generated output

Use `just disk-usage` to locate growth and `just hygiene` to inspect unexpected build files. Keep target exclusive to Cargo. `just clean` drops incremental caches, `just clean-build` removes all root Cargo output and `just clean-review` removes generated review evidence. None removes .runtime, .env, backups, .venv, user tools, volumes or the packaged browser site. The public CA copy and foreground Caddyfile live under .runtime. Web packaging uses a private apps/web/dist.next-* staging directory for same-filesystem renames. Hygiene flags any that survive interruption. Avoid cleanup during active builds or captures.

Use private system temporary directories for transient work. For interrupted isolated tests, inspect the reported project ID, working directory, Compose labels, mounts and volume identities against tests/support/isolation.mjs. Inspect generated realm projects too. Only after confirming ownership use Docker Compose down with the exact project and matching files in its private directory, including volumes only for confirmed disposable projects. Remove the owned directory last. Never select resources by prefix alone.

### Inventory review

Use `just preview inventory`, `just preview equipment browser`, `just preview compare` or `just capture inventory-08`. The [preview exporter](../apps/server/examples/inventory.rs) uses the realm projection. Run `cargo run --locked -p termyra-server --features preview --example inventory` and compare its stdout with tests/support/inventory.json. The gallery pairs inventory-01 through inventory-24 with owner references from the unchanged ZIP or previously extracted images. See [controls](playing.md#inventory-and-loot).

## Coordinated update and rollback

For an existing development installation, schedule downtime and run `just realm list`. Wait for vacant realms. Keep archived definitions and the previous images. Run each command only after the previous one succeeds.

```sh
just db-backup
# Preserve .env, .runtime and the Caddy data volume before any edits.
# Apply the chosen gateway settings here.
node scripts/setup.mjs --database-only
node scripts/setup.mjs --check
just rebuild accounts
just start caddy
just rebuild realms
just rebuild web
just status
just cli
```

Reload PUBLIC_ORIGIN. Accounts migration 0008 belongs to the A9 baseline. No additional database migration is needed for company play. Older registrations can omit contract data. Upgrade Accounts and Caddy together during the maintenance window. Recreate Caddy with start even if the image itself is unchanged. Upgrade realms before clients for inventory 17. Restore the previous gateway configuration and credential together on rollback. See [gateway migration](deployment.md#one-upstream-behind-a-public-proxy) for the base SMTP variant. Older pinned releases acquire the market and recruitment only after compatible settlement. Gameplay 19, inspection 13, roster 8, character 3, entry 2, base 1 and content release 5 remain independent. Avoid older save writers. For an incompatible rollback restore the coordinated pre-upgrade backup with matching code and archived releases.

## Application versions

The three application Cargo manifests own [SemVer 2.0.0](https://semver.org/) versions. Native and browser share client. Internal crates use the workspace default. Assess every shipped application affected by shared changes. Milestones, wire versions, content releases, saves and migrations have separate lifecycles. Compatible fixes including security and rendering take a patch. Features and pre-1.0 breaking changes take a minor. Stable breaking contracts require a major after 1.0. Only the owner can authorize 1.0. The baseline already covers A9.

1. Run `just version`, identify affected applications, verify changes and obtain required approvals. Preview with `just bump client,server minor --dry-run`. The first invocation installs the pinned [bump tool](../scripts/README.md#just-bump-client-patch) outside the repository. Even previews run against a temporary Cargo workspace.
2. During authorized release preparation choose one increment, for example `just bump client patch`, `just bump client,server minor`, `just bump accounts patch` or `just bump all patch`. Review `git diff -- apps/*/Cargo.toml Cargo.lock` for selected versions only. Run `cargo metadata --locked --no-deps --format-version=1`. Commit the reviewed release preparation separately. The disposable tool checks run with `node --test tests/versions.test.mjs`.
3. With separate tagging authorization, verify a clean commit and matching manifest. Example annotated tag command for a future client at 0.3.0 is `git tag -a client-v0.3.0 -m "Termyra Client 0.3.0"`. Server and accounts use server-v and accounts-v with their own exact versions. Find older releases with `git tag --list 'client-v*'` and `git show client-v0.3.0`.
4. From that clean tagged checkout run `cargo build --release --locked -p termyra-client` and `just build` as needed. Check native binaries with --version and images with Docker inspect. Only a matching clean component tag yields the declared release. Untagged builds use a development prerelease with revision metadata, for example `0.2.0-dev+g123456789abc-dirty`. Shallow builds use available tags. Archives without Git report unknown revision and omit the hash. Optimization alone confers no release status.
5. Follow [deployment](deployment.md) only under separate authorization. Use `just status` to compare source and running versions. Confirm the connected build with `/version`.
