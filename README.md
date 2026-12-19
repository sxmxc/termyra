# Termyra

Play a keyboard-first online RPG in a native terminal or a browser. One account works across independent realms, each with its own characters and rules.

**Playable today** — Register, verify your email, sign in, choose a realm and create a persistent character with Quick or Custom creation. Both clients support character inspection, selection, retirement and recovery. Select a character to enter a tavern or resume a [private expedition](docs/playing.md#first-expedition) alone or with up to three [companions](docs/playing.md#company). Use the [social tavern](docs/playing.md#social-tavern) to meet other adventurers. Compare [equipment and loot](docs/playing.md#inventory-and-loot) before carrying it home. [Tactical combat](docs/playing.md#tactical-combat) pauses for your decisions and keeps a scrollable record of the fight. Visit the [merchant](docs/playing.md#merchant-and-storage) to trade and store gear. At safety, [advance each adventurer](docs/playing.md#level-up) and choose a specialization at level five.

Play release 8 varies the evidence, objectives and dangers in [field jobs](docs/playing.md#field-jobs) on keeper contracts. Talk to a witness, stop a hazard, recover individual equipment and earn a lead for your next trip. Use **W** at the merchant to check a different wearer. The owner accepted P4 at 72f5f5b. [Dynamic adventures and itemization](docs/product/gameplay.md#p5--dynamic-adventures-and-itemization) are implemented for P5 and await independent playtest and owner acceptance.

[Launch the CLI](#launch-the-native-cli) · [All just commands](scripts/README.md) · [What to run after an edit](docs/development.md#change-impact) · [Player guide](docs/playing.md) · [Documentation index](docs/README.md)

## First checkout

Install **just**, Node.js 24+, OpenSSL 3 and Docker Compose with Linux containers and `!reset` support. Configure `.env` using [.env.example](.env.example) or let setup create local defaults.

```sh
just setup
just up
just status
```

Setup preserves credentials and private identities. Startup builds missing images and waits for all configured services and realms. Open `PUBLIC_ORIGIN` in a browser. For direct internal TLS use `just ca` to export `.runtime/caddy-root.crt` and verify its fingerprint before trusting it. See [deployment](docs/deployment.md#one-upstream-behind-a-public-proxy) for the upstream proxy example.

Open [the game in a browser](https://localhost:8443/) or [launch the CLI](#launch-the-native-cli). Register with a test email address and retrieve the verification code from [Mailpit](http://127.0.0.1:8025/). These links use the local defaults. For another workstation, see [remote access](docs/deployment.md#remote-deployment).

## Launch the native CLI

With the stack running, open a terminal at the repository root and run

```sh
just cli
```

This requires stable Rust, Cargo and a linker. It builds and launches the Rust client using the configured public origin. Public HTTPS uses system trust. For local Compose with internal TLS, it copies the public CA automatically. Press Ctrl+C to quit. For native Caddy or a remote server, see [CLI connection settings and examples](scripts/README.md#just-cli).

Remember me is optional. Windows Credential Manager and Linux Secret Service keep refresh tokens in the system store. On trusted headless Linux accounts, `TERMYRA_CREDENTIAL_STORE=file just cli` offers an **unencrypted** private file with confirmation. See [storage choices and sign-out](docs/playing.md#account-and-realm-access).

## Operating the installation

Use `just up` to start, `just status` to inspect, `just logs` to follow output, `just restart` to restart existing containers and `just down` to stop while preserving volumes. After changing `.env`, run `just setup` then `just up`.

### Updating your installation

Keep previous images, .env, .runtime and Caddy data. Check for vacant realms and prevent new connections during the update. Follow the [rollback guidance](docs/deployment.md#database-migrations).

```sh
just realm list
just db-backup
just setup
just build
just up
just status
```

Run **`just`** to list commands by purpose. Use `just --show rebuild` to inspect a recipe or `just --dry-run rebuild web` to preview a command. The [justfile](justfile) defines the recipes.

### Manage the container stack

Use `just realm list` to inspect the registry. With the stack online, `just realm create frosthold normal_v1` provisions an independent realm. Refresh the client directory to join it. Keep .runtime, .env and the persistent volumes together. Read the [upgrade and rollback procedure](docs/deployment.md#database-migrations) before upgrading an older installation.

| Task | Command |
| --- | --- |
| Check prerequisites, configuration, ports and service availability | `just doctor` |
| Show container health and published ports | `just status` |
| Follow the last 100 log lines and new output | `just logs`, `just logs accounts` or `just realm logs normal` |
| Build native, browser or both | `just build-cli`, `just build-web`, `just build-clients` |
| Apply browser changes | `just rebuild web` |
| Update the account service | `just rebuild accounts` |
| Build the shared realm image once and replace all realm instances | `just rebuild realms` |
| Build application images without replacing running services | `just build` |
| Build and replace all applications | `just rebuild` |
| Restart existing containers with their current settings | `just restart` |
| Apply changed Compose settings and wait for health | `just up` |
| Stop and remove containers while retaining database and CA volumes | `just down` |

After a source edit, use the matching **rebuild** command. It verifies the running image IDs. Restarting a container keeps its existing image and environment.

### Edit with live reload

For frequent edits, keep PostgreSQL and Mailpit in Docker and run the applications on the host. Install Caddy 2.11. If the container stack is running, switch with `just down` followed by `just setup` to free the application ports.

Run each command in a **separate terminal**.

| Process | Command |
| --- | --- |
| Account service | `just dev-accounts` |
| Normal and Hardcore realms | `just dev-realm normal` and `just dev-realm hardcore` |
| Build and serve browser assets for native development | `just dev-web` |
| Caddy HTTPS and WebSocket proxy | `just dev` |

Open the configured HTTPS origin for authenticated play. Native Caddy uses its own CA. Follow the [iterative workflow](docs/development.md#iterative-workflow) for trust setup, CLI connections, optional Rust watching and SSH access. Restart only the native process you changed.

## Verify a change

Choose the smallest check that exercises the change. **`just check` and `just test` run without Docker or a running game.**

| Task | Command |
| --- | --- |
| Check documentation, formatting and generated contracts | `just check` |
| Test configuration, PKI and tooling behavior | `just verify tools` |
| Run routine tooling, Rust and browser tests | `just test` |
| Lint or package the browser target | `just verify wasm`, `just build-web` |
| Check character definitions or engine rules | `just test content`, `just test engine` |
| Test service-free Rust components including preview behavior | `just test`, `just test cli`, `just test accounts`, `just test protocol` |
| Run a server case or account library test with disposable services | `just test-integration server closed_configuration`, `just test-integration accounts mailpit` |
| Lint, check formatting or apply fixes | `just lint`, `just fmt --check`, `just fmt` |
| Run static checks, builds and workspace tests with disposable services | `just check-full` |
| [Preview and capture scenes](docs/development.md#scene-previews) | `just preview tavern`, `just preview combat browser`, `just capture class` |
| Run focused play, Linux journeys, the gallery or deployment | `just verify gameplay`, `just verify e2e`, `just review`, `just test-deployment` |

The Linux journeys, visual review and deployment probes run separately from `just check-full`. See [verification prerequisites](docs/testing/checks.md) for Docker, Python and browser tooling.

### Database and generated files

| Task | Command |
| --- | --- |
| Inspect database connections, save a private backup or apply migrations | `just db-status`, `just db-backup`, `just db-migrate` |
| Regenerate Rust account requests | `just generate` |
| Remove only Cargo incremental build caches | `just clean` |

## How it fits together

```mermaid
flowchart LR
    Clients[Browser and native CLI] -->|HTTPS and WSS| Edge[Caddy]
    Edge -->|Static files| Web[Rust WASM on Nginx]
    Edge -->|API| Accounts
    Edge -->|WebSockets| Realms[Independent realms]
    Realms -->|Private ticket redemption and renewal| Accounts
    Accounts --> AccountDB[(Global account database)]
    Accounts --> SMTP
    Realms --> RealmDB[(One database per realm)]
```

| Location | Responsibility |
| --- | --- |
| [Account service](apps/accounts/) | Global identity, email, sessions and realm directory |
| [Realm server](apps/server/) and [migrations](migrations/) | Rust, Tokio, Axum and SQLx over PostgreSQL |
| [CLI](apps/client/) and [web](apps/web/) | One Rust interface using Ratatui with Crossterm or Ratzilla |
| [Protocol](crates/protocol/) | Rust wire types for both targets |
| [Engine](crates/engine/), [loader](crates/content/) and [content](content/README.md) | Headless character rules and versioned JSON definitions |
| [Realm settings](config/realms/), [Compose](compose.yaml) and [Mailpit](compose.mailpit.yaml) | Realm identities, application services and local dependencies |
| [Tooling](scripts/README.md), [tests](tests/) and [CI](.github/workflows/check.yml) | Developer commands and automated verification |

## Application versions

`just version` shows the checkout. `just status` identifies running images. The three applications expose `termyra --version` (`termyra-client`), `termyra-server --version` and `termyra-accounts --version`. The browser shares the native client version. In play use `/version`. See [release preparation](docs/development.md#application-versions) and the [coordinated upgrade order](docs/development.md#coordinated-update-and-rollback).

## Deploy and operate

The [deployment guide](docs/deployment.md) covers independent releases, TLS, external SMTP, upgrades and recovery. Deployed services run without just. See [configuration](docs/configuration.md) for settings and adding realms, [architecture](docs/architecture/system.md) for runtime boundaries and the [documentation index](docs/README.md) for design and project status.

See [internal certificate operations](docs/pki.md) for operator PKI prerequisites and renewal. The Caddy CA remains independent.

The [shared client decision](docs/decisions/008-unified-client.md) describes the two build targets. Visit PUBLIC_ORIGIN for the browser and use `just cli` for the terminal. Both use the same accounts and realms.
