---
title: Creating content
---

Start with a small edit in a separate working copy. You can see how the game loads a change and how the wiki displays it without running a realm. Follow [development setup](/termyra/development/setup/#get-the-source-and-rust-toolchain) to get the source, Rust, Cargo and a linker. Run commands from its root.

## Change a description

1. Open [weapon goods](https://github.com/sxmxc/termyra/blob/main/content/play/goods/weapons.json) and find `dirk`. Follow its ID to [weapon effects](https://github.com/sxmxc/termyra/blob/main/content/play/gear/weapons.json). The Finesse style makes the description more specific than the one shared with the sword.
2. In the dirk’s `description`, try “Roll the weapon die and add the better of your Strength and Dexterity modifiers.” Keep the key, weight and slot unchanged. The text helps the reader choose a weapon. Editing it has no effect on the die roll.
3. Run `cargo test --locked -p termyra-content`. Resolve any errors before trying the change in a game. Compare the edited record with the original in your diff.
4. With the [documentation tools](/termyra/website/) installed, run `just docs-build` and [preview the site locally](/termyra/website/). Open the [dirk entry](/termyra/reference/equipment/dirk/) in that preview. Check the description alongside its properties and the author’s note. Discard the practice edit when you finish.

## Choose a project

| I want to… | Start here |
| --- | --- |
| Understand how definitions fit together | [The content catalogue](/termyra/authoring/catalogue/) |
| Change a starting build or later training | [Characters and progression](/termyra/authoring/characters/) |
| Equip a company or stock a merchant | [Items and equipment](/termyra/authoring/items/) |
| Add an opponent to a dungeon | [Enemies and encounters](/termyra/authoring/enemies/) |
| Introduce a person who remembers a conversation | [NPCs and dialogue](/termyra/authoring/dialogue/) |
| Track a promise across chapters | [Quests and campaigns](/termyra/authoring/quests/) |
| Draw a particular place with a fixed route | [Authored expeditions](/termyra/authoring/expeditions/) |
| Build a destination, populate it or add optional work | [The Dungeon Master](/termyra/authoring/dungeon-master/) and [families and quests](/termyra/authoring/contracts/) |

Before sharing a change, check [validation and compatibility](/termyra/authoring/validation/). A catalogue can be valid on its own and incompatible with an existing character.
