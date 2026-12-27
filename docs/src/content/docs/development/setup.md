---
title: Development setup
---

Start in a source checkout. The quickest way to check a rule or try a screen is to run just that part of Termyra. Start the services when you need a real account, database or network connection.

| Task | Tools to install | First command |
| --- | --- | --- |
| Edit the [documentation](/termyra/website/) | Rust, linker, Node 24 LTS or 26, npm and just | `npm --prefix docs ci` |
| Test mechanics, generation or Termyra rules | Rust, linker, Node 24+ and just | `just test rpg`, `just test dungeon-master` or `just test game` |
| Try a terminal screen | Rust, linker, Python 3 and just | `just preview tavern` |
| Run the game in containers | Node 24+, just, OpenSSL 3 and Docker Compose with Linux containers and `!reset` support | [Check installation identity](#container-workflow) before setup |
| Run services in the foreground | Container tools, Rust, linker and Caddy 2.11 | [Prepare the local dependencies](#iterative-workflow) |

For a released server start with the [self-hosting archive](/termyra/self-hosting/). For a browser-only source installation, the container builds supply the Rust and WebAssembly tools.

## Get the source and Rust toolchain

```sh
git clone https://github.com/sxmxc/termyra.git
cd termyra
just
```

The last command prints common tasks. Use `just --list` for all recipes and `just --show rebuild` to inspect one. Run the remaining commands from the repository root.

For host Rust builds install rustup and a platform linker. Run `rustup toolchain install --no-self-update` in the repository root. Local Cargo commands and CI use the Rust version, rustfmt and Clippy specified in [rust-toolchain.toml](https://github.com/sxmxc/termyra/blob/main/rust-toolchain.toml). This leaves your global default unchanged. Install the WASM target with `rustup target add wasm32-unknown-unknown` before linting. When updating the pin, run `just check` and `just lint` on the new toolchain.

## Container workflow

:::caution
Check `docker context show` and `docker compose ls --all` first. Every checkout defaults to the same project, `termyra`. For another installation use a separate private checkout, a unique `COMPOSE_PROJECT_NAME` in every shell and distinct [published ports](/termyra/configuration/). Setup can apply database migrations. Before switching development builds check [realm compatibility](/termyra/updates/#check-an-existing-realm).
:::

1. Check [.env.example](https://github.com/sxmxc/termyra/blob/main/.env.example). Accept the local defaults or configure `.env`. Keep the generated secrets private.
2. Run `just setup`. It preserves existing identities, prepares PostgreSQL and starts Mailpit if selected. Repeat setup after settings changes.
3. Run `just up`. It builds missing application images, applies configuration and waits for services. After reboot, run `just doctor` and `just up`.
4. Run `just status` and `just realm list`. Check Gateway, Accounts, web, PostgreSQL and the expected realms. On failure, follow [troubleshooting](/termyra/commands/#troubleshooting).
5. For internal TLS, verify the public root from `just ca` before trusting it. Open `PUBLIC_ORIGIN` in a browser or run `just cli` with host Rust installed. [Create an account](/termyra/accounts/) using the configured delivery method.

### Manage the development stack

- **Diagnose a failure.** Use `just logs accounts` or `just realm logs normal`. Omit the service for core services. Ctrl+C stops following. Check database health with `just db-status`. Fix the first failing service. Restore a protected configuration backup on validation failure and resolve port conflicts before retrying. Never rotate passwords by editing .env alone.
- **Apply code changes.** `just restart` reuses existing containers. Check status until healthy. `just build` updates tags only. `just rebuild` builds and replaces web, accounts and all directory realms, waits and verifies running images. Limit interruption with `just rebuild accounts`, `just rebuild web` or `just rebuild realms`. The latter builds once and forces replacement of every vacant configured realm even after a cached build. It stops before building if a realm has connected players. Active connections to replaced services can drop.
- **Stop the stack.** `just down` explicitly removes the configured containers and network. Database and CA volumes remain. Store backups separately. See [operations](/termyra/self-hosting/) for recovery.

Use `just start web` or `just stop web` for individual core services. `just realm create frosthold normal_v1` creates an independent deployment. Refresh the realm list in either client. Inspect `just realm status frosthold` and `just realm logs frosthold`. For planned maintenance drain, wait for players, then stop, upgrade or restart that deployment. See the [lifecycle commands](/termyra/development/commands/#core-services-and-independent-realms). Keep .runtime and the internal CA pin with your backups. Enable [scheduled renewal](/termyra/certificates/#maintenance).

## Iterative workflow

Run the processes you’re editing on the host so you can restart them independently. Gateway still checks each private TLS connection, and PostgreSQL stays in Docker.

1. Use a private development installation with internal TLS. Check its [project name and ports](#container-workflow). If switching from the container workflow, stop the development stack with `just down` to release its listeners.
2. Set `DB_PORT` to a free loopback port and run `just setup`. Leave PostgreSQL and the optional Mailpit service running.
3. Install Caddy 2.11 on the host. For the browser build run `node scripts/web.mjs setup` once.

Run each in its own terminal with the same listener overrides, if any.

```sh
just dev-accounts
just dev-realm normal
just dev-realm hardcore
just dev-web
just dev
```

The last command expands the current bindings into native loopback routes for Caddy. Restart that native proxy after adding a binding. The container proxy discovers new routes automatically. The private static server listens on 127.0.0.1:8091 by default. Open PUBLIC_ORIGIN over HTTPS for accounts and WSS. Caddy verifies upstream TLS. Native Caddy has its own storage. Locate the data directory with `caddy environ` privately, verify pki/authorities/local/root.crt and trust it in the browser. For the CLI use [just cli with a custom origin and CA](/termyra/development/commands/#just-cli) or `node scripts/dev.mjs cli --server https://localhost:8443 --ca path/to/root.crt` with actual origin and public root. The Compose CA command applies only to container ingress.

Ctrl+C stops a foreground process. Restart affected native services after source changes and reconnect after realm restarts.

For SSH, run commands on the service host. Tunnel HTTPS and mail with `ssh -L 8443:127.0.0.1:8443 -L 8025:127.0.0.1:8025 user@host` for a localhost origin at those ports. For a separate workstation on a private network use the [remote procedure](/termyra/networking/#remote-deployment), matching browser and CLI origin, DNS, binding, certificate and advertised WSS endpoints. Keep db, mail and the static upstream private. Use [configuration](/termyra/configuration/) for listener, upstream and service URL overrides. Use protected authenticated links across hosts.

## Change impact

Use the column for the way you run Termyra. “Iterative” means you run the affected process on the host. Prefix commands with `just` unless another executable is shown. Select relevant cases from [verification](/termyra/development/testing/).

| Edit | Iterative | Container action | Evidence |
| --- | --- | --- | --- |
| Shared client or browser adapter | build-web and reload | rebuild web | test cli and verify wasm |
| CSS or HTML | build-web and reload | rebuild web | inspect affected width and zoom, keyboard focus |
| CLI Rust | cli or explicit native target | local Cargo rebuild only | test cli FILTER, affected PTY interaction |
| Account Rust | restart dev-accounts | rebuild accounts | test accounts FILTER, test-integration accounts FILTER for storage |
| Realm Rust | restart dev-realm normal | rebuild realms | test-integration server FILTER, or cargo test --locked -p termyra-server closed_configuration |
| Shared model or protocol | test protocol for wire edits, restart consumers | rebuild affected apps, realms before clients | check, test protocol FILTER, affected decoders and compatibility |
| Termyra rules | test game then restart realms | rebuild realms | deterministic and rejected commands |
| Character JSON | test content then restart realms | rebuild realms | validate tree and pinned releases per [authoring](/termyra/authoring/) |
| New realm | provision a binding, then restart the native proxy | realm create SLUG RULESET | check registry, verified upgrade and both clients |
| Existing identity | restore the original binding or plan an explicit migration | drain and back up before changes | verify account registry, database ownership and saved ruleset |
| Ordered migrations | db-backup then db-migrate, restart owner | rebuild owner after upgrade rehearsal | test-integration on clean and current schemas |
| Caddyfile or gateway.sh | restart native proxy for Caddyfile | rebuild gateway | status, TLS and WSS |
| .env | setup --check via Node, relaunch consumers | up recreates changed environment | doctor and relevant origin or credential checks |
| Dockerfile | no native update | rebuild affected scope | status, image check and relevant deployment probes |
| Compose | review resolved names privately | up, rebuild for build inputs | status, affected isolation or outage probes |
| Account API | generate, restart consumers | rebuild accounts and web, rebuild CLI locally | check and affected clients against HTTP |

Use `just check` while editing and `just verify changed` before handoff. [Preview coverage](/termyra/development/testing/#change-verification) with `just verify changed --dry-run`. Use `just verify ci` for static checks and Clippy or `just check-full` for workspace tests and migrations. See [command reference](/termyra/development/commands/).

The [private PKI commands](/termyra/certificates/) require OpenSSL 3. Keep deployment state outside target and source control.

## Shared client iteration

Use `TERMYRA_CREDENTIAL_STORE=disabled just cli` to skip saved credentials. See [native storage](/termyra/accounts/#remember-me) for backend selection. The Linux client journey isolates file storage in a private temporary state directory and disconnects Secret Service. Only enable real system integration on a disposable test account with an isolated keyring. Keep credential tests out of the checkout.

Use `just preview login`, `just preview login-file` and `just preview login-consent` for the native options without connecting. Use `just preview fight-08` for a fixed combat feedback frame.

Run `node scripts/web.mjs setup` once when upgrading a checkout or changing Rust toolchains. It installs the wasm32-unknown-unknown target and a matching wasm-bindgen CLI. Use `node scripts/web.mjs check` to diagnose a missing target or tool. See the [command reference](/termyra/development/commands/#just-build-web).

Edit the shared views and controllers under apps/client/src/accounts. `just cli` rebuilds and runs the terminal. `just build-clients` builds the release binary and browser assets without launching services. For Compose, run `just rebuild web` and refresh the public root. In the foreground workflow leave `just dev-web` running, use `just build-web` in another terminal and refresh. Browser code is loaded once per page. Return to character selection before switching targets. See the [illustrated controls](/termyra/interface/) and [shared client design](/termyra/development/client/).

## Termyra visual checks

Use `just check` for formatting and documentation, `just verify wasm` for WASM lint, `just build-web` for the optimized browser artifact and `node scripts/check.mjs --social` for the [three-account journey](/termyra/development/testing/). Run `just verify e2e` for the full account and solo journey. Use only [disposable services](/termyra/development/testing/#secure-stack-and-test-ownership) for connected tests.

## Scene previews

Native previews require stable Rust, Python 3 and just. Run `just preview tavern` and use the player keys. Resize normally and press Ctrl+C to exit. Fixtures support local navigation. Requests requiring a server have no effect. Never ship the preview feature.

For browser previews install the pinned tool once with `node scripts/web.mjs setup`. The executable lives under Cargo home in termyra/0.2.130/bin. Run `just preview combat browser` and open the printed private URL. Ctrl+C releases the port and temporary site. This leaves apps/web/dist untouched.

For captures follow the [Linux Python setup](/termyra/development/testing/#linux-client-lifecycle). Use the system Python venv package, system Chromium libraries and DejaVu Sans Mono. Playwright keeps Chromium in its user cache. Integrated HTTPS journeys additionally need certutil from libnss3-tools and Caddy 2.11 on PATH. A standalone Caddy binary may live in ~/.local/bin. Add that directory to PATH in the developer shell if needed. Run `just doctor` before diagnosing service failures.

```sh
. .venv/bin/activate
just capture class
just capture board 100 30
just review
```

Open artifacts/review/index.html. Run `python3 tests/preview.py --help` for scene names. Default pairs use native 80×24 and Ratzilla 112×30. Review replaces named captures. Reference images remain linked in docs/design.

Use the [preview selectors](/termyra/development/commands/#character-sheet-previews) for sheets, combat, equipment and company scenes. For example, `just capture sheet-fever` renders treatment details and `just capture fight-19` renders combat effects.

## Generated output

The optional [documentation site](/termyra/website/) requires stable Rust, Cargo, a linker, Node 24 LTS or 26 and npm. Use `npm --prefix docs ci` for dependencies, `just docs` for live editing and `just docs-build` for static output. Both just recipes generate the reference before Astro starts. Reserve docs/node_modules, docs/.astro and docs/dist for npm and Astro, and docs/src/content/docs/generated for the Rust example. Game cleanup commands leave these directories alone.

Use `just disk-usage` to locate growth and `just hygiene` to inspect unexpected build files. Keep target exclusive to Cargo. The dist profile and cargo-dist bundles in target/distrib count as build output. Copy bundles elsewhere before a full build cleanup. `just clean` drops incremental caches, `just clean-build` removes all root Cargo output and `just clean-review` removes generated review evidence. Preserve independent evidence under artifacts/playtest. Only generated gallery files belong in artifacts/review. None of these commands removes artifacts/playtest, .runtime, .env, backups, .venv, user tools, volumes or the packaged browser site. The public CA copy and foreground Caddyfile live under .runtime. Web packaging uses a private apps/web/dist.next-* staging directory for same-filesystem renames. Hygiene flags any that survive interruption. Avoid cleanup during active builds or captures.

Use private system temporary directories for transient work. For interrupted isolated tests, inspect the reported project ID, working directory, Compose labels, mounts and volume identities against tests/support/isolation.mjs. Inspect generated realm projects too. Only after confirming ownership use Docker Compose down with the exact project and matching files in its private directory, including volumes only for confirmed disposable projects. Remove the owned directory last. Never select resources by prefix alone.

### Inventory review

See [inventory previews](/termyra/development/commands/#inventory-previews) for fixture export and comparisons.
