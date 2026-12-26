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

[Your first adventure](https://sxmxc.github.io/termyra/first-adventure/) · [Illustrated controls](https://sxmxc.github.io/termyra/interface/) · [World guide](https://sxmxc.github.io/termyra/world/termyra/)

## Self-host

Before updating a development installation, [check realm compatibility](https://sxmxc.github.io/termyra/updates/#check-an-existing-realm). Alpha.3 requires fresh realm databases for incompatible builds.

Gateway (Caddy) routes HTTPS and realm WebSockets. Existing operators should [transition to Gateway](https://sxmxc.github.io/termyra/updates/#gateway-transition) before updating. Start with [installation and recovery](https://sxmxc.github.io/termyra/self-hosting/). The server archive includes the same operator guides in Markdown. Keep your databases, installation settings and trust material together when changing versions.

## First checkout

Clone the project with `git clone https://github.com/sxmxc/termyra.git` and enter `termyra`. Follow [local setup](https://sxmxc.github.io/termyra/self-hosting/#secure-local-stack) to run the game. For a native development client use [just cli](https://sxmxc.github.io/termyra/development/commands/#just-cli).

[Development](https://sxmxc.github.io/termyra/development/) · [Checks](https://sxmxc.github.io/termyra/development/testing/) · [Content authoring](https://sxmxc.github.io/termyra/authoring/) · [Wiki maintenance](https://sxmxc.github.io/termyra/website/) · [Repository documentation](docs/README.md)

## Community and licensing

[Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Security](SECURITY.md) · [Licensing and source](LICENSING.md)

Original software and functional definitions use [AGPL-3.0-only](LICENSE). Original documentation uses [CC BY-SA 4.0](LICENSE-CC-BY-SA-4.0.txt). Creative material and branding remain reserved. Separate permission for complete installations containing reserved material is pending.
