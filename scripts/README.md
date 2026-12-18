# Command and utility reference

Run from the repository root. [justfile](../justfile) is the developer command list. Use `just --list`, `just --show test-server` or `just --dry-run rebuild realms`. Node entry points accept --help before setup. Examples assume OpenSSL 3, Node 24+, stable Rust and a linker where Cargo appears, and Docker Compose with Linux containers for stack operations. No deployed process runs just.

## Recipe index

[Environment](#environment) · [Development](#development) · [Launch the CLI](#just-cli) · [Images](#images) · [Database](#database) · [Verification](#verification) · [Artifacts](#artifacts) · [Direct commands](#operator-and-developer-commands)

Each heading is a runnable example unless an argument is required. Brackets in usage text mark optional arguments. Run foreground commands in separate terminals and stop them with Ctrl+C.

## Environment

Check your Docker context and `COMPOSE_PROJECT_NAME` before changing services. Stack commands after setup use the development Compose files and root `.env`.

### just setup

On first checkout, install the [development prerequisites](../README.md#first-checkout) and run `just setup`. It reconciles settings with backups, provisions persistent PostgreSQL roles and databases, starts Mailpit, runs migrations and installs the WASM target and binding tool. Repeat after settings or dependency changes.

### just doctor

Reports optional host WASM prerequisites through `node scripts/web.mjs check`. The Docker web build installs its own toolchain.

Run before setup or when startup fails. Node inspects tools, settings, exported names, ports and available services. Missing prerequisites can cause a nonzero exit. It does not repair settings or start services.

### just up

After setup, build missing application images, apply Compose changes and wait for readiness. Startup can apply migrations. Use [rebuild](#just-rebuild) for source edits when images already exist.

### just down

Remove the development containers and network. Named database and CA volumes and the root settings survive. Treat the development inbox as disposable.

### just restart

Restart the core and registered local deployments and wait for readiness. This interrupts connections and reuses the existing images and container configuration. Use `just status` to check readiness afterwards.

### just status

List running and stopped containers, published ports and health. This is a read-only inspection of the configured project.

### just logs

`just logs [service]` prints the last 100 lines and follows new output. Omit the service for core logs or use a Compose service name, for example `just logs accounts` or `just realm-logs normal`. Ctrl+C stops following and leaves services running.

## Development

### just cli

With Node, Rust, a terminal and reachable HTTPS ingress, run `just cli` to build and launch the native client. Local development uses `PUBLIC_ORIGIN` and automatically copies the Compose public root for internal TLS when no CA override is set. Quit from the main menu or press Ctrl+C.

For a remote service or native Caddy, set `ACCOUNT_ORIGIN` to its HTTPS origin. Set `ACCOUNT_CA` to the verified public PEM file for a private CA. An explicit origin skips the Compose copy. For example, in a POSIX shell run

```sh
ACCOUNT_ORIGIN=https://game.example.org ACCOUNT_CA=/path/to/root.crt just cli
```

In PowerShell, set the variables in the current session before launching.

```powershell
$env:ACCOUNT_ORIGIN = "https://game.example.org"
$env:ACCOUNT_CA = "C:\certs\root.crt"
just cli
```

The recipe takes no arguments. For explicit flags use `node scripts/dev.mjs cli --server https://game.example.org --ca /path/to/root.crt`. Add `--save-server` to save the endpoint for direct client launches.

### just ca

With Compose Caddy running, copy its public development root to `.runtime/development-root.crt`. This can replace a previous copy. Verify its fingerprint separately before trusting it. The command leaves system trust settings alone.

### just dev

Run host Caddy with the repository routes and configured upstreams. Requires Caddy and available ingress ports. It serves HTTPS and WSS and uses its own certificate storage. Follow the [native workflow](../docs/development.md) to start the upstreams.

### just dev-web

Build the optimized client and serve apps/web/dist privately over TLS using the web identity on WEB_UPSTREAM (default 127.0.0.1:8091). Run the native proxy and open PUBLIC_ORIGIN. Ctrl+C stops the preview.

### just dev-accounts

With Rust, configured databases and SMTP available, start the native account service. Startup can migrate the account database. Keep it running for authentication and realm access.

### just dev-realm

`just dev-realm SERVICE` requires a configured realm service slug, Rust and the provisioned databases. Run `just dev-realm normal` or `just dev-realm hardcore` in separate terminals. Startup can migrate realm data and register bindings.

## Images

### just build

Build and tag all application images in the configured Docker context. Realms share an image. Running containers keep their current image IDs.

### just rebuild

`just rebuild [scope]` builds and replaces selected application containers, waits for readiness and verifies their image IDs. Start dependencies first. Choose `web`, `accounts` or `realms`, or omit the scope for all applications. For example, `just rebuild realms` interrupts connections to all configured realms and leaves the database and ingress running.

## Database

These commands target persistent development data. Start the configured database first.

### just db-status

Use Compose to query PostgreSQL connection counts by database without changing records.

### just db-backup

Use Compose and `pg_dumpall` to write a private cluster dump under `backups/<timestamp>.sql`. Protect this file as sensitive data. A partial file from a failed export is unsuitable for restoration.

### just db-migrate

With Rust and the development database reachable from the host, run embedded account and realm migrations and exit. Back up valuable data first. This can change schemas and records.

## Verification

The service-free commands use local tools and may populate caches or temporary fixtures. Rust commands require Cargo and a linker. Browser builds use the WASM target and wasm-bindgen tool installed by setup. For isolated suites use local Docker with database and Compose selectors unset. See [test prerequisites and scenarios](../docs/testing/checks.md).

### just check

Run tooling, documentation, OpenAPI drift, browser module syntax and Rust formatting checks with Git, Node and rustfmt.

### just test

Run Node configuration and tooling tests, then [Rust component tests](#just-test-rust) and [web tests](#just-test-web). Requires Git, Node and Rust. No database required.

### just test-rust

`just test-rust [filter]` runs engine, game-content, cli, protocol and account-service tests. For example, `just test-rust local_endpoint`. This and the individual Cargo recipes below compile test binaries and accept an optional test name substring. Omit it to run all tests in scope. Check the matched count because an unmatched filter can exit successfully.

### just test-engine

`just test-engine [filter]` runs headless engine tests. Try `just test-engine company`.

### just test-content

`just test-content [filter]` runs game-content validation tests. Try `just test-content invalid_data`.

### just test-cli

`just test-cli [filter]` runs native client tests without opening an interactive terminal. Try `just test-cli background_choice`.

### just test-accounts

`just test-accounts [filter]` runs the account-service executable tests. Try `just test-accounts canonical_origin_only`. For the accounts library with real database and mail fixtures use [test-integration](#just-test-integration).

### just test-protocol

`just test-protocol [filter]` runs wire contract tests. Try `just test-protocol closed_contract`. Regeneration is separate.

### just test-web

Check browser JavaScript syntax, run Clippy for the WASM library and build optimized browser assets. Use `just test-cli` for shared tests and `just test-e2e` for real browser flows.

### just test-server

`just test-server [filter]` uses Node, Rust and Docker to run server tests against disposable services. Try `just test-server closed_configuration`. Fixtures are removed afterwards.

### just test-integration

`just test-integration [package] [filter]` runs locked Rust workspace tests with disposable PostgreSQL and Mailpit via Node and Docker. Choose `server` or `accounts` before supplying a substring, for example `just test-integration accounts mailpit`. Omitting both runs the whole workspace. The runner cleans up the fixtures.

### just check-full

Run static checks, workspace and WASM Clippy, browser syntax and build checks, then a locked debug build and workspace tests with disposable database and mail services. Requires the fast-check tools, Clippy and Docker. Writes build output under `target` and `apps/web/dist`. Run client journeys and deployment separately when affected.

### just test-e2e

Run Linux terminal and browser journeys with disposable services. Requires Node, Rust, Docker, the Python test environment, Caddy, certutil, Chromium and WASM build tools. Builds clients and services and exercises keyboard, authentication and connection flows without a review gallery.

### just test-deployment

Build isolated Compose images and exercise remote entry and independent outages in a temporary Linux project. Requires Node, OpenSSL 3, Docker, Chromium, certutil and the Python test environment. The runner removes its project after the probes. Docker build caches can remain.

### just review

Run [the end-to-end journeys](#just-test-e2e) with captures in `target/review`. Open index.html locally. The report pairs live PTY buffers and browser screenshots.

### just lint

Run native workspace and WASM Clippy with warnings denied.

### just fmt

Format Rust sources in place. Review edits before committing.

### just fmt-check

Check Rust formatting without writing.

## Artifacts

### just generate-accounts

Use Node to regenerate crates/protocol/src/account.rs from OpenAPI. Review tracked changes.

### just build-cli

Build the optimized native executable with locked Cargo dependencies in target/release. No services required.

### just generate

Alias for `just generate-accounts`. Use `just check` for comparison only.

### just clean

Use Node to remove only `target/debug/incremental` and `target/release/incremental`. Subsequent Rust builds may take longer. Binaries, Docker resources, configuration and backups remain in place.

## Operator and developer commands

| Path and audience | Preferred just recipes | Direct use, prerequisites and effects |
| --- | --- | --- |
| scripts/setup.mjs · developer or operator | setup | Yes. Node and Docker. Reconciles .env with backups, provisions persistent roles, databases and development mail. Default also runs Cargo migrations and WASM tooling setup. |
| scripts/stack.mjs · developer | doctor, up, down, restart, status, logs, build, rebuild, db-status, db-backup, clean | Yes. Node and configured Compose except doctor and clean. Explicit operator changes and data exports described below. |
| scripts/dev.mjs · developer | dev, dev-web, dev-accounts, dev-realm, cli, ca, db-migrate | Yes. Native Cargo processes, private HTTPS static preview, host Caddy or Docker CA copy. Startup may migrate and register bindings. |
| scripts/check.mjs · developer and CI | check, check-full, test-integration, test-server, test-e2e, test-deployment, review | Yes. Node dispatches static checks or owns disposable Docker fixtures. No running game needed. |
| scripts/lib/account-types.mjs · API maintainer | generate-accounts | Yes. Node compares or writes Rust requests used on both targets from OpenAPI. |
| scripts/web.mjs · developer and CI | build-web | Install or validate WASM tooling and package the static site. |
| scripts/lib/config.mjs · launchers | internal | Import only. Loads directory and bindings, parses .env, constructs scoped URLs and strips credentials. |
| scripts/lib/environment.mjs · setup and doctor | internal | Import only. Validates settings, checks volume ownership and reconciles legacy files. |
| scripts/lib/provision.mjs · setup | internal | Import only. Uses Docker psql for SCRAM roles, ownership, connectivity and isolation. Runs native migrations in full setup. |
| scripts/lib/run.mjs · Node entry points | internal | Import only. Foreground command exit handling and diagnostic bootstrap URL. |
| scripts/lib/native.mjs | internal | Derive private listeners and routes for native development. |
| scripts/lib/pki.mjs | internal | Validate identities and manage private TLS material for the PKI commands. |
| scripts/lib/realm.mjs | internal | Manage realm manifests, resources and authenticated registration. |
| scripts/lib/renew.mjs | internal | Coordinate private identity renewal and service reload. |
| scripts/lib/route.mjs | internal | Check public reachability and socket upgrades. |
| scripts/lib/runtime.mjs | internal | Load trusted runtime bindings and materialize operator configuration. |
| config/docker/edge.sh · ingress | container entry point | Private sh inside Caddy. Derives SNI and CSP from deployment settings. |
| apps/server/build.rs, crates/accounts/build.rs · Cargo | automatic | Embedded migrations trigger recompilation. No manual invocation. |

`node scripts/setup.mjs [--base | --database-only] [--check]` defaults to full development. Use --database-only for db and mail without host builds. Use --base alone for private db with relay validation. --check alone or with --base reads only. See [settings](../docs/configuration.md).

See [daily operations](../docs/development.md) for stack examples.

`node scripts/dev.mjs [COMMAND]` defaults to cli. cli accepts --server HTTPS, --ca PEM and --save-server. ca copies .runtime/development-root.crt. accounts or a directory slug runs a service. Append migrate to exit after migration. --realm SERVICE restricts selection to realms. migrate alone migrates all development databases. web launches a private static preview and proxy runs native Caddy. Example `just dev-realm hardcore`. Use Ctrl+C to end foreground sessions.

`node scripts/check.mjs` defaults to check-full. Choose one of --fast, --unit (static, web and service-free Rust), --integration [server|accounts [filter]], --e2e, --review, --deployment or --ci. Example `node scripts/check.mjs --integration server closed_configuration`. CI combines full checks, repeated migration, both journeys and deployment, sharing builds where possible. Set RUST_TEST_THREADS to bound Rust concurrency. Unset Docker, Compose and database selectors for stateful tests. The [workflow](../.github/workflows/check.yml) supplies Linux dependencies.

`node scripts/lib/account-types.mjs [--check]` writes Rust by default. Pass --check to compare without writing. Native Rust services build with `cargo build --workspace --locked`.

## Internal verification utilities

| Path under tests | Caller and role |
| --- | --- |
| config.test.mjs, tooling.test.mjs | Node test runner, temporary config migrations, paths, help, argument and ownership tests |
| support/isolation.mjs | check.mjs only, validates Docker targets, creates private database/mail fixture and removes it in finally |
| e2e/system/lifecycle.py | --e2e diagnostic peer, PTY, Chromium, probe timings and cleanup |
| e2e/system/__main__.py | --e2e authenticated listeners and temporary CA |
| e2e/system/registration.py, sessions.py | Synthetic mail, account races, reset, revocation and process restarts |
| e2e/system/secure.py, characters.py | Verified client journeys, keyboard, interruption and optional screenshots |
| e2e/system/deployment.py, remote.mjs | --deployment Linux Compose owner and container-only Node probe receiving synthetic input over stdin |
| support/runtime.py, gallery.py | Linux supervised children and PTYs, optional review HTML and screenshots |

These are internal fixtures. Use the owning check command for setup, credential scoping and cleanup. No separate Python or PowerShell launcher is required for routine checks.

## Audit notes

The previous README mixed the HTTP diagnostic and HTTPS workflows, described character mutations as pending and assumed fixed test ports. Tests depended on the private bootstrap and mailbox. Keep v1 for negotiation and restoration coverage pending [compatibility review](../docs/testing/diagnostics.md). Setup, launch and contract scripts remain useful directly. All cross-service fixtures live under tests. Shared Node orchestration avoids shell-specific wrappers. There are no standalone PowerShell tools or orphan deployment scripts. The image builder still compiles both Rust executables in a shared cache stage. Only the selected runtime images are published locally.

## Internal certificates

Use Node 24+ and OpenSSL 3 in an operator-only checkout. See [certificate operations](../docs/pki.md). Run `node scripts/pki.mjs --help` for direct usage.

### just pki-init

Initialize the protected deployment CA and initial service certificates. Preserve existing state on subsequent runs.

### just pki-status

List verified identities and remaining lifetimes. Optionally supply one identity such as `realm-normal`.

### just pki-verify

Validate chain, names, lifetime, purposes and matching keys. Use `just pki-verify --live` or `just pki-verify realm-normal --live` for listener fingerprint checks from the private Compose network.

### just pki-renew

Publish replacements within 30 days of expiry and recreate affected services. Use `just pki-renew realm-normal --force` to replace a specific identity immediately. See the activation and scheduling procedure before use.

### just pki-export-ca

Write the internal public trust certificate to stdout. Reserve this for private proxy and application hosts. Players use `just ca`.

## Core services and independent realms

Use `node scripts/stack.mjs --help` and `node scripts/realm.mjs --help` for direct commands. The default core uses development services and bundled Caddy. Use `node scripts/stack.mjs --base up` after base setup to omit Mailpit and database publication. Add `--external` to omit Caddy. Keep the same flags for subsequent core operations.

### just start

Start a single core service, for example `just start web`. Its dependencies must be running.

### just stop

Stop one core service, for example `just stop web`. Stopping accounts or PostgreSQL affects every realm.

### just realm-list

List the registry, availability, last reported population, capacity and version.

### just realm-create

Run `just realm-create frosthold normal_v1` or use `hardcore_v1` with a different slug. A lowercase DNS label up to 48 characters becomes the permanent identity. Repeat the identical command to resume interrupted provisioning. Keep the private .runtime directory with the cluster.

### just realm-status

Inspect one registration with `just realm-status frosthold`.

### just realm-logs

Follow the last 100 lines with `just realm-logs frosthold`.

### just realm-drain

Use `just realm-drain frosthold` to close new admissions while current players finish.

### just realm-disable

Use `just realm-disable frosthold` to deny admissions and lease renewal.

### just realm-enable

Restore admission with `just realm-enable frosthold`. Wait for registration if previously disabled.

### just realm-stop

Use `just realm-stop frosthold` after draining. The database and permanent binding remain.

### just realm-start

Use `just realm-start frosthold` to start the deployment. Administrative state persists.

### just realm-restart

Use `just realm-restart frosthold` to stop and start the selected realm.

### just realm-backup

Write a private PostgreSQL custom dump with `just realm-backup frosthold`. Back up the registry, settings and private service state separately.

### just realm-upgrade

Build the replacement image with `just build`, then use `just realm-upgrade frosthold` after backup and drain. Re-enable the realm once healthy.

### just build-web

Run `node scripts/web.mjs build` from the repository root with Node 24+, stable Rust and rustup. The locked browser profile emits termyra_web.wasm. Matching wasm-bindgen emits web bindings. The packager hashes the module, scripts and stylesheet and replaces apps/web/dist. A running native preview serves the new files immediately. Compose users run `just rebuild web` to rebuild and replace only that service.

`node scripts/web.mjs setup` installs the target for the active toolchain and installs wasm-bindgen-cli 0.2.130 in $CARGO_HOME/termyra/0.2.130 if missing. Cold installs need network access and a linker. WASM_BINDGEN may point to an existing matching executable. `node scripts/web.mjs check` validates prerequisites without installation. No default command. Retry setup after correcting the toolchain, network or executable override. Build errors leave the last packaged site available until packaging succeeds.

### just build-clients

Run build-cli and build-web in sequence. No arguments. Neither launches services.

## Private helpers

`node scripts/lib/static.mjs 8091` serves the packaged files on IPv4 loopback until interrupted. Supply exactly one TCP port and provision the TLS identity under .runtime/services/web first. Use `just dev-web` to build and select the port automatically. Fix a busy port or missing identity before retrying.

The configuration, environment, native, provision, realm, renew, route, runtime, PKI and process helpers under scripts/lib are imported by the launchers. Use their documented commands for changes to persistent state. Tests use tests/support/isolation.mjs for supervised disposable resources and tests/e2e/system/remote.mjs for private network probes with fixture input on standard input. Run them through the corresponding verification recipes.

## Termyra comparisons

Run `node scripts/check.mjs --social` with the same prerequisites as `just review`. This runs a disposable three-account journey and writes `target/termyra-review/index.html`. Keep `just review` for the broader integrated lifecycle and solo journey. The default Compose project is termyra.

### just clean-build

Runs Cargo clean on the root target directory after hygiene checks. Removes binaries and caches for all profiles. Rebuild before launching binaries directly.

### just clean-review

Deletes the generated artifacts/review tree, including individual captures. Keep personal files elsewhere. Refuses symlinked roots.

### just disk-usage

Reports generated directory sizes and the largest build categories in MiB without saving an inventory.

### just hygiene

Inspects Cargo output for unexpected files and copied projects. Inspect reported paths manually. These four recipes use scripts/lib/workspace.mjs via the corresponding scripts/stack.mjs subcommands and require Node only, plus Cargo for clean-build.

### just preview

Run `just preview SCENE [browser]`. Native requires Python 3 and stable Rust. Ctrl+C exits. Browser builds development WASM via scripts/web.mjs preview into a private temporary site, prints its loopback URL and stops on Ctrl+C. No account or network operations are executed by fixtures.

### just capture

Run `just capture SCENE [WIDTH HEIGHT]` with activated Python test dependencies, Chromium and WASM tools. Replaces the scene pair and updates artifacts/review/index.html. Defaults to 80×24 and 112×30. See tests/preview.py --help for scene names. Use just review to refresh all scenes.
