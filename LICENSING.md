# Termyra licensing and source

Termyra’s original software and functional gameplay definitions use the [GNU Affero General Public License, version 3 only](LICENSE) (AGPL-3.0-only). This covers the engine, clients, realm server, Accounts, protocol, tools, deployment scripts and rules.

Original project documentation by Termyra contributors uses [CC BY-SA 4.0](LICENSE-CC-BY-SA-4.0.txt). Credit the contributors, link to the [original project](https://github.com/sxmxc/termyra) and license, identify changes and share adaptations under the same terms.

Rights to original narrative prose, campaign writing, lore, artwork, logos and branding are reserved. Scope follows the material within a file. For example, the skill grants in content/backgrounds/acolyte.json are functional and its lore is creative. Dungeon rules and story text also coexist in content/play/families/mine.json. The owner has yet to approve separate permission for complete self-hosted installations containing reserved material.

Third-party components, generated third-party templates, assets and supplied reference materials retain their own terms. See Cargo.lock for Rust dependencies and docs/package-lock.json for website tooling.

[Dramaturge 0.3.1](https://github.com/sunsided/dramaturge/tree/v0.3.1) and its model, runtime, syntax, serialization and authoring crates are available under EUPL-1.2 OR MIT OR Apache-2.0. Preserve the applicable upstream notices when distributing them.

## Matching source

Use the [repository](https://github.com/sxmxc/termyra) at the exact revision. The native client prints its revision with `termyra --version`. Official native release tags follow `termyra-client-vX.Y.Z`. Images record org.opencontainers.image.revision. The server archive lists separate source links for the operator files and each image in SOURCE.txt. Check out the matching revision with Git to obtain the code, build scripts and lockfile. See docs/src/content/docs/development/setup.md there for build instructions.
