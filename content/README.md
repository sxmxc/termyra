# Authoring characters and adventures

The [public reference](../docs/website.md) reads these validated definitions. Run `just docs-build` to review new entries. Keep solutions, dialogue and hidden outcomes out of public names and descriptions.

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

[play/release.json](play/release.json) pins play release 29 to creation version 1. Keep it separate from character releases. Directories under play contain JSON arrays except for [dialogue](#people-and-dialogue). The same file limits, ID syntax and stable ordering as creation apply. Run `cargo test --locked -p termyra-content` after edits.

- [The Tin Bell](play/tavern.json) supplies the only hub ID, name and description. Keep its ID stable. Every realm uses this definition.
- [Disciplines](play/disciplines/starting.json) reference class IDs and supply hit dice, two saves, resource limits, costs, ability dice, attack attribute and flat healing. The signature occupies slot zero. Use three initial techniques, two class unlocks at 3 and 11 and one pair of path actions at the first two path levels (5 and 10) for each specialization. A path action requires a rider from the shared vocabulary. Give each additional skill a stable numeric ID, name, aim, cost, quick flag and effect. Damaging skills also need dice and an element. Keep a free attack available. See the [catalogue](https://sxmxc.github.io/termyra/playing/combat/). [Gear](play/gear/weapons.json) references existing grants. Current packages must have exactly one weapon. No item is granted on load.
- [Enemies](play/enemies/crypt.json) need positive weights and must be referenced by a family to appear. The boss is separate. Use the ordered intent pattern, ally IDs, optional summon template and elemental traits. Support actors can appear without being selected as room leaders. Keep patterns compatible with the [combat vocabulary](../crates/game-types/src/lib.rs) and implement new effects in the engine.
- [Tonics](play/loot/tonics.json) heal a positive flat amount. Each unit weighs one. Capacity limits carried quantity. The boss always carries one. Other enemies can carry one. Unused spoils are retained after extraction or completion.
- Dice accept up to eight additive terms totaling 32 dice, with an optional signed final modifier up to 1000 in magnitude. For example, `2d6+d4-1`. Critical hits double dice and apply the modifier once.

### Play compatibility

Application versions identify independently released binaries. Protocol numbers decide which operations clients and realms can exchange. Play release 29 defines how rules and references are interpreted. Save format 14 defines the stored game structure. PostgreSQL verifies the complete digest of the registered definitions. Startup validates the entire incoming book and compares its mechanics with that baseline.

| Change | Operator action |
| --- | --- |
| Reworded dialogue, tavern or entity names, field action target names, incident titles, room descriptions, equipment flavor, technique messages, ability display labels or Rust narration | Rebuild the affected application. New interactions use the new wording. Saved journal text can retain the original. |
| Market prices, resale, hiring and storage upgrade fees | Rebuild realms. New quotes use current prices. Buyback keeps the recorded price. Use the original build for exact historical trade replay. |
| Fresh independent NPCs with dialogue, independent employer postings, standalone quests, campaigns or appended chapters and chapter entries using only new quests, adventures, new gameplay options, or previously unused enemy or equipment IDs outside existing pools | Rebuild realms. Startup registers the added IDs and updates save references atomically. Removing them later is incompatible. |
| Added or removed entity reading, entity dialogue, blocked interactions, proposals, inscriptions or accords, new adventure pools, changed weights, enemy stats, ability costs, rewards or existing item effects | Change the play release and coordinate rules and content. Ordered draws, issued contracts, active encounters and replay depend on these definitions. The current loader also fixes the skill count and unlock slots. |
| Renamed or removed persistent references, changed ID meanings or incompatible save structures | Change the play release or save format as appropriate. Use matching software and data or [fresh initialization](../docs/src/content/docs/hosting/updates.md#fresh-initialization-for-incompatible-development-builds) for incompatible realms. |

Play 29 uses symbolic replies and save 14. Reorder responses, rewrite greetings, split speeches and replace ordinary branches freely. The catalogue compares each host operation list and its immediate condition by option within the script. Keep eligibility on the consequential choice itself. Test the whole route after changing earlier gates. See [upgrades](../docs/src/content/docs/hosting/updates.md#independent-updates).

A new release number alone cannot convert an existing game. Incompatible changes currently require fresh realm data to adopt. Each family object needs an `observation` of at most 86 bytes for first sight, separate from closer `detail`. Keep these and incident descriptions independent of placement. They are editorial. Keep the forge tuning block complete. Keep adventure names used by issued offers, trap names, object names and aliases stable. Saves store resolved generated equipment. Changes to prose and prices leave those rolls, inventory, RNG and the active expedition untouched. Keep matching builds with backups.

[Families](play/families/) provide unique names, entry and lair room IDs, ordinary templates, an objective verb, passage narration, weighted enemy references, one boss, hazards and ordered IDs from [features](play/features/). Share an ID only for the same definition. Choose floor layout with `lower_floor` independently of accord wording. Supply Book, Lever, Gate, Chest, Shrine, Rubble and Clue definitions. Each uses an existing rule and accepts additional aliases. Keep names short enough for a 46-cell room panel.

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

Every race, background and class needs a nonempty `opening` paragraph. Write about upbringing, work ending and arrival at the Tin Bell respectively. Read different combinations aloud. Keep the whole introduction near 150–250 words. Prose is editorial and rebuilt for the Journal. It does not enter the creation or play digest.

In [progression](play/progression.json), keep decision levels distinct. Set `attributes`, `expert`, `master`, `mastery` and four ascending `path_levels` for entry, second technique, choice and culmination. Each path supplies a description, skill, first and late feature, two different directions and two cumulative capstone grants. Match technique unlocks to the first two levels. Set `retraining_per_level` in gold (1–100).

- In [disciplines](play/disciplines/starting.json), `growth` lists ordered [level, capacity increase] pairs. A technique’s `mastery` offers up to four alternatives such as `"Efficient"` (cost above one), `{"Pair":"d6"}`, `{"Focus":"2d8"}`, `{"Damage":"d8+2"}`, `{"Control":"Interrupt"}`, `{"Healing":4}` or `{"Strength":7}`. Healing adds HP and strength replaces potency. Keep enough distinct earlier techniques for every path. Order matters for recommendations and persisted selections. Changing these rules requires a play release. Set `recovery` per discipline. Focus and Energy recover after main actions. Rage and Conviction require free main actions other than fleeing. Set `strength` for Iron, Ward and Sanctuary in absorbed HP, or for Regrowth in turns. A damage rider such as `{"Fury": 6}` supplies its own bonus. [Progression](play/progression.json) owns training levels, wound mortality, Regrowth HP per turn and Burn damage and duration.
- In [field.json](play/field.json), give each condition a unique nonzero numeric ID, name, description and signed attack adjustment. One persistent illness can be active at a time. A new exposure replaces it. Rest clears it. On a [physical obstruction or hazard](play/entities/objects.json), `force` accepts independent `damage`, `drain` and `condition` fields. A hazard’s `treats` applies on successful disarmament. Set the skill, DC and outcomes on the relevant interaction.
- In [Director settings](play/director.json), level offsets follow base board tiers. Rank costs follow Minion, Standard and Elite. The specialist surcharge applies once to enemies with Cover, Mend or Alarm. Set opening and alert armor, company threshold, Keeper divisor, wave size and health percentage here. Armored, Frenzied, Brace, Cover and Mend defaults also live here. In [enemy lists](play/enemies/), use `"reach": "Any"` to bypass front screening or omit it for melee. An enemy with Mend may override `mend` in HP. Summons respect both ends of their natural range.
- In [forge.json](play/forge.json), `pools` controls base item thresholds, threat and source contributions, advanced tier and one-in-N chance. `tuning` controls generated quality separately. Set `modifier_strength`, `bane_damage` and `value_per_effect` for generated properties. [Market](play/market.json) sets resale percentage and the referral discount in gold.

See [techniques and tier policy](../docs/product/mechanics.md#class-techniques). Keep six completion XP entries. In [Director settings](play/director.json), give each threat a budget (5–30 in nondecreasing order) and elite percentage (0–100, zero below budget 10). Set variant chance in percent and companion contribution to 1–60. The [progression](play/progression.json) difficulty block orders HP growth in tenths by Minion, Standard, Elite and Keeper. Other growth intervals count levels above first.

For a new defender, copy a [warren](play/enemies/warren.json) defender under a fresh ID. Try `"levels": [6, 14]`, `"rank": "Standard"`, `"pattern": ["Cover", "Attack"]` and `"variant": "Armored"`. Include eligible allies and add the ID to the family inhabitants and appropriate escort lists. Keep ordinary coverage across levels 1–20 and check each summon reference. See [patrol costs](../docs/product/dungeon-master.md#patrols).

Optional advanced treasure pools join rare rolls from threat 3. Optional resale must be positive and below the listing price. Preserve the previous books and use a new play release for future changes.

### Field and equipment authoring

Use [entities](play/entities/) for portable subjects, readable documents, hazards, physical obstructions, evidence and actors. Group them in [sites](play/sites/) with local relationships, access choices and employer interests. [Populations](play/settings/) combine sites and local people in compatible families. [Events](play/incidents/) require existing circumstances and supply public reports, physical consequences and possible causes. Use [director.json](play/director.json) for selection and pressure. See the [worked examples](../docs/product/dungeon-master.md#define-what-players-can-interact-with). Preserve mechanical properties and relationships across editorial changes.

In [field.json](play/field.json) set training_bonus for race and background skill lists. Overlap counts once. A trait accepts signed skill adjustments, initiative, capacity and an optional travel pair of rooms visited and skill modifier. The luck flag enables the existing reroll. Keep displayed creation text consistent with the mechanic. Validation derives skill attributes and copies the current trade-off text into the play book for inspection.

On a modifier, restrict eligible rolls with `bases` alongside slots. For example, `{"Path":["assassin","BreakMark",4]}` requires the Assassin path to use the bonus. `Class` takes a class ID in the same position. Supply only proficient bases for that class. `On` takes just the trigger and amount. A roll stores the resolved effect, never a pointer to a mutable pool. Use `undiscovered` with an existing discovery ID in an availability check when a later outcome can bring somebody back. The catalogue allows forty NPC definitions including field witnesses.

In [forge.json](play/forge.json) add eligible bases and families to a material. Mythril is available for selected bases in the mine, archive and crypt. The material adjusts weight and value independently of conditional effects. Cover each wearable family treasure, including advanced drops. Use signed weight adjustments from −3 through 3 and a value premium up to ten. Set a positive modifier draw weight, eligible slots and a typed effect. A suffix changes short naming. Skill matches to the incident and weapon banes against the keeper get five times normal weight. Matching class and path effects also receive this weight outside trail finds. Wearable uncommon and rare family bases with sale quotes can appear as forged consignments on completion. For a unique, choose a base in the family’s rare or advanced pool and two to four compatible effects. Use at most one conditional property per relic. An ordinary modifier can use `{"On":["Brace",3]}` in its effect field. BreakMark, Brace and Rescue accept 1–4 and Disrupt accepts 1. Only Rare and higher ordinary rolls can draw one. See [equipment rules](../docs/product/mechanics.md#equipment-and-item-generation). Copy Fault Line for an example with a magic cost. Keep IDs stable, check both wearers and sale prices, and issue a new play release for changed rules. Run `just test content` and inspect the [field examples](../scripts/README.md#company-previews).

## Contract sources

Edit the affected group's `employers` in [sites](play/sites/locations.json). The [Director](../docs/product/dungeon-master.md) offers only work the resulting incident supports. A survey can support a rescue under an obstruction or an investigation with evidence. A property group can request recovery of a displaced shipment. Choose local keys from the group, or the cause’s trace for an investigation. Test each pairing against the actual reports and possible subjects.

For example, this additional employer belongs to the survey group. It can ask for either kind of help.

```json
{
  "source": 1,
  "request": "Harrowden mine office · Mara filed your freight run.",
  "when": {"all": [{"outcome": [12, 1]}, {"discovered": 102}]},
  "bonus": 6,
  "goals": [
    {"change": "Rescue", "targets": ["workers"]},
    {"change": "Investigate", "targets": ["trace"]}
  ]
}
```

- Leave `source` absent for the ordinary draw. Its employer order and goals are pinned. To add independent work, use an unused positive source ID through 1024. Keep the same group and ID thereafter. The combined limit is 24 ordinary slots and independent postings, with at most 16 employers per group.
- Write a short public `request` (64 UTF-8 bytes) explaining the connection. Include the origin. Use `npc` to show an existing person’s name or identify the commissioning office in the request itself. The offer can come from elsewhere. It does not place the employer at the inn.
- On independent postings, use the [usual requirements](#undertakings-and-facts) in `when`. Use persistent knowledge for discoveries made in the field. The board checks eligibility at home. Omit `bonus` for base pay or add up to 80 gold to the completion bounty. Give 1–12 achievable goals.
- For a personal job, add the request to the person’s one dialogue. Put `accept` on the answer that commits the founder. Require the active quest in the option’s `when` and set `finish` to its quest and ending IDs. Successful extraction records that outcome. A declined request or unfinished expedition cannot record success. See [Elian](play/dialogue/elian.yaml), [her quest](play/quests/roads.json) and the medicine group.
- A fresh independent posting leaves earlier draws intact. Changing the goals, conditions, source, site or compensation of an existing posting changes mechanics. Appending new quests or chapters preserves existing positions and membership. Moving a standalone quest under an existing campaign could restrict it and is incompatible.

## Stories

Use the [world guide](../docs/design/narrative/README.md) for the six permanent inhabitants. Keep test catalogues such as the [workshop](../crates/content/tests/fixtures/conversation/) and [crossing](../crates/content/tests/fixtures/crossing/) outside production. Run `just verify people` for production and `just verify story` for disposable fixtures.

### People and dialogue

A recorded meeting adds an entry even when the person leaves. Keep the name, title and description safe to reveal at first contact. An optional NPC `journal` array holds up to twelve notes. Each has an optional ordinary `when` and a `source` such as `{"discovery":107}`, `{"outcome":[40,2]}` or `{"text":"A newly learned detail."}`. References appear only after that discovery or exact outcome. Gate new information in literal notes with explicit conditions. See [Brin](play/npcs/brin.json). These notes never grant knowledge.

The tavern and authored rooms may provide `descriptions` in addition to the default description. An authored expedition may provide `unfinished` for withdrawal, abandonment or defeat. Each list has up to twelve editorial passages with `when` requirements and `text`. The first match replaces the default description or adds a line to the unfinished receipt. Keep tavern text within 120 bytes, rooms within 8192 and unfinished lines within 1024. These conditions only select prose. Access, work and rewards retain their own gates.

Plain prose supports paragraph breaks with two escaped line feeds. UTF-8 byte ceilings are 8192 for authored room descriptions, 4096 for adventure briefings, 2048 for NPC descriptions, discoveries, outcomes and field results, and 1024 for objectives, hints and literal notes. Use up to twelve dialogue parts of at most 4096 bytes each and 8192 bytes combined. Keep quest titles to 160 printable bytes. The complete serialized scene still has a separate transport budget. Test crowded boards and late journals together.

Add an independent person in [npcs](play/npcs/) with a stable positive ID, presence and a conversation key. For example, [Ysra](play/npcs/ysra.json) needs no quest. Use `tavern`, a world `entity` or the room’s `people` list. Optional `when` filters presence. Never reuse an ID for a different person. Names and titles can change.

For example, copy the shape of [Ysra’s entry](play/npcs/ysra.json) with a fresh ID and key. Here is the independent [workshop contact](../crates/content/tests/fixtures/conversation/npcs/printer.json). The conversation key must match the `with` field in the dialogue file.

```json
[{"id":5,"name":"Printer","description":"Ink stains both sleeves.","tavern":true,"dialogue":"printer"}]
```

Write one native Dramaturge 0.3 YAML file under [play/dialogue](play/dialogue/) for that person. Put every campaign appearance in it. This small workshop example uses the printer above.

```yaml
with: printer
start: [returning, welcome]
nodes:
  welcome:
    say: The press is broken.
    options:
      - id: labels
        say: What do you print?
        remember: [asked]
        go: labels
  labels:
    say: Labels, mostly.
    next: end
  returning:
    when: remembers(printer, asked)
    say: Back again?
    next: welcome
```

Dramaturge tries `start` in order before recording the meeting. Finish with an unconditional entry. For a first-visit test that depends on the absence of a meeting, use a silent entry (`say: ''`) with `next` pointing to the actual greeting. See [Nett](play/dialogue/nett.yaml). Only the entry needs that guard. The conversation sees the new meeting. The People journal reads the same meeting record.

Use `go` for an option’s destination and `next` for automatic continuation. `next: end` leaves the final line on screen. Keep automatic chains within twelve steps and their destinations unconditional. Use a spoken node as the destination of a question. To revisit a topic, point the choice back to its named node. Put common options on a silent node and point several exchanges at it, as in [Edric](play/dialogue/edric.yaml). An empty filtered menu still permits leaving. Keep option labels within 120 bytes and use at most twelve options. Use a meaningful option key unique within the file, up to 48 lowercase ASCII letters, digits or underscores. Keep the key for a check or grant even if you move it. For example, Brin’s `join_supper` can coexist with another speaker’s `join_supper`. Keep a node key to resume visits there. Removing it closes the exchange on next load. Keep personal memory keys and variant owners stable to retain those recollections and readings.

For a committed scene, a silent `start` entry can use `when: leaving_bench or leaving_door` and `next` to point to a short reminder with the outstanding choice. Each suffix names the first saved node of a visible exchange. Include the reminder itself to handle repeated Back. Only use positive alternatives of existing node keys on these entries. Before commitment and after the final reply, leave normally. See [Brin](play/dialogue/brin.yaml). Test each interruption, including resumption with no previous client history.

Use native `when` expressions with `and`, `or`, `not` and parentheses. Write the [game facts](#undertakings-and-facts) as `class_bard`, `trained_survival`, `active_21`, `outcome_20_1`, `companion_bard`, `tavern` or `not tavern`. Use `member_bard` for a hired Bard including reserves, and `companion_bard` for a deployed one. Keep NPC availability and permanent knowledge in their existing systems. Use `remember` on a choice for a personal recollection and `not remembers(printer, asked)` to hide a one-time question. A memory by itself leaves a question repeatable. Each NPC recalls its own subjects for that character. A mechanical grant such as an item or discovery uses a durable receipt. Put a repeatable question and a one-time reward on separate choices.

The first `say` defaults to the conversation owner. Use `lines` for ordered exchanges. A speaker can be another NPC’s dialogue key, `player`, `action`, `player_action` or `narration`. See [Brin](play/dialogue/brin.yaml). Use a YAML literal block with `|-` for paragraphs. A list under `say` can contain a default line and conditional fragments. Use `replaces: true` on a fragment to replace earlier text. Put the highest priority replacement last. For variation use a stable fragment `key` and a native mode such as `cycle` with `variants`. Progress advances when the player acts or leaves. Redrawing never advances it.

This [tested exchange](../crates/content/tests/sources.rs) alternates speech with actions. A guest uses the key from their NPC definition. Only include a guest on a path that may disclose their name. Speaking in someone else’s scene does not record a separate meeting.

```yaml
bound:
  say: One moment.
  lines:
    - {speaker: player, say: Thank you.}
    - {speaker: action, say: The binder opens the book.}
    - {speaker: player_action, say: You take it.}
    - {speaker: narration, say: Rain starts.}
    - {speaker: edric, say: Mind the pages.}
  next: end
```

[The workshop](../crates/content/tests/fixtures/conversation/dialogue/printer.yaml) checks the press with this choice.

```yaml
- id: fault
  say: Show me the press.
  when: active_2
  then:
    - check: {skill: investigation, dc: 13}
  go: fault
```

Start `then` with the skill and DC (1–30). Add `assist: true` to use the best bonus among the founder and conscious deployed companions. The same command always uses the recorded result. Gate text and follow-ups on `passed_fault` and `not passed_fault`. See [Iven](play/dialogue/iven.yaml) for a success-only discovery and two different continuations. A check with a mechanical grant spends its opportunity on either result. A rejected exchange spends nothing.

Keep mechanical changes on deliberate choices. The typed `then` list uses the [operations below](#undertakings-and-facts). To open a service, use one operation and end the exchange, as in [Ada](../crates/content/tests/fixtures/crossing/dialogue/ada.yaml).

```yaml
- id: merchant
  say: Show me your wares.
  when: tavern
  then: [{service: merchant}]
  go: end
```

Services include `board`, `rest`, `sheet`, `merchant`, `recruit`, `retrain` and `journal`. Normal location and authorization rules apply. A service may be visited again.

### Undertakings and facts

A [quest](play/quests/breakfast.json) supplies its own title (80 bytes), optional requirements and 1–16 outcomes with local IDs and text (100 bytes). No chapter is required. A [campaign](play/campaigns/) groups quest IDs into chapters and can gate participation with founder facts. Express progression through requirements and explicit choices. In the [workshop](../crates/content/tests/fixtures/conversation/), response `thanks` accepts quest 2. A failed investigation offers a mechanic. A follow-up quest could require `{"when":{"all":[{"outcome":[2,2]}]}}` to offer work with that mechanic only after hiring them. Both campaign and quest conditions apply to acceptance. Each quest proceeds independently from unknown to active to one outcome. Use outcomes of final quests for endings. A `decide` effect or an adventure’s `completed` or `returned` field declares a persistent decision key. Conditions use `decided` with that key. Put journal entries in the relevant quest or adventure’s `discoveries` list. Give each a globally unique positive ID and text (100 bytes). A dialogue effect can record that discovery even before acceptance. Room arrivals and unique recoveries can do the same. Use the resulting `discovered` fact directly when knowledge is sufficient. Limits are 16 campaigns, 64 quests, 512 decisions and 64 discoveries.

Outside YAML, a `when` object takes optional `all`, `any` and `none` arrays, up to 24 facts total. Require every all fact, at least one if any is nonempty and no excluded fact. Write one key per fact. For example, `{"all":[{"level":3}],"any":[{"class":"bard"},{"trained":"investigation"}],"none":[{"decided":"printer_helped"}]}`.

| Key | Value |
| --- | --- |
| class, race, background, trait, path | Existing founder class, race, background, selected trait or specialization key |
| level, trained, member_class, companion_class | Minimum level 1–20, trained skill ID, hired or deployed companion class ID |
| tavern, adventure | Boolean (false means in the field) or current explicit adventure ID |
| visited, cleared | Current expedition room ID, visited or visited with no enemy remaining |
| examined, read, moved, disabled | Placed entity ID or, for examination and reading, feature ID. Test examination, reading, cleared obstruction or neutralized danger in this expedition |
| item, possession | Founder’s carried good ID or unique placement number, including equipped items. Storage, loans and loose items do not qualify |
| met, discovered, decided, completed | Person, discovery, decision or settled adventure ID respectively |
| active, resolved, outcome | Quest ID for an open quest, quest ID for any recorded ending, or pair `[quest,outcome]` for one ending |

List up to eight ordered effects as single-key objects. Use `accept` with a quest ID, `finish` with a quest and outcome pair, `discover` with a discovery ID or `decide` with a stable key. A single choice can update a given quest once. Use separate choices for acceptance and completion. Payment and exchanges require a tavern contact. If they can appear in the field too, require `tavern` in the option’s `when`. `gold` and `xp` grant positive amounts up to 65535 to the founder. `take` and `give` use one ordinary non-tonic good by ID. Take requires an unworn, unrolled, secured, non-favorite item from the pack. Put it before give to free capacity. A failed exchange leaves the whole choice unchanged.

Use one person ID across rooms and the tavern. Link at most one person per entity. Write the introduction and visible description without revealing undisclosed names. Give failed checks and interrupted exchanges a reachable continuation on reentry. In the lesson, response `stalls` excludes `active_80` and `lead` excludes `outcome_81_2`. Verify both acceptance orders. Validation catches direct contradictions and cycles, but cannot prove every path.

### Explicit expeditions

Each of up to 48 `adventures` sets a name (60), description (160), objective (120), level (1–20), threat (0–5), bounty (0–65535), destination room ID, rooms and connections. Optional `when` controls listing and departure. A visited, cleared destination suffices by default. Add `requires` using the same all, any and none clauses to require more. To offer an adventure during a quest, add `"when":{"all":[{"active":2}]}`. The Crossing fixture uses the following fields.

```json
{"destination":"pier","requires":{"all":[{"decided":"rope_confirmed"},{"possession":555}]}}
```

In the alternative test, place `"entities":["deed"]` at the pier and replace the requirements with `{"any":[{"read":"deed"},{"decided":"rope_confirmed"}]}`. Either approach qualifies. Examination alone does not establish reading. Room and entity tests in objectives must refer to this layout.

For a particular non-tonic item, use `"item":"dirk","unique":555,"recovered":511` on the room. Use a positive unique ID across all room placements. The optional discovery records pickup even if the item is lost. Ordinary items can recur. A unique stack cannot merge or be sold. The realm skips placement while the company retains it, including storage and reserve equipment. Losing it before completion allows recovery on another attempt. For a handoff after completion, require `completed_550` in the option’s `when` and use `then: [{deliver: 555}]` to take that exact secured, unworn, unprotected item. Ordinary `take` excludes unique items. Once the source is complete, the company cannot drop that unique item while an unused delivery references it. This includes handoffs whose other conditions are still hidden or temporarily false. Storage, loans and the authored delivery remain available. Avoid mutually exclusive delivery branches that leave an unused handoff forever. A linked world witness keeps a separate account. Opening a greeting never supplies mechanical testimony.

Safe completion pays the bounty and normal threat-based completion XP and retires the listing. Optional `completed` and `returned` name decision IDs for completion and safe extraction respectively. A voluntary withdrawal can record return alone. Room discoveries and conversation decisions can survive loss. Check current custody separately.

Use [the culvert](play/adventures/relief.json) for a worked example. An optional `assignment` accepts a quest on departure. Match its `endings` to mutually exclusive requirements, each with a quest, outcome and text. For work promised in conversation require that quest active instead. Only extraction at a qualifying destination settles it. Set `bonus_xp` up to 300 for the completed expedition. A concluding expedition can supply conditional `return_lines` with an unconditional final passage.

Room `access` filters incoming walks. Keep the entrance open and test both directions after each change. A `victory` key on a guarded room remembers a defeated group on subsequent departures. Each entry in `work` shares the eight placement slots with objects and entities. Give it a unique decision `id`, target `name`, supported `verb`, examination `hint`, `result` and optional `when`. Success records the ID and applies any gold `cost` and `reward` once. For a `check`, supply `skill`, `dc` (5–30), separate `failed` decision and `failure` message. Offer a reachable alternative. Test every route with commands because a connected layout alone cannot prove conditional access.

Supply 2–22 rooms with unique string IDs, names (48), descriptions (90) and unique `at` pairs of signed grid coordinates within ±21. East and south increase x and y. The entrance and withdrawal point at [0,0] cannot be the destination or hold an enemy or discovery. Supply up to 44 undirected pairs of room IDs joining adjacent cardinal neighbors, once per link. Connect every room to the entrance.

A room may set an enemy ID, ground item ID, gold, a discovery ID, and up to 12 people by ID. Combine up to eight world `entities` and feature `objects`. Place each independent entity only once. Incident-specific evidence, accounts and subject substitutions require procedural construction. For objects select the adventure’s `features` family and give each object a `feature` ID from its chest, shrine, clue or rubble definitions. Optional `hazard` uses a trap name from that family and `gold` allows 0–255. Omit the family for layouts without these objects.

The realm validates placements, references, IDs, bounds and direct contradictions. Test conditional reachability and alternate paths in play. Wording, labels, narration and descriptions may change editorially. Follow [play compatibility](#play-compatibility) before changing IDs, topology, requirements, checks or effects. Save 13 stores the private facts and current conversation position independently of receipts.
