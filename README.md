# Terminal RPG

A keyboard-first online text RPG in a native terminal or browser. Both clients support verified accounts, recovery, remembered sessions, realm admission, Quick and Custom creation, character selection, inspection, retirement and recovery. Private seeded adventures and shared social spaces are planned. The title is configurable.

## Play locally

Use Node 24 with npm, Docker with recent Compose supporting !reset and Linux containers, and [just](justfile) (tested with 1.59). Run from the repository root. For browser play without a host Rust toolchain use the first command below. Developers with stable Rust, rustfmt, Clippy and a native linker can substitute `just setup` for that command to also migrate and install web dependencies.

```sh
node scripts/setup.mjs --database-only
just up
just ca
```

Verify the fingerprint of target/development-root.crt and trust the public certificate in a dedicated browser profile. Open [the game](https://localhost:8443/) and verify a synthetic account through [Mailpit](http://127.0.0.1:8025/). Use `just cli` with Rust. See [player controls](docs/playing.md).

## Develop

Install just from your package manager or `cargo install just --locked`. Run `just` for groups and `just --show up` to inspect a recipe. Resume with `just doctor`, `just up` and `just status`. Try `just logs normal`, `just rebuild web` or `just down`. Shutdown retains named volumes. Preserve the ignored .env and CA.

Start with [development and change impact](docs/development.md) for authenticated live reload and native services. Use `just check` for fast local checks, `just test` for routine tests or `just test-web Roster` for one change. See the [tool reference](scripts/README.md) and [verification tiers](docs/testing/checks.md) before integration work.

## Deploy

Use the [operator guide](docs/deployment.md) for independent updates, remote clients, trusted ingress, external SMTP and recovery. Deployed services run without just or development tools. See [configuration](docs/configuration.md) and the [documentation index](docs/README.md).

## Architecture and technology

```mermaid
flowchart LR
    Players[Browser and native CLI] -->|HTTPS and WSS| Edge[Caddy]
    Edge -->|Static HTTP| Web[Vite assets on Nginx]
    Edge -->|API| Accounts
    Edge -->|WebSockets| Realms[Independent realms]
    Realms -->|Private ticket redemption and renewal| Accounts
    Accounts --> AccountsDB[(Global accounts)]
    Accounts --> SMTP
    Realms --> DB[(One database per realm)]
```

Rust, Tokio, Axum and SQLx serve accounts and realms on PostgreSQL. Ratatui and Crossterm power the CLI. Vite builds strict TypeScript. Rust owns the Serde protocol and generated browser declarations.

### Repository structure

| Path | Contents |
| --- | --- |
| [apps/accounts](apps/accounts/) and [crates/accounts](crates/accounts/) | Global accounts, migrations, email and directory |
| [apps/server](apps/server/) | HTTP routes, WebSocket sessions, realm registration and server tests |
| [apps/cli](apps/cli/) | Native client and key-handling tests |
| [apps/web](apps/web/) | Browser client, generated protocol types and decoder tests |
| [crates/engine](crates/engine/), [crates/content](crates/content/) and [content](content/README.md) | Headless creation rules and validated versioned definitions |
| [crates/protocol](crates/protocol/) | Shared contract, tests and type generator |
| [config/realms](config/realms/) | Example realm settings |
| [migrations](migrations/) and [compose.yaml](compose.yaml) | Versioned SQL and local PostgreSQL service |
| [scripts](scripts/) and [CI workflow](.github/workflows/check.yml) | Setup, server launch and verification |
| [docs](docs/) | Project decisions, requirements and engineering references |
