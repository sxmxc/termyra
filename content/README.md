# Authoring character creation

Edit the source files here. From the repository root run `cargo test --locked -p termyra-content`. This validates the entire collection and exercises the production creation rules without a server, database or network. The workspace and unit checks include it. Restart native realms after successful validation. Rebuild realm images for Docker.

## Layout and examples

[manifest.json](manifest.json) declares schema and content compatibility and the required source directories. Both versions are 1. Add files directly to these directories. There is no per-file index. Each source must be a regular UTF-8 JSON file up to 1 MiB with a lowercase .json extension. Keep notes outside the source directories. The loader rejects missing or unexpected source entries, unknown fields and broken references. Allow up to 1,024 definitions per category.

| Add or change | Complete examples and contract |
| --- | --- |
| Race | Copy [Elf](races/elf.json), change id, display_name, description and lore. Reference a [pool](names/elf.json) by ID, or add a file in names. Choose trained_skills and zero or one additional_trained_skill_choices as in [Human](races/human.json). Describe future features in pending_capabilities. No racial attribute requirements. |
| Class | Copy the [Warrior directory](classes/warrior/). Edit [class.json](classes/warrior/class.json), with fixed training, options for one pick, equipment proficiencies, packages, default background and a 27-point preset. Use all six named purchased scores, 8–15 each, with distinct plus_two and plus_one keys. Give the class three unique [specializations](classes/warrior/specializations.json). These are independent named entries grouped per class until they have more than an ID and label. |
| Background | Copy [Gravekeeper](backgrounds/gravekeeper.json). Set two different trained skills and unrestricted starting possessions. Record starting knowledge, personal lore, an adventure hook and the pending capability separately. |
| Trait | Copy [Restless](traits/starting/restless.json). Describe both sides of the trade-off in pending fields. List incompatible starting trait IDs in conflicts. Either direction blocks the pair. Mutual conflicts are valid. Self conflicts are invalid. A build accepts zero to two distinct traits. |
| Equipment | Add an object to [weapons](items/weapons.json), [armor](items/armor.json), [implements](items/implements.json) or [possessions](items/possessions.json). Use an empty required_proficiencies list for unrestricted items. Otherwise every listed [proficiency](proficiencies/equipment.json) is required. Add its ID to a [class package](equipment/packages/warrior.json) and reference that package in starting_packages. New category files can use the same list schema. |
| Skill | Add a [skill](skills/core.json) with an attribute and unique positive recommendation_order. Lower numbers come first for open picks. Equipment proficiencies are separate from skill ranks. |

Use unique, stable IDs within each category, 1–48 lowercase ASCII letters, digits or underscores. Labels can change independently. Text must be trimmed, free of controls and 1–200 bytes. Name pools have 1–128 distinct entries per list. Every given name and surname pair must satisfy character naming rules. Availability is decided at creation.

## What works now

The loader sorts paths for diagnostics and definitions by ID, except for explicit skill priority. File moves and collection order have no gameplay meaning. Keep order within a definition deliberate. The first package and eligible class option are recommended. Name lists determine draw mapping. Grant order determines which source records an overlap.

The engine resolves fixed skills from race, class and background in that order. A repeated grant earns an alternative pick for that source. Resolve the class option first, then overlap replacements, then additional racial choices. If all class options are taken the pick opens to remaining skills. Both creation modes use the same point buy, bonuses, training, restrictions and item grants. The realm persists a distinct instance for each grant at confirmation.

Narrative text never executes. Only training and extra choices currently affect racial mechanics. Background knowledge is descriptive information in the pinned release. Checks against knowledge, hooks, pending capabilities, trait trade-offs and specialization abilities have no gameplay effects yet. Do not present these as active powers. The pinned play gear defines the weapon, armor and shield contributions. Other possessions carry no implicit combat bonus. There is no recursive effect or inheritance system.

## Balance review and compatibility

The current primary scores favor Strength for Warrior and Paladin, Dexterity for Rogue and Ranger, Intelligence for Mage, Wisdom for Cleric and Druid and Charisma for Warlock and Bard. All kits meet their class requirements. Presets, kit contents, overlap priority and trait designs are provisional. Review the Rogue's low Constitution, duplicate training in Warrior/Soldier and whether parties can avoid camping or travel drawbacks when those systems exist. Most racial features await their corresponding systems. Each original pool has 24 combinations, so popular races can run out of suggested names. Authored names can still be entered directly.

The realm saves a canonical registry per release in PostgreSQL and pins the digest on each character with its resolved build and grants. This stored release is derived data. Never edit it as source. The prior flat JSON release remains attached to prior characters. No character rewrite or item regrant is needed for this source migration. Keep IDs stable. For incompatible changes introduce explicit version support and test a migration against populated databases before changing the manifest. Never reinterpret existing characters using current defaults.

## Solo expedition content

[play/release.json](play/release.json) pins play release 5 to creation version 1. Keep it separate from character releases. Each other directory under play contains JSON arrays. The same file limits, ID syntax and stable ordering as creation apply. Run `cargo test --locked -p termyra-content` after edits.

