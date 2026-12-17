# Command and utility reference

Run from the repository root. [justfile](../justfile) is the developer command list. Use `just --list`, `just --show test-server` or `just --dry-run rebuild realms`. Node entry points accept --help before setup. Examples assume Node 24+, stable Rust and a linker where Cargo appears, and Docker Compose with Linux containers for stack operations. No deployed process runs just.

## Operator and developer commands

| Path and audience | Preferred just recipes | Direct use, prerequisites and effects |
| --- | --- | --- |
| scripts/setup.mjs · developer or operator | setup | Yes. Node and Docker. Reconciles .env with backups, provisions persistent roles, databases and development mail. Default also runs Cargo migrations and npm ci. |
| scripts/stack.mjs · developer | doctor, up, down, restart, status, logs, build, rebuild, db-status, db-backup, clean | Yes. Node and configured Compose except doctor and clean. Explicit operator changes and data exports described below. |
| scripts/dev.mjs · developer | dev, dev-web, dev-accounts, dev-realm, cli, ca, db-migrate | Yes. Native Cargo processes, npm-installed Vite, host Caddy or Docker CA copy. Startup may migrate and register bindings. |
| scripts/check.mjs · developer and CI | check, check-full, test-integration, test-server, test-e2e, test-deployment, review | Yes. Node dispatches static checks or owns disposable Docker fixtures. No running game needed. |
| scripts/lib/account-types.mjs · API maintainer | generate-accounts | Yes. Node compares or writes Rust and browser requests from OpenAPI. |
| crates/protocol/examples/types.rs · protocol maintainer | generate-protocol | Cargo example compares or writes browser protocol declarations. |
| scripts/lib/config.mjs · launchers | internal | Import only. Loads directory and bindings, parses .env, constructs scoped URLs and strips credentials. |
| scripts/lib/environment.mjs · setup and doctor | internal | Import only. Validates settings, checks volume ownership and reconciles legacy files. |
| scripts/lib/provision.mjs · setup | internal | Import only. Uses Docker psql for SCRAM roles, ownership, connectivity and isolation. Runs native migrations in full setup. |
| scripts/lib/run.mjs · Node entry points | internal | Import only. Foreground command exit handling and diagnostic bootstrap URL. |
| config/docker/edge.sh · ingress | container entry point | Private sh inside Caddy. Derives SNI and CSP from deployment settings. |
| apps/server/build.rs, crates/accounts/build.rs · Cargo | automatic | Embedded migrations trigger recompilation. No manual invocation. |

`node scripts/setup.mjs [--base | --database-only] [--check]` defaults to full development. Use --database-only for db and mail without host builds. Use --base alone for private db with relay validation. --check alone or with --base reads only. See [settings](../docs/configuration.md).

`node scripts/stack.mjs ACTION [selection]` mirrors the recipe names. Example `just logs accounts`. Logs follows 100 recent lines for all services or one service. Rebuild accepts web, accounts or realms, default all apps. Up waits and builds absent images. Restart reuses containers. Down retains persistent volumes. Status lists health. Doctor inspects tool versions, configuration, exported names, ports and available services before or after setup. Check the selected Docker context and COMPOSE_PROJECT_NAME before operator actions. db-status queries connection counts. db-backup writes private backups/*.sql. Clean removes only target/{debug,release}/incremental. See [daily operations](../docs/development.md).

`node scripts/dev.mjs [COMMAND]` defaults to cli. cli accepts --server HTTPS, --ca PEM and --save-server. ca copies target/development-root.crt. accounts or a directory slug runs a service. Append migrate to exit after migration. --realm SERVICE restricts selection to realms. migrate alone migrates all development databases. diagnostic uses a bootstrap or exported database. web launches private Vite and proxy runs native Caddy. Example `just dev-realm hardcore`. Use Ctrl+C to end foreground sessions.

## Verification and generated files

| Command | Coverage, prerequisites and output |
| --- | --- |
| just check | Node tooling tests, local links, account contract comparison, cargo fmt, Rust generator comparison and web formatting. Requires Git, Rust, npm-installed web dependencies. Only temporary fixtures and build caches. |
| just test | Node tooling plus test-rust and test-web. No database or Docker. |
| just test-rust [filter] | Cargo test for engine, game-content, cli, protocol and account-service. Use test-engine, test-content, test-cli, test-protocol or test-accounts with optional substring for one package. |
| just test-web [pattern] | Node test name regex, default all. Example `just test-web Roster`. For arbitrary regex use Node directly. |
| just test-server [filter], just test-integration [server or accounts] [filter] | Docker, Rust and Node. Disposable SQLx and Mailpit. Default integration runs workspace. Example `just test-integration accounts mailpit`. |
| just check-full | Tooling tests, rustfmt, both declaration checks, workspace Clippy including tests, web lint, tests and build, locked workspace debug build and tests with isolated Docker db and mail. Excludes release, galleries, journeys and deployment. |
| just test-e2e, review, test-deployment | Linux only. [Prerequisites and scenarios](../docs/testing/checks.md). Python, local Docker, Rust and Node. Journeys add Chromium, certutil, Caddy and installed web packages. Review adds target/review. Deployment builds a private Compose project and checks outages. |
| just lint, fmt-check, fmt | Clippy and Biome, formatting checks or source edits with rustfmt and Biome safe fixes. Requires installed web packages. |
| just generate | Both generators in order. Review changes to crates/protocol/src/account.rs, apps/web/src/account-api.ts and apps/web/src/protocol.ts. |

`node scripts/check.mjs` defaults to check-full. Choose one of --fast, --unit (static, web and service-free Rust), --integration [server|accounts [filter]], --e2e, --review, --deployment or --ci. Example `node scripts/check.mjs --integration server closed_configuration`. CI combines full checks, repeated migration, both journeys and deployment, sharing builds where possible. Set RUST_TEST_THREADS to bound Rust concurrency. Unset Docker, Compose and database selectors for stateful tests. The [workflow](../.github/workflows/check.yml) supplies Linux dependencies.

`node scripts/lib/account-types.mjs [--check]` and `cargo run --locked -p protocol --example types -- [--check]` write by default. --check compares only. Other Cargo entry points are server, account-service (default serve, migrate or container healthcheck) and cli (binary sud). Use `cargo build --workspace --locked` or add --release for target/debug or target/release. `npm --prefix apps/web ci` installs the lockfile. npm run dev starts standalone Vite diagnostics, build checks TypeScript and writes apps/web/dist, test runs Node, lint and fmt-check read only, format writes fixes.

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
