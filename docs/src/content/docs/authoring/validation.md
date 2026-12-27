---
title: Validation and content compatibility
---

A valid definition can still stop an existing realm from starting. Check the files together, try the affected paths and compare the new catalogue with the one the realm registered.

## Validate a working copy

From the workspace root, use the reference generator for a quick load of both catalogues. It writes the generated wiki pages under `docs/src/content/docs/generated/`. Run it only in your development checkout.

```sh
cargo run --locked -p termyra-content --example reference
```

For the complete production tree run the content suite. This includes tests for particular shipped conversations and adventures. Restore any shortened practice files first.

```sh
cargo test --locked -p termyra-content
```

| Diagnostic | First checks |
| --- | --- |
| Missing dialogue | Compare the NPC’s `dialogue` key with the YAML `with` value. Check the file extension and ensure a single owner. |
| Invalid adventure or disconnected layout | Check the ID in the message, coordinates, connections and room references. Check text lengths too. |
| Invalid pattern, summon, allies or traits | Roles do not require specific actions. Include a summon for Alarm or Toll, including reactions. Keep elemental traits distinct. |
| Invalid site or relationship | Check dependencies, family eligibility and unique member keys. A site and its dependencies must fit within four sites and six slots, including extra controllers. |
| Unsupported request | Check each alternative site and each entity in its pools. Ensure a failed roll leaves a way to meet the terms. |
| Invalid quest | Check for a requirement that depends on that same quest, duplicate outcome IDs or an empty outcome list. |

For examples of rejected changes, read the [source tests](https://github.com/sxmxc/termyra/blob/main/crates/content/tests/sources.rs). Test both outcomes of a check, repeated visits, failure during an exchange and resume after a save. A connected map alone cannot prove that every conditional route remains possible.

Plain prose supports paragraph breaks with two escaped line feeds. UTF-8 byte ceilings are 8192 for authored room descriptions, 4096 for adventure briefings, 2048 for NPC descriptions, discoveries, outcomes and field results, and 1024 for objectives, hints and literal notes. Use up to twelve dialogue parts of at most 4096 bytes each and 8192 bytes combined. Keep quest titles to 160 printable bytes. The complete serialized scene still has a separate transport budget. Test crowded boards and late journals together.

## What happens to existing characters?

The realm registers the creation catalogue by digest. Changing a starting grant or preset changes that identity. A character already owns separate item instances and keeps earlier choices. The realm refuses an incompatible catalogue. It will never rebuild the character with new defaults. Opening paragraphs are editorial and excluded from that digest.

Application versions identify independently released binaries. Protocol numbers decide which operations clients and realms can exchange. Play release 33 defines how rules and references are interpreted. Save format 19 defines the stored game structure. The realm checks the complete digest of the definitions registered in PostgreSQL. Startup validates the entire incoming book and compares its mechanics with that baseline.

| Change | Operator action |
| --- | --- |
| Reworded dialogue, tavern or entity names, field action target names, request wording, room descriptions, equipment flavor, technique messages, ability display labels or Rust narration | Rebuild the affected application. New interactions use the new wording. Saved journal text can retain the original. |
| Market prices, resale, hiring and storage upgrade fees | Rebuild realms. New quotes use current prices. Buyback keeps the recorded price. Use the original build for exact historical trade replay. |
| Fresh independent NPCs with dialogue, independent postings, standalone quests, campaigns or appended chapters and chapter entries using only new quests, adventures, new gameplay options, or previously unused enemy or equipment IDs outside existing pools | Rebuild realms. Startup registers the added IDs and updates save references atomically. Removing them later is incompatible. |
| Added or removed entity reading, entity dialogue, blocked interactions, support conditions, inscriptions or parley rules, new adventure pools, changed weights, enemy stats or reactions, ability costs, rewards, existing item effects or combat timing | Change the play release and coordinate rules and content. Ordered draws, issued offers, active encounters and replay depend on these definitions. Check the required unlock slots on each class. |
| Renamed or removed persistent references, changed ID meanings or incompatible save structures | Change the play release or save format as appropriate. Use matching software and data or [fresh initialization](/termyra/updates/#fresh-initialization-for-incompatible-development-builds) for incompatible realms. |

The [compatibility comparison](https://github.com/sxmxc/termyra/blob/main/crates/content/src/catalogue.rs) checks whether removing additions would reproduce the registered mechanics and ordered selections. Moving a standalone quest into a campaign can restrict acceptance. Adding an otherwise new enemy to an existing pool can change a seeded draw. Neither is a safe independent addition.

Dialogue uses symbolic replies. You can reorder responses, rewrite greetings, split speeches and replace ordinary branches. The catalogue compares each host operation list and its immediate condition by option within the script. Keep eligibility on the consequential choice itself. Test the whole route after changing earlier gates. See [upgrades](/termyra/updates/#independent-updates).

## Try an upgrade safely

Before stable 1.0.0 historical development saves have no guaranteed upgrade path. These checks cover compatible updates within the current format.

1. Keep matching builds and backups. Use a disposable restored copy with a conversation in progress, an issued offer, an active expedition and stored equipment.
2. Restart the native test realm or rebuild its container with the updated tree. Check startup registration. A refused comparison is a reason to inspect the definitions and use the matching software. A new version number cannot convert a save.
3. Compare the restored inventory, generated properties, accepted decisions, available options and active route. Resume and retry a command. Check for duplicate grants and unexpected rerolls. See [integration tests](/termyra/development/testing/) for registration and replay coverage.

:::caution
Keep incompatible builds on separate realm data. Preserve the original installation and its backups. Follow the [operator’s compatibility procedure](/termyra/updates/#independent-updates) before changing a running realm.
:::
