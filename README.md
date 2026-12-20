# Termyra

Termyra is a keyboard-first online RPG for terminals and browsers. Meet other players in the tavern, recruit companions and explore private dungeons in turn-based expeditions.

[Play in the browser](https://termyra.voidmoose.net) · [Install the native client](https://sxmxc.github.io/termyra/install/) · [Documentation](https://sxmxc.github.io/termyra/) · [Game reference](https://sxmxc.github.io/termyra/reference/)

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

[Install the native client](https://sxmxc.github.io/termyra/install/) for a compatible realm and run `termyra`. Press **S** before login to choose another server or run `termyra --server https://game.example.org`. In a browser, open that server’s HTTPS site. One account spans the realms on a server. Each realm has its own characters and rules.

[Player guide](docs/playing.md) · [First expedition](docs/playing.md#first-expedition) · [Game rules](docs/product/mechanics.md)

## Self-host

For a packaged installation, [verify and extract the server archive](docs/deployment.md#self-hosting-archive) when published. Configure `.env`, then run `just setup`, `just up` and `just status`. Keep backups of the databases, configuration and trust material together.

[Self-hosting guide](https://sxmxc.github.io/termyra/self-hosting/) · [Private registration](docs/configuration.md#account-email) · [Updates and recovery](docs/deployment.md#packaged-upgrades)

## First checkout

Install just, Node.js 24+, OpenSSL 3 and Docker Compose with Linux containers and `!reset` support. Customize [.env.example](.env.example) in a private `.env` or let setup create local defaults.

```sh
git clone https://github.com/sxmxc/termyra.git
cd termyra
just setup
just up
just status
```

For local TLS, export the public root with `just ca` and verify its fingerprint before trusting it. Open [the local game](https://localhost:8443/) and use [Mailpit](http://127.0.0.1:8025/) for the verification code. Other installations use their configured public origin and mail provider.

## Launch the native CLI

With stable Rust, Cargo and a linker, run `just cli` from the repository root. It uses the configured origin and obtains the local Compose public CA automatically. See [connection options](scripts/README.md#just-cli) and [sign-in storage](docs/playing.md#account-and-realm-access).

## Develop

Run `just check` and the [smallest relevant tests](docs/development.md#change-impact). For website work only, run `npm --prefix docs ci` and `just docs`.

[Development](https://sxmxc.github.io/termyra/contributing/) · [Daily workflow](docs/development.md) · [Commands](scripts/README.md) · [Repository documentation](docs/README.md) · [CI](https://github.com/sxmxc/termyra/actions)

## Community and licensing

[Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Security](SECURITY.md) · [Licensing and source](LICENSING.md)

Original software and functional definitions use [AGPL-3.0-only](LICENSE). Original documentation uses [CC BY-SA 4.0](LICENSE-CC-BY-SA-4.0.txt). Creative material and branding remain reserved. Separate permission for complete installations containing reserved material is pending.
