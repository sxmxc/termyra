---
title: Contributing to Termyra
---
Clone the repository and start with the static checks. The development workflow lists toolchains and how to run each service.

```sh
git clone https://github.com/sxmxc/termyra.git
cd termyra
just check
```

## Where changes belong

- **Clients** share application state, input actions and Ratatui views in `apps/client`. Crossterm handles the native terminal. `apps/web` connects the same screens to Ratzilla, the DOM and WebAssembly. Use `just preview tavern` to exercise a screen without a server.
- **Accounts** owns authentication and the realm directory. Each realm server owns its characters, sessions and saves. Keep SQL and network requests outside the engine. See the [system architecture](https://github.com/sxmxc/termyra/blob/main/docs/architecture/system.md).
- **Protocol** types live in `crates/protocol`. Test both old and new clients against versioned messages. Generate account requests from the [account contract](https://github.com/sxmxc/termyra/blob/main/docs/api/openapi.json).
- **Content** lives under `content`. The loader validates creation definitions and play releases before the headless engine uses them. Run `cargo test --locked -p termyra-content` after changes. Consult the [Dungeon Master guide](https://github.com/sxmxc/termyra/blob/main/docs/product/dungeon-master.md) for incidents, interactions and evidence.

## Before opening a pull request

Exercise the smallest [checks](https://github.com/sxmxc/termyra/blob/main/docs/testing/checks.md) covering the change. Use disposable installations for operations that change state. Describe the player or operator impact, how you verified it and any compatibility limits. Separate application release preparation from ordinary development.
