# Contributing to Termyra

Termyra is a terminal-first online RPG with shared Rust screens for native and browser players. Please follow the [code of conduct](CODE_OF_CONDUCT.md).

Use the [issue forms](https://github.com/sxmxc/termyra/issues/new/choose) for a reproducible bug, feature idea or gameplay experience. Describe the player choice and outcome you want to improve before changing mechanics or balance. Follow the [security policy](SECURITY.md) for vulnerabilities.

## Getting started

For a local stack install just, Node 24+, OpenSSL 3 and Docker Compose with Linux containers. Follow [first checkout](README.md#first-checkout) for configuration, `just setup`, `just up` and trust. For source work see [development](docs/development.md) for Rust, WASM and optional tooling.

- Keep changes focused. Follow [project conventions](AGENTS.md) and the relevant component guide. Pre-stable changes may break older data. Protect current saves and document operational effects.
- Keep rules on the server and simulation reproducible from the same seed, versions and commands. Add focused tests for the affected behavior.
- Use the shared views for both clients. Check keyboard navigation and narrow layouts with `just preview tavern` and `just preview tavern browser`, substituting the affected scene.
- Follow [content authoring](content/README.md) for original definitions and validation. Identify provenance and distinguish functional data from creative work under the [licensing policy](LICENSING.md). Discuss mixed assets before submitting.
- Edit the guide that owns the behavior. Follow [website maintenance](docs/website.md) for Astro and generated references.

Use `just check` while editing. Run `just verify changed` before submitting and add the [checks relevant to your change](docs/testing/checks.md), such as `just test engine` or `just docs-build`. Use disposable services for data tests. In a pull request explain why, link any issue and report what you tested. Include useful screenshots for interface changes and call out breaking changes. Leave unrelated rewrites for another discussion.
