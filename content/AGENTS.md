# Authored RPG content

Keep one authored source per definition. Use one file per race, name pool, background and starting trait, one directory per class and small cohesive lists for related items, packages, specializations, skills and proficiencies. Keep the manifest limited to compatibility and discovery. Never author a monolithic catalog or edit generated artifacts as source.

Preserve stable category-local IDs across moves and display edits. Reference IDs, never file paths, labels or list offsets. Use explicit field names, named attribute values and documented units. Author specific relationships and narrative here. Keep pending designs, grants, restrictions and references separate. Use existing validated capabilities. Never branch on individual content IDs in game logic, execute prose or invent unapproved balance. Label future effects explicitly.

Keep presence in npcs, exchanges in dialogue, independent objectives in quests, chapter membership in campaigns and placements in adventures. For generated places define capabilities in entities, placement and relationships in sites and optional terms in requests. Reference reusable features by ID. Keep one [Dramaturge YAML file](../docs/src/content/docs/authoring/dialogue.md) per NPC, including every campaign. Use script-local symbolic options. Preserve consequential keys and their gates. Declare decision keys where the decision occurs and journal discoveries with the owning quest or adventure. Test existing navigation alongside new choices.

Validate the whole tree with cargo test --locked -p termyra-content. Verify affected creation combinations, current release validation and failure diagnostics. Document schema changes. Preserve current owned items. Never reissue grants on load. See README.md for authoring examples.

For narrative edits follow the [delegation guidance](../AGENTS.md#narrative-work) and [scene guidance](../docs/design/narrative/writing.md). Treat proposed staging as direction for writing. Verify every playable claim against current conditions and effects.
