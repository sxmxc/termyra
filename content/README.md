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

[play/release.json](play/release.json) pins play release 21 to creation version 1. Keep it separate from character releases. Directories under play contain JSON arrays except for optional [stories](#stories). The same file limits, ID syntax and stable ordering as creation apply. Run `cargo test --locked -p termyra-content` after edits.

- [The Tin Bell](play/tavern.json) supplies the only hub ID, name and description. Keep its ID stable. Every realm uses this definition.
- [Disciplines](play/disciplines/starting.json) reference class IDs and supply hit dice, two saves, resource limits, costs, ability dice, attack attribute and flat healing. The signature occupies slot zero. Use three initial techniques, two class unlocks at 3 and 11 and one pair of path actions at 5 and 20 for each specialization. A path action requires a rider from the shared vocabulary. Give each additional skill a stable numeric ID, name, aim, cost, quick flag and effect. Damaging skills also need dice and an element. Keep a free attack available. See the [catalogue](../docs/playing.md#tactical-combat). [Gear](play/gear/weapons.json) references existing grants. Current packages must have exactly one weapon. No item is granted on load.
- [Enemies](play/enemies/crypt.json) need positive weights and must be referenced by a family to appear. The boss is separate. Use the ordered intent pattern, ally IDs, optional summon template and elemental traits. Support actors can appear without being selected as room leaders. Keep patterns compatible with the [combat vocabulary](../crates/game-types/src/lib.rs) and implement new effects in the engine.
- [Tonics](play/loot/tonics.json) heal a positive flat amount. Each unit weighs one. Capacity limits carried quantity. The boss always carries one. Other enemies can carry one. Unused spoils are retained after extraction or completion.
- Dice accept up to eight additive terms totaling 32 dice, with an optional signed final modifier up to 1000 in magnitude. For example, `2d6+d4-1`. Critical hits double dice and apply the modifier once.

### Play compatibility

Application versions identify independently released binaries. Protocol numbers decide which operations clients and realms can exchange. Play release 21 defines how rules and references are interpreted. Save format 10 defines the stored game structure. PostgreSQL verifies the complete digest of the registered definitions. Startup validates the entire incoming book and compares its mechanics with that baseline.

| Change | Operator action |
| --- | --- |
| Reworded dialogue, tavern or entity names, incident titles, room descriptions, equipment flavor, technique messages, ability display labels or Rust narration | Rebuild the affected application. New interactions use the new wording. Saved journal text can retain the original. |
| Market prices, resale, hiring and storage upgrade fees | Rebuild realms. New quotes use current prices. Buyback keeps the recorded price. Use the original build for exact historical trade replay. |
| Previously unused enemy or equipment ID outside existing pools | Rebuild realms. Startup registers the added IDs and updates save references atomically. Removing them later is incompatible. |
| Added or removed reading, dialogue, blocked interactions, proposals, inscriptions or accords, new adventure pools, changed weights, enemy stats, ability costs, rewards or existing item effects | Change the play release and coordinate rules and content. Ordered draws, issued contracts, active encounters and replay depend on these definitions. The current loader also fixes the skill count and unlock slots. |
| Renamed or removed persistent references, changed ID meanings or incompatible save structures | Change the play release or save format as appropriate. Use matching software and data or [fresh initialization](../docs/deployment.md#fresh-initialization-for-incompatible-development-builds) for incompatible realms. |

A new release number alone cannot convert an existing game. Incompatible changes currently require fresh realm data to adopt. Each family object needs an `observation` of at most 86 bytes for first sight, separate from closer `detail`. Keep these and incident descriptions independent of placement. They are editorial. Keep the forge tuning block complete. Keep adventure names used by issued offers, trap names, object names and aliases stable. Saves store resolved generated equipment. Changes to prose and prices leave those rolls, inventory, RNG and the active expedition untouched. Keep matching builds with backups.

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

In [forge.json](play/forge.json) add eligible bases and families to a material. Cover each wearable family treasure, including advanced drops. Use signed weight adjustments from −3 through 3 and a value premium up to ten. Set a positive modifier draw weight, eligible slots and a typed effect. A suffix changes short naming. Skill matches to the incident and weapon banes against the keeper get five times normal weight. For a unique, choose a base in the family’s rare or advanced pool and two to four compatible effects. Use at most one conditional property per relic. An ordinary modifier can use `{"On":["Brace",3]}` in its effect field. BreakMark, Brace and Rescue accept 1–4 and Disrupt accepts 1. Only Rare and higher ordinary rolls can draw one. See [equipment rules](../docs/product/mechanics.md#equipment-and-item-generation). Copy Fault Line for an example with a magic cost. Keep IDs stable, check both wearers and sale prices, and issue a new play release for changed rules. Run `just test content` and inspect the [field examples](../scripts/README.md#company-previews).

## Stories

[play/stories](play/stories/) contains one JSON object per regular at the Tin Bell. Edric Vale (1), Orla Reed (2), Mara Venn (3), Brother Cael (4), Ysra Dain (5) and Nett (6) each own a single person ID. The file stem is for authors only. Use the [world guide](../docs/design/narrative/README.md) for their histories.

Edit the existing person to add a topic or put a conditional greeting above the fallback. Greeting conditions see earlier meetings. Node variants and replies see the current meeting too. Use variants for changes in wording that keep the same replies. Use a conditional reply when the founder can volunteer something private. A companion in reserve does not qualify. For example, compare Ysra’s second greeting with Cael’s burial verse. Use the person’s `when` to control availability and a room’s `people` to reuse that identity away from home. Keep service choices gated by `tavern` when adding field appearances. Rest, Merchant with storage, Board and Recruitment use the same operations as Services.

Keep later chapters, facts and new nodes in a separate file if useful. Reference the existing person by ID. Use a quest outcome or decision to select an alternative greeting, line or response across files. The `tin_bell_meetings_and_cross_file_extension` test adds a temporary booking to Edric and lets Mara respond. It verifies earlier meetings survive in the test state and that the two catalogues are mechanically different. It does not authorize an in-place upgrade.

For synthetic tests, copy the rest of content into private temporary storage and start with an empty stories directory. The [workshop](../crates/content/tests/fixtures/conversation.json), [crossing](../crates/content/tests/fixtures/crossing.json) and [music lesson](../crates/content/tests/fixtures/lesson.json) are complete, unrelated test inputs. Copy each into its own file. Run `cargo test --locked -p termyra-content --test sources` to exercise these fixtures or `just verify story` for the first two on disposable clients. Never add these files to a production catalogue.

Use any subset of the following arrays in each file. The loader combines up to 128 files before resolving references. Give each definition a positive 32-bit integer ID unique within its kind. Chapters are local to a campaign and outcomes to a quest. Topic and response IDs share one namespace across all people and nodes. Top-level order, room order, filenames and link direction are immaterial. Preserve the order of alternatives and effects. Use one line of plain text per field without control characters or surrounding whitespace. Limits below are in UTF-8 bytes.

### People and dialogue

- `people` (32) need an ID, name (48), description (160) and greetings. Optional title and unidentified introduction each allow 48 bytes. Set `tavern` true, link an existing world `entity` by ID or place the person in a room. A single identity can use several locations. Optional `when` filters entry.
- Give 1–16 greetings in priority order. Each has a `next` node for this person. Give every greeting except the last a `when`. The first match wins before the meeting is recorded. The last is the unconditional fallback.
- `nodes` (2048) need an ID, `person` and `text` (800). Optional `narration` allows 400 bytes. Up to 16 `variants` each have `when` and `text`. The first matching text replaces the base line and shares its responses.
- A person’s `topics` and a node’s `responses` each allow 12 choices. Each needs an ID, label (120) and either a same-person `next` node or a service. Add optional `when`, `check` and `effects`. When no responses qualify the player sees topics again. Use `"end":true` without responses for a closing line. Only explicit input traverses a choice. Ordinary topics can loop.
- A check needs an existing `skill`, `dc` from 1 to 30 and a separate `failure` node. Success goes to `next`. The founder rolls with current modifiers. Set `assist` true to use the best bonus among the founder and conscious deployed companions. A checked choice remembers the result. For distinct consequences place a response on each destination. A choice with effects is consumed on either result and runs its effects only on success.

### Undertakings and facts

A `campaigns` entry has a title and 1–32 `chapters` with IDs and titles (60 bytes per title). A `quests` entry names the campaign and chapter by ID, supplies a title (80) and lists 1–16 `outcomes` with ID and text (100). Both campaign and quest conditions apply to acceptance. Each quest proceeds independently from unknown to active to one outcome. Use outcomes of final quests for endings. Declare `decisions` as integer IDs and `discoveries` as objects with ID and text (100). Limits are 16 campaigns, 64 quests, 512 decisions and 64 discoveries.

A `when` object takes optional `all`, `any` and `none` arrays, up to 24 facts total. Require every all fact, at least one if any is nonempty and no excluded fact. Write one key per fact. For example, `{"all":[{"level":3}],"any":[{"class":"bard"},{"trained":"investigation"}],"none":[{"decided":4}]}`.

| Key | Value |
| --- | --- |
| class, race, background, trait, path | Existing founder class, race, background, selected trait or specialization key |
| level, trained, companion_class | Minimum level 1–20, trained skill ID or deployed companion class ID |
| tavern, adventure | Boolean (false means in the field) or current explicit adventure ID |
| visited, cleared | Current expedition room ID, visited or visited with no enemy remaining |
| examined, read, moved, disabled | Placed world entity ID. Test examination, reading, cleared obstruction or neutralized danger in this expedition |
| item, possession | Founder’s carried good ID or unique placement number, including equipped items. Storage, loans and loose items do not qualify |
| met, discovered, decided, completed | Person, discovery, decision or settled adventure ID respectively |
| active, outcome | Quest ID or pair `[quest,outcome]` |

List up to eight ordered effects as single-key objects. Use `accept` with a quest ID, `finish` with a quest and outcome pair, `discover` or `decide` with a declared ID. A single choice can update a given quest once. Use separate choices for acceptance and completion. Payment and exchanges require a tavern contact. If they can appear in the field too, put `{"tavern":true}` in the response’s `when.all`. `gold` and `xp` grant positive amounts up to 65535 to the founder. `take` and `give` use one ordinary non-tonic good by ID. Take requires an unworn, unrolled, secured, non-favorite item from the pack. Put it before give to free capacity. A failed exchange leaves the whole choice unchanged.

A service choice opens an existing interface and ends the current exchange. Omit `next`, checks and effects. Use `board`, `rest`, `sheet`, `merchant`, `recruit` or `journal`. Normal availability, confirmation and location rules apply. Entering again evaluates greetings and responses afresh. The Crossing surveyor uses this repeatable topic at home.

```json
{"id":546,"label":"Show me your wares.","when":{"all":[{"tavern":true}]},"service":"merchant"}
```

Use one person ID across rooms and the tavern. Link at most one person per entity. Write the introduction and visible description without revealing undisclosed names. Give failed checks and interrupted exchanges a reachable continuation on reentry. In the lesson, response 103 excludes `{"active":80}` and 102 excludes `{"outcome":[81,2]}`. Verify both acceptance orders. Validation catches direct contradictions and cycles, but cannot prove every path.

### Explicit expeditions

Each of up to 32 `adventures` sets a name (60), description (160), objective (120), level (1–20), threat (0–5), bounty (0–65535), destination room ID, rooms and connections. Optional `when` controls listing and departure. A visited, cleared destination suffices by default. Add `requires` using the same all, any and none clauses to require more. The Crossing uses the following fields.

```json
{"destination":"pier","requires":{"all":[{"decided":503},{"possession":555}]}}
```

In the alternative test, place `"entities":["deed"]` at the pier and replace the requirements with `{"any":[{"read":"deed"},{"decided":503}]}`. Either approach qualifies. Examination alone does not establish reading. Room and entity tests in objectives must refer to this layout.

For a particular non-tonic item, use `"item":"dirk","unique":555,"recovered":511` on the room. Use a positive unique ID across all room placements. The optional discovery records pickup even if the item is lost. Ordinary items can recur. A unique stack cannot merge or be sold. The realm skips placement while the company retains it, including storage and reserve equipment. Losing it before completion allows recovery on another attempt. For a handoff after completion, include `{"completed":550}` in `when.all` and use `{"deliver":555}` to take that exact secured, unworn, unprotected item. Ordinary `take` excludes unique items. Once the source is complete, the company cannot drop that unique item while an unused delivery references it. This includes handoffs whose other conditions are still hidden or temporarily false. Storage, loans and the authored delivery remain available. Avoid mutually exclusive delivery branches that leave an unused handoff forever. A linked world witness keeps a separate account. Opening a greeting never supplies mechanical testimony.

Safe completion pays the bounty and normal threat-based completion XP and retires the listing. Optional `completed` and `returned` name decision IDs for completion and safe extraction respectively. A voluntary withdrawal can record return alone. Room discoveries and conversation decisions can survive loss. Check current custody separately.

Supply 2–22 rooms with unique string IDs, names (48), descriptions (90) and unique `at` pairs of signed grid coordinates within ±21. East and south increase x and y. The entrance and withdrawal point at [0,0] cannot be the destination or hold an enemy or discovery. Supply up to 44 undirected pairs of room IDs joining adjacent cardinal neighbors, once per link. Connect every room to the entrance.

A room may set an enemy ID, ground item ID, gold, a discovery ID, and up to 12 people by ID. Combine up to eight world `entities` and feature `objects`. Place each independent entity only once. Incident-specific evidence, accounts and subject substitutions require procedural construction. For objects select the adventure’s `features` family and give each object a `feature` ID from its chest, shrine, clue or rubble definitions. Optional `hazard` uses a trap name from that family and `gold` allows 0–255. Omit the family for layouts without these objects.

The realm validates placements, references, IDs, bounds and direct contradictions. Test conditional reachability and alternate paths in play. Wording, labels, narration and descriptions may change editorially. New IDs, topology, requirements, checks and effects change the pinned mechanics. Rehearse those changes with fresh realm data. Save 10 stores the private facts and current conversation position independently of receipts.
