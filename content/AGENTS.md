# Authored RPG content

Keep one authored source per definition. Use one file per race, name pool, background and starting trait, one directory per class and small cohesive lists for related items, packages, specializations, skills and proficiencies. Keep the manifest limited to compatibility and discovery. Never author a monolithic catalog or edit generated artifacts as source.

Preserve stable category-local IDs across moves and display edits. Reference IDs, never file paths, labels or list offsets. Use explicit field names, named attribute values and documented units. Keep narrative, pending designs, grants, restrictions and references separate. Use existing validated capabilities. Never branch on individual content IDs in game logic, execute prose or invent unapproved balance. Label future effects explicitly.

Validate the whole tree with cargo test --locked -p termyra-content. Verify affected creation combinations, compatibility with pinned releases and failure diagnostics. Document schema changes and migrations. Preserve old snapshots and owned items. Never reissue grants on load. See README.md for authoring examples.
