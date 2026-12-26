# Game content

Start with the [authoring handbook](https://sxmxc.github.io/termyra/authoring/) or its [Markdown source](../docs/src/content/docs/authoring/index.md).

- [manifest.json](manifest.json) lists the character creation directories. Use stable category-local IDs for grants and references.
- [play/release.json](play/release.json) identifies the play catalogue and its required creation version. [Play resources](play/) define progression, equipment, opponents, quests, campaigns and adventures.
- [Families](play/families/) choose rooms, creature populations, [features](play/features/) and hazards. Link them by ID. Use the [Dungeon Master guide](../docs/src/content/docs/authoring/dungeon-master.md) for placement, perception and optional sites. Exploration needs no quest.
- [NPCs](play/npcs/) define presence. Keep all appearances of each person in one [native Dramaturge YAML file](play/dialogue/). Follow the [dialogue example](../docs/src/content/docs/authoring/dialogue.md).

From the repository root run `cargo test --locked -p termyra-content`. Review the [compatibility guidance](../docs/src/content/docs/authoring/validation.md) before using edited definitions with a realm. Run `just docs-build` to review the generated reference.
