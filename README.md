# Text RPG development workspace

A terminal-first online RPG with persistent realm characters and private, reproducible adventures. The current slice connects two real clients to a local server and checks protocol compatibility. Login and gameplay are pending.

## Run locally

Use current stable Rust with rustfmt and Clippy, a native linker, Node.js 24 LTS with npm, and Docker with Compose and Linux containers. Run commands from the repository root in PowerShell or a Linux terminal. Allow ports 55432, 8080 and 5173 on loopback.

```sh
node scripts/setup.mjs
node scripts/server.mjs migrate
node scripts/server.mjs
```

Setup creates an ignored .env with a random PostgreSQL password if absent, starts PostgreSQL 18 and installs locked web dependencies. The standalone migration command is optional since startup also runs migrations. Keep .env with its database volume. Changing the password file alone cannot rotate an initialized database password. Stop the database with `docker compose down` after stopping the apps.

Launch either or both clients in separate terminals.

```sh
cargo run --locked -p cli
npm --prefix apps/web run dev -- --host 127.0.0.1 --strictPort
```

Use Enter to connect, Esc to disconnect and q to exit the CLI. Open [the web client](http://127.0.0.1:5173/) and use Tab and Enter to toggle the connection. Both should report the configured realm and protocol v1. Retry manually after a failure. Check [liveness](http://127.0.0.1:8080/health) and [database readiness](http://127.0.0.1:8080/ready).

## Configure

Set REALM_CONFIG to a JSON file path before startup. The default is [normal](config/realms/normal.json). A [hardcore example](config/realms/hardcore.json) uses a distinct ID. Use a stable 1–48 character lowercase ASCII ID with digits or hyphens, a printable ASCII title up to 48 characters without outer spaces, a ruleset of normal_v1 or hardcore_v1 and 1–255 slots. Only ID and ruleset are stored. Changing the ID creates another realm. Unknown fields and incompatible rules fail startup.

An exported DATABASE_URL overrides the scripts' local database URL. Direct `cargo run -p server` requires that variable. Use only a disposable development database with database creation rights for tests. Never expose this unauthenticated, plaintext development service publicly.

## Build and verify

```sh
cargo fmt --all
npm --prefix apps/web run format
node scripts/check.mjs
cargo build --release --workspace --locked
npm --prefix apps/web run build
```

The check runs formatting checks, Clippy, a locked Rust build and tests, protocol drift detection, web lint, tests, strict TypeScript checking and a Vite build. Artifacts land in target/release and apps/web/dist.

See [testing](docs/testing/checks.md), [architecture](docs/architecture/system.md), [decisions](docs/decisions/001-foundation.md), [product](docs/product/requirements.md), [mechanics](docs/product/mechanics.md), [roadmap](docs/roadmap.md), [backlog](TODO.md), [handoff](docs/handoff.md) and [agent guide](AGENTS.md).