- [Locations](play/locations/taverns.json) define taverns. Select a default in the release or override it per realm with starting_location.
- [Disciplines](play/disciplines/starting.json) reference class IDs and supply hit dice, two saves, resource limits, costs, ability dice, attack attribute and flat healing. The signature occupies slot zero. Use three initial techniques, two class unlocks at 3 and 11 and one pair of path actions at 5 and 20 for each specialization. A path action requires a rider from the shared vocabulary. Give each additional skill a stable numeric ID, name, aim, cost, quick flag and effect. Damaging skills also need dice and an element. Keep a free attack available. See the [catalogue](../docs/playing.md#tactical-combat). [Gear](play/gear/weapons.json) references existing grants. Current packages must have exactly one weapon. Legacy snapshots lacking one can strike unarmed for d4. No item is granted on load.
- [Rooms](play/rooms/crypt.json) supply distinct archetypes. Keep at least eight. [Features](play/features/crypt.json) add independently sampled atmosphere. [Enemies](play/enemies/crypt.json) need positive weights and must be referenced by the release to appear. The boss is separate. Use the ordered intent pattern, ally IDs, optional summon template and elemental traits. Support actors can appear without being selected as room leaders. Only old releases use charge_every. Keep patterns compatible with the [combat vocabulary](../crates/game-types/src/lib.rs) and implement new effects in the engine. Never edit stored historical definitions.
- [Tonics](play/loot/tonics.json) heal a positive flat amount. Each unit weighs one. Capacity limits carried quantity. The boss always carries one. Other enemies can carry one. Unused spoils are retained after extraction or completion.
- Dice accept up to eight additive terms totaling 32 dice, with an optional signed final modifier up to 1000 in magnitude. For example, `2d6+d4-1`. Critical hits double dice and apply the modifier once.

Realm startup registers a digest of validated play data. Existing contexts retain their release even at the tavern. New characters and compatible replacement boards use the current definitions. Rest and inspection preserve all offers. Preserve prior releases and explicitly migrate incompatible saves before retiring their readers.

[Families](play/families/) provide unique names, entry and lair room IDs, ordinary templates, an objective verb, passage narration, weighted enemy references, one boss, hazards and reusable objects. Copy a family file and change its IDs, references and prose. Keep local object IDs unique. Supply Book, Lever, Gate, Chest, Shrine, Rubble and Clue definitions. Each uses an existing rule and accepts additional aliases. Keep names short enough for a 46-cell room panel. The original fragments remain for legacy construction.

The three inclusive sizes default to 5–8, 9–14 and 15–22. Tier and size are separate. A seeded rotation varies families and name selection. The board shows the midpoint of the authored size band. The keeper occupies a farthest reachable room. Optional gates and hidden passages lead to leaves. The key must be accessible before the lock. Releases 1 and 2 retain their original generators.

Each family’s exploration block specifies loop, gate and secret chances in percent, a key material, inclusive cache_gold bounds of 1–20 and one to four named traps. Trap damage ranges from 1 to 6. Passive notice, disarm and technique targets range from 5 to 30. Clue techniques use Consecrate, Silence or Vent and must name a local trap in neutralizes. Rubble techniques use Interpret, Sneak or Brace to expose the cache safely. Author success and failure text and choose history, engineering, religion, arcana or stealth. Keep the physical alternative available. Reference an existing skill and keep trap names unique. Use `just test content invalid_family` to exercise validation.

The optional board_tiers list in [play/release.json](play/release.json) creates one independent contract per entry in authored order. Use 1–24 entries to bound the wire projection. Each tier is an integer 0–3 controlling the existing guards, hazard and bounty rules. Repeated tiers are allowed. Omission preserves the original 0, 1, 2, 3 draw order for pinned releases. A new release never rerolls an existing board.

## Inventory and treasure

[Goods](play/goods/) extend creation IDs with unit weight, description, optional slot and hand use. Creation owns starting display names and proficiency keys. New discoveries supply those fields directly. [Gear](play/gear/) defines weapon style, die, damage type, armor and shields. Main-hand power adds to attack and damage. A bane list grants two extra weapon damage against the named enemy IDs only. Magic modifies class attacks and damage. Defense adds armor class. Skill equipment adds one to that check. Personal goods have no active effects. Materials stack to 20 per provenance and location.

[Family tables](play/treasures/families.json) contain common, uncommon and rare pools. The seed, room and reward source determine the draw independently of combat. Threat, encounters and revealed caches favor better pools. Boss drops draw from rare. First visits to unguarded rooms, cleared enemies and opened caches leave actual items for collection. Preserve IDs in released definitions. Run the content tests and export the [inventory fixtures](../apps/server/examples/inventory.rs) when changing the catalogue.

[Market](play/market.json) belongs to the gameplay snapshot. Reference one known item per listing and set its unit price in gold (2–1000). Basic goods are always stocked. Special goods sell once per completed contract cycle. Valuable goods can only be sold or bought back. The merchant pays half the unit price rounded down. Omit personal effects that cannot be sold. The upgrade price buys ten additional storage slots, up to 90.

[Recruitment](play/recruitment.json) groups classes into five draws. Include each base class once. The loader validates each recommended build against creation definitions and pins possible names and equipment with gameplay content. The fee is in gold. Personality labels are narrative.

An optional family `accord` supplies the keeper’s response. The generator places a Book and Shrine across a stair on an open route. Author a writ and altar with clear clues for these families. Omission preserves single-floor generation. Optional progression `difficulty` arrays hold four nondecreasing tier bonuses to keeper HP, attack and damage. `escort_hp` adds keeper HP per deployed companion. Omission keeps historical encounter values. Old saves default to no accord and no contact bonuses. Keep the original pinned catalogue through settlement.

Optional family `relief` places the Clue at the entrance. Give its `group` a short label (up to 18 bytes) and set `bonus` to 1–50 XP. Success on the clue technique qualifies the company for that bonus and a remembered favor at successful settlement. See [Glass Garden](play/families/glasshouse.json). Keep each family ID stable across releases.

### Advanced play

See [techniques and tier policy](../docs/product/mechanics.md#release-5-techniques). Keep all six tier entries for keeper health, attack, damage and completion XP. Optional advanced treasure pools join rare rolls from threat 3. Optional resale must be positive and below the listing price. Preserve the previous books and use a new play release for future changes.
