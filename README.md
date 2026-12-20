# Termyra

Termyra is a keyboard-first online RPG for terminals and browsers. Recruit companions, explore private dungeons in turn-based expeditions and meet other players in the tavern.

## Status

[![Release](https://github.com/sxmxc/termyra/actions/workflows/termyra-client-release.yml/badge.svg)](https://github.com/sxmxc/termyra/actions/workflows/termyra-client-release.yml)
[![Application images](https://github.com/sxmxc/termyra/actions/workflows/images.yml/badge.svg)](https://github.com/sxmxc/termyra/actions/workflows/images.yml)
[![Self-hosting archive](https://github.com/sxmxc/termyra/actions/workflows/server-package.yml/badge.svg)](https://github.com/sxmxc/termyra/actions/workflows/server-package.yml)
[![CI Checks](https://github.com/sxmxc/termyra/actions/workflows/check.yml/badge.svg)](https://github.com/sxmxc/termyra/actions/workflows/check.yml)

## Powered by
![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![Ratatui badge](https://img.shields.io/badge/Ratatui-000?logo=ratatui&logoColor=fff)
[![Powered by Ratzilla](https://img.shields.io/badge/Ratzilla-000000?logo=ratatui&logoColor=white)](https://github.com/ratatui/ratzilla)

## Play

[Play in a browser](https://termyra.voidmoose.net) or [install the native client](docs/playing.md#install-the-native-client) when a matching [release](https://github.com/sxmxc/termyra/releases) is available. Verify the archive checksum, extract it and run `termyra` in a terminal.

To join another installation, open its HTTPS site or press **S** on the native title screen. You can also run `termyra --server https://game.example.org`. Accounts belong to one installation. Each realm has its own characters and rules.

[First expedition](docs/playing.md#first-expedition) · [Player guide](docs/playing.md) · [Game rules](docs/product/mechanics.md)

## Self-host

After publication, [verify and extract the server package](docs/deployment.md#self-hosting-archive), configure .env and run `just setup`, `just up` and `just status`. Each installation has independent accounts and realms. [Private registration](docs/configuration.md#account-email) · [Packaged upgrades](docs/deployment.md#packaged-upgrades)

## Develop

[Daily workflow](docs/development.md) · [All commands](scripts/README.md) · [Checks](docs/testing/checks.md) · [Releases](docs/development.md#application-versions) · [Documentation](docs/README.md)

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

For source changes use `just check` and the [smallest relevant tests](docs/development.md#change-impact). Run `just rebuild web`, `just rebuild accounts` or `just rebuild realms` to update selected services. Follow the [backup and rollback procedure](docs/deployment.md#database-migrations) before applying migrations.
