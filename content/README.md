# Game content

Start with the [authoring handbook](https://sxmxc.github.io/termyra/authoring/) or its [Markdown source](../docs/src/content/docs/authoring/index.md).

- [manifest.json](manifest.json) lists the character creation directories. Use stable category-local IDs for grants and references.
- [play/release.json](play/release.json) identifies the play catalogue and its required creation version. [Play resources](play/) define progression, equipment, opponents, quests, campaigns and adventures.
- [Goods](play/goods/) include equipment and supplies. Add [item use](../docs/src/content/docs/authoring/items.md#consumable-goods) on the good itself. [Disciplines](play/disciplines/) define class techniques. [Enemies](play/enemies/) pair a pattern with optional reactions.
- [Families](play/families/) choose rooms, creature populations, [features](play/features/) and hazards. Link them by ID and [choose capabilities](../docs/src/content/docs/authoring/contracts.md#choose-capabilities) for each feature. The [Dungeon Master guide](../docs/src/content/docs/authoring/dungeon-master.md) shows how [sites](play/sites/) combine [entities](play/entities/). Optional [requests](play/requests/) attach payment to outcomes.
- [Home](play/home.json) defines the company’s base. [NPCs](play/npcs/) define presence. Keep all appearances of each person in one [native Dramaturge YAML file](play/dialogue/). Follow the [dialogue example](../docs/src/content/docs/authoring/dialogue.md).

From the repository root run `cargo test --locked -p termyra-content`. Review the [compatibility guidance](../docs/src/content/docs/authoring/validation.md) before using edited definitions with a realm. Run `just docs-build` to review the generated reference.
