# Authoring characters and adventures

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

Narrative text never executes. Describe implemented rules in those fields and mirror them in the typed field guide. Lore and hooks remain narrative. Specializations already grant [active techniques and passives](../docs/product/mechanics.md#class-techniques) through play progression. The pinned play gear defines the weapon, armor and shield contributions. Other possessions carry no implicit combat bonus. There is no recursive effect or inheritance system.

## Balance review and compatibility

The current primary scores favor Strength for Warrior and Paladin, Dexterity for Rogue and Ranger, Intelligence for Mage, Wisdom for Cleric and Druid and Charisma for Warlock and Bard. All kits meet their class requirements. Presets, kit contents, overlap priority and trait designs are provisional. Review the Rogue's low Constitution, duplicate training in Warrior/Soldier and whether parties can avoid camping or travel drawbacks when those systems exist. Most racial features await their corresponding systems. Each original pool has 24 combinations, so popular races can run out of suggested names. Authored names can still be entered directly.

The realm binds one canonical creation catalogue by digest. Keep IDs stable within a release. Changed definitions require a fresh realm. Never reinterpret existing characters using changed defaults.

## Expedition content

Use the [Director guide](../docs/product/dungeon-master.md) for incident selection, objectives, evidence, witness placement, danger, pressure and referrals. Family JSON owns rooms, routes and traps. The play release owns board tiers. Keep identifiers stable and increment the release when changing behavior.

[play/release.json](play/release.json) pins play release 15 to creation version 1. Keep it separate from character releases. Each other directory under play contains JSON arrays. The same file limits, ID syntax and stable ordering as creation apply. Run `cargo test --locked -p termyra-content` after edits.

- [Locations](play/locations/taverns.json) define taverns. Select a default in the release or override it per realm with starting_location.
- [Disciplines](play/disciplines/starting.json) reference class IDs and supply hit dice, two saves, resource limits, costs, ability dice, attack attribute and flat healing. The signature occupies slot zero. Use three initial techniques, two class unlocks at 3 and 11 and one pair of path actions at 5 and 20 for each specialization. A path action requires a rider from the shared vocabulary. Give each additional skill a stable numeric ID, name, aim, cost, quick flag and effect. Damaging skills also need dice and an element. Keep a free attack available. See the [catalogue](../docs/playing.md#tactical-combat). [Gear](play/gear/weapons.json) references existing grants. Current packages must have exactly one weapon. Legacy snapshots lacking one can strike unarmed for d4. No item is granted on load.
- [Enemies](play/enemies/crypt.json) need positive weights and must be referenced by a family to appear. The boss is separate. Use the ordered intent pattern, ally IDs, optional summon template and elemental traits. Support actors can appear without being selected as room leaders. Keep patterns compatible with the [combat vocabulary](../crates/game-types/src/lib.rs) and implement new effects in the engine.
- [Tonics](play/loot/tonics.json) heal a positive flat amount. Each unit weighs one. Capacity limits carried quantity. The boss always carries one. Other enemies can carry one. Unused spoils are retained after extraction or completion.
- Dice accept up to eight additive terms totaling 32 dice, with an optional signed final modifier up to 1000 in magnitude. For example, `2d6+d4-1`. Critical hits double dice and apply the modifier once.

### Play compatibility

The published [play 12 to 13 update](../docs/deployment.md#independent-updates) belongs to realm 0.11.0. Play 15 uses save 5 and requires fresh realm data.

Application versions identify independently released binaries. Protocol numbers decide which operations clients and realms can exchange. Play release 15 defines how rules and references are interpreted. Save format 5 defines the stored game structure. PostgreSQL verifies the complete digest of the registered definitions. Startup validates the entire incoming book and compares its mechanics with that baseline.

| Change | Operator action |
| --- | --- |
| Dialogue, room descriptions, equipment flavor, technique messages, ability display labels or Rust narration | Rebuild the affected application. New interactions use the new wording. Saved journal text can retain the original. |
| Market prices, resale, hiring and storage upgrade fees | Rebuild realms. New quotes use current prices. Buyback keeps the recorded price. Use the original build for exact historical trade replay. |
| New location or previously unused enemy or equipment ID outside existing pools | Rebuild realms. Startup registers the added IDs and updates save references atomically. Removing them later is incompatible. |
| New adventure pools, changed weights, enemy stats, ability costs, rewards or existing item effects | Change the play release and coordinate rules and content. Ordered draws, issued contracts, active encounters and replay depend on these definitions. The current loader also fixes the skill count and unlock slots. |
| Renamed or removed persistent references, changed ID meanings or incompatible save structures | Change the play release or save format as appropriate. Use matching software and data or [fresh initialization](../docs/deployment.md#fresh-initialization-for-incompatible-development-builds) for incompatible realms. |

A new release number alone cannot convert an existing game. Incompatible changes currently require fresh realm data to adopt. Each family object needs an `observation` of at most 86 bytes for first sight, separate from closer `detail`. Keep these and incident descriptions independent of placement. They are editorial. Keep adventure names used by issued offers, trap names, object names and aliases stable. Saves store resolved generated equipment. Changes to prose and prices leave those rolls, inventory, RNG and the active expedition untouched. Keep matching builds with backups.

[Families](play/families/) provide unique names, entry and lair room IDs, ordinary templates, an objective verb, passage narration, weighted enemy references, one boss, hazards and reusable objects. Copy a family file and change its IDs, references and prose. Keep local object IDs unique. Supply Book, Lever, Gate, Chest, Shrine, Rubble and Clue definitions. Each uses an existing rule and accepts additional aliases. Keep names short enough for a 46-cell room panel.

The three inclusive sizes default to 5–8, 9–14 and 15–22. Tier and size are separate. A seeded rotation varies families and name selection. The board shows the midpoint of the authored size band. The keeper occupies a farthest reachable room. Optional gates and hidden passages lead to leaves. The key must be accessible before the lock.

Each family’s exploration block specifies loop, gate and secret chances in percent, a key material, inclusive cache_gold bounds of 1–20 and one to four named traps. Each trap requires a save attribute and a consequence. Use `{"Damage": 2}` for HP, `{"Drain": 1}` for class points (both 1–6), `{"Condition": 1}` or `"Exhaustion"`. A DC 10 save prevents that consequence. Passive notice, disarm and technique targets range from 5 to 30. Clue techniques use Consecrate, Silence or Vent and must name a local trap in neutralizes. Rubble techniques use Interpret, Sneak or Brace to expose the cache safely. Author success and failure text and choose history, engineering, religion, arcana or stealth. Keep the physical alternative available. Reference an existing skill and keep trap names unique. Use `just test content invalid_family` to exercise validation.

The required board_tiers list in [play/release.json](play/release.json) creates one independent contract per entry in authored order. Use 1–24 entries to bound the wire projection. Each tier is an integer 0–3 controlling the existing guards, hazard and bounty rules. Repeated tiers are allowed.

## Inventory and treasure

A good with `"skill": "arcana"` adds one while worn. Without a slot it works while carried, once per skill. Omit skill for ordinary possessions. In [tonics](play/loot/tonics.json), `"treats": 1` clears condition 1. Set healing to zero for a pure treatment. Each drink must heal, restore points or treat a known condition. A family trap’s `save` names an attribute such as `"constitution"`.

[Goods](play/goods/) extend creation IDs with unit weight, description, optional slot and hand use. Creation owns starting display names and proficiency keys. New discoveries supply those fields directly. [Gear](play/gear/) defines weapon style, die, damage type, armor and shields. Main-hand power adds to attack and damage. A bane list grants two extra weapon damage against the named enemy IDs only. Magic modifies class attacks and damage. Defense adds armor class. Skill equipment adds one to that check. Personal goods have no active effects. Materials stack to 20 per provenance and location.

[Family tables](play/treasures/families.json) contain common, uncommon and rare pools. The seed, room and reward source determine the draw independently of combat. Threat, encounters and revealed caches favor better pools. Boss drops draw from rare. First visits to unguarded rooms, cleared enemies and opened caches leave actual items for collection. Preserve IDs in released definitions. Run the content tests and export the [inventory fixtures](../apps/server/examples/inventory.rs) when changing the catalogue.

[Market](play/market.json) belongs to the gameplay snapshot. Reference one known item per listing and set its unit price in gold (2–1000). Basic goods are always stocked. Special goods sell once per completed contract cycle. Valuable goods can only be sold or bought back. The merchant rounds resale down unless the listing specifies a price. Omit personal effects that cannot be sold. The upgrade price buys ten additional storage slots, up to 90.

[Recruitment](play/recruitment.json) groups classes into five draws. Include each base class once. The loader validates each recommended build against creation definitions and pins possible names and equipment with gameplay content. The fee is in gold. Personality labels are narrative.

An optional family `accord` supplies the keeper’s response. Provide an upper BookPage and lower Shrine with clear clues. The generator selects reachable sites independently, including a separate upper Clue for relief. Write an accord that works with either testimony or a writ and avoids repeating the rescue. The server adds the outcome of attempted aid. Match aliases and instructions to executable verbs and keep purely decorative details clear. Omission preserves single-floor generation. See the growth intervals below for Keeper scaling.

Optional family `relief` places the Clue at the entrance. Give its `group` a short label (up to 18 bytes) and set `bonus` to 1–50 XP. Success on the clue technique qualifies the company for that bonus and a remembered favor at successful settlement. See [Glass Garden](play/families/glasshouse.json). Keep each family ID stable across releases.

### Advanced play

- In [disciplines](play/disciplines/starting.json), `mastery` lists increasing levels after unlock. Each reduces cost by one, to a minimum of zero. Omit it for fixed costs. Set `recovery` per discipline. Focus and Energy recover after main actions. Rage and Conviction require free main actions other than fleeing. Set `strength` for Iron, Ward and Sanctuary in absorbed HP, or for Regrowth in turns. A damage rider such as `{"Fury": 6}` supplies its own bonus. [Progression](play/progression.json) owns training levels, wound mortality, Regrowth HP per turn and Burn damage and duration.
- In [field.json](play/field.json), give each condition a unique nonzero numeric ID, name, description and signed attack adjustment. One persistent illness can be active at a time. A new exposure replaces it. Rest clears it. On a [physical obstruction or hazard](play/entities/objects.json), `force` accepts independent `damage`, `drain` and `condition` fields. A hazard’s `treats` applies on successful disarmament. Set the skill, DC and outcomes on the relevant interaction.
- In [Director settings](play/director.json), level offsets follow base board tiers. Rank costs follow Minion, Standard and Elite. The specialist surcharge applies once to enemies with Cover, Mend or Alarm. Set opening and alert armor, company threshold, Keeper divisor, wave size and health percentage here. Armored, Frenzied, Brace, Cover and Mend defaults also live here. In [enemy lists](play/enemies/), use `"reach": "Any"` to bypass front screening or omit it for melee. An enemy with Mend may override `mend` in HP. Summons respect both ends of their natural range.
- In [forge.json](play/forge.json), `pools` controls base item thresholds, threat and source contributions, advanced tier and one-in-N chance. `tuning` controls generated quality separately. Set `modifier_strength`, `bane_damage` and `value_per_effect` for generated properties. [Market](play/market.json) sets resale percentage and the referral discount in gold.

See [techniques and tier policy](../docs/product/mechanics.md#class-techniques). Keep six completion XP entries. In [Director settings](play/director.json), give each threat a budget (5–30 in nondecreasing order) and elite percentage (0–100, zero below budget 10). Set variant chance in percent and companion contribution to 1–60. The [progression](play/progression.json) difficulty block orders HP growth in tenths by Minion, Standard, Elite and Keeper. Other growth intervals count levels above first.

For a new defender, copy a [warren](play/enemies/warren.json) defender under a fresh ID. Try `"levels": [6, 14]`, `"rank": "Standard"`, `"pattern": ["Cover", "Attack"]` and `"variant": "Armored"`. Include eligible allies and add the ID to the family inhabitants and appropriate escort lists. Keep ordinary coverage across levels 1–20 and check each summon reference. See [patrol costs](../docs/product/dungeon-master.md#patrols).

Optional advanced treasure pools join rare rolls from threat 3. Optional resale must be positive and below the listing price. Preserve the previous books and use a new play release for future changes.

### Field and equipment authoring

Use [entities](play/entities/) for portable subjects, readable documents, hazards, physical obstructions, evidence and actors. Group them in [sites](play/sites/) with local relationships, access choices and employer interests. [Populations](play/settings/) combine sites and local people in compatible families. [Events](play/incidents/) require existing circumstances and supply public reports, physical consequences and possible causes. Use [director.json](play/director.json) for selection and pressure. See the [worked examples](../docs/product/dungeon-master.md#define-what-players-can-interact-with). Preserve mechanical properties and relationships across editorial changes.

In [field.json](play/field.json) set training_bonus for race and background skill lists. Overlap counts once. A trait accepts signed skill adjustments, initiative, capacity and an optional travel pair of rooms visited and skill modifier. The luck flag enables the existing reroll. Keep displayed creation text consistent with the mechanic. Validation derives skill attributes and copies the current trade-off text into the play book for inspection.

In [forge.json](play/forge.json) add eligible bases and families to a material. Cover each wearable family treasure, including advanced drops. Use signed weight adjustments from −3 through 3 and a value premium up to ten. Set a positive modifier draw weight, eligible slots and a typed effect. A suffix changes short naming. Skill matches to the incident and weapon banes against the keeper get five times normal weight. For a unique, choose a base actually offered by the family and two to four compatible effects. Copy Fault Line for an example with a magic cost. Keep IDs stable, check both wearers and sale prices, and issue a new play release for changed rules. Run `just test content` and inspect the [field examples](../scripts/README.md#company-previews).
