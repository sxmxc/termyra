---
title: The content catalogue
---

A realm loads definitions before admitting players. A sword definition is shared. Each sword owned by a character is a separate instance. Changing the starting package can change what a new Warrior receives, but opening a save never issues that package again.

## Find the source

Paths below start in [content](https://github.com/sxmxc/termyra/tree/main/content). Use JSON for game resources and native Dramaturge YAML for dialogue.

| Resource | What it decides |
| --- | --- |
| [manifest.json](https://github.com/sxmxc/termyra/blob/main/content/manifest.json) | Creation schema, content version and directories to scan |
| [classes](https://github.com/sxmxc/termyra/tree/main/content/classes/), [backgrounds](https://github.com/sxmxc/termyra/tree/main/content/backgrounds/), [races](https://github.com/sxmxc/termyra/tree/main/content/races/) | Available builds and starting grants |
| [play/release.json](https://github.com/sxmxc/termyra/blob/main/content/play/release.json) | Required creation version, play release, board tiers and sizes |
| [play/disciplines](https://github.com/sxmxc/termyra/tree/main/content/play/disciplines/) and [play/progression.json](https://github.com/sxmxc/termyra/blob/main/content/play/progression.json) | [Class techniques, resources and advancement](/termyra/authoring/characters/) |
| [play/goods](https://github.com/sxmxc/termyra/tree/main/content/play/goods/) and [play/gear](https://github.com/sxmxc/termyra/tree/main/content/play/gear/) | [Item stacks, consumption and equipment effects](/termyra/authoring/items/) |
| [play/enemies](https://github.com/sxmxc/termyra/tree/main/content/play/enemies/) and [play/director.json](https://github.com/sxmxc/termyra/blob/main/content/play/director.json) | [Patrol budgets, enemy patterns and reactions](/termyra/authoring/enemies/) |
| [play/home.json](https://github.com/sxmxc/termyra/blob/main/content/play/home.json) | The company’s home, the Tin Bell in Termyra |
| [play/npcs](https://github.com/sxmxc/termyra/tree/main/content/play/npcs/) and [play/dialogue](https://github.com/sxmxc/termyra/tree/main/content/play/dialogue/) | Who can appear and what each person can say or do |
| [play/quests](https://github.com/sxmxc/termyra/tree/main/content/play/quests/) and [play/campaigns](https://github.com/sxmxc/termyra/tree/main/content/play/campaigns/) | Objectives, outcomes and which quests belong to each chapter |
| [play/adventures](https://github.com/sxmxc/termyra/tree/main/content/play/adventures/) | Fixed geography, interactions and completion requirements |
| [play/families](https://github.com/sxmxc/termyra/tree/main/content/play/families/), [play/sites](https://github.com/sxmxc/termyra/tree/main/content/play/sites/) and [play/entities](https://github.com/sxmxc/termyra/tree/main/content/play/entities/) | Geography, populations, placement and [interactions](/termyra/authoring/dungeon-master/) |
| [play/requests](https://github.com/sxmxc/termyra/tree/main/content/play/requests/) | Optional [payment conditions](/termyra/authoring/contracts/) for generated visits |

Use an existing definition of the same kind as your starting point. Preserve its file shape. For example, a race is a single object and a list of weapons is an array. The loader discovers files in the declared directories without a per-file index. Keep source files regular, UTF-8 and at most 1 MiB each. Use lowercase `.json` for JSON. Keep notes and backup files outside the source tree.

## Choose an identity

Use a stable ID within each category. A creation key takes 1–48 lowercase ASCII letters, digits or underscores. Many play resources use positive numeric IDs instead. A quest outcome number is local to its quest, so reference the pair. Dialogue option keys are local to the speaker’s script. Avoid using list positions, file names or display names to identify a definition.

The loader sorts paths for diagnostics and definitions by ID, except for explicit skill priority. File moves and collection order have no gameplay meaning. Keep order within a definition deliberate. The first package and eligible class option are recommended. Name lists determine draw mapping. Grant order determines which source records an overlap.

Keep descriptions safe to read in public. The [Game Wiki](/termyra/reference/) gets mechanical reference pages from Rust after validation. For an explanation of why a property matters in play, add a note under `docs/notes/` mirroring the reference path, as in [the travel lute](https://github.com/sxmxc/termyra/blob/main/docs/notes/equipment/travel-lute.md). Leave the statistics to the generator. Keep solutions inside [spoiler disclosures](/termyra/website/).
