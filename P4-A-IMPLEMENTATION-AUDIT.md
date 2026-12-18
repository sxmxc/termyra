# P4-A implementation audit

Historical review of 7b0699c. Browser source references describe that revision. See [ADR 008](docs/decisions/008-unified-client.md) for the current implementation.

**Decision for review — retain the playable solo loop and its persistence guarantees. Correct the gameplay model and wire contract before adding more screens or party mechanics.** The game generates and saves real dungeons. The current implementation falls short of the permanent-foundation requirement in the original P4 assignment (§§1, 4, 9–13, 19 and 29). A client cannot build a proper encounter display from a string describing an opponent. An encounter with one enemy field cannot represent two enemies.

This distinction matters for the playtest. The player sees four versions of the same hunt because the board has four fixed slots and the entire release has one theme and one boss. Entering combat retains the room screen because the server appends combat lines to the same room response. The Mage loses the spell button because there is exactly one class action and the server omits it when unaffordable. These symptoms have different causes.

**Scope.** Gameplay source at `0b0109c`, including the early quick-action change `d82ac35`. Both running realm image IDs matched `sud-realm:p4-b-quick` (`7eb99cf72733`) during read-only inspection. The paused infrastructure checkpoint `7b0699c` changes directory and transport code, with no change to the audited engine, play projection or play renderers. Evidence comes from source, authored JSON, prior isolated client captures and a small offline run of the actual engine and projector. No player save, account or live dungeon was inspected. No implementation changes were made for this audit.

## 1. What runs today

```mermaid
flowchart TD
  A["Existing character selected · roster v3"] --> B["Play v4 · read or revision + Move"]
  B --> C["Realm management::handle → Session::play"]
  C --> D["Lock owner, realm, character and control epoch"]
  D --> E{"Saved Game?"}
  E -->|no, first read| F["Creation snapshot + grants → Hero → Game::new"]
  E -->|yes| G["Restore current state, events and pinned Book"]
  F --> H["Game · home, hero, pack, gold, XP, clock, RNG"]
  G --> H
  H --> I["Tavern · four offers + rest"]
  I -->|Depart| J["Dungeon · rooms, position, loot, checks"]
  J -->|Walk into enemy| K["Same Dungeon · battle = Some"]
  K -->|kill| J
  K -->|zero HP| L["Death saves"]
  J -->|hazard reduces HP to zero| L
  L -->|stabilized or Normal revival| I
  L -->|Hardcore death| M["Fallen → memorial"]
  J -->|Extract or complete| I
  H -. "read or accepted transition" .-> N["Project Scene and validate before commit"]
  N --> O[("Realm PostgreSQL · states, releases, history, character")]
  O -->|after commit| P["Playing · one Scene"]
  P --> Q["CLI Mode::Play"]
  P --> R["Browser roster.play"]
```

- **Placement.** [Realm startup](apps/server/src/main.rs) loads validated creation and play content. [World::load and Session::initialize](apps/server/src/characters/play.rs) resolve an optional realm starting location or the release default. The first authorized play read initializes from the original creation record, level, actor and grants. It does not award the kit again. Home is a saved ID, independent of the layout, display name and ruleset.
- **Tavern.** [Location, Game, Context and Offer](crates/engine/src/adventure/mod.rs) give the tavern an independent authored identity, name and description. The default is The Tin Bell. Ferryman’s Rest is selectable by configuration. Neither has a service list. The only location state is the home ID and `Context::Tavern([Offer; 4])`. Board and free eight-hour rest are always present together. Reading the sheet is a client operation. There is no walkable hub, visitable second location, separate board state, NPC state or service navigation.
- **Expedition.** `Context::Dungeon(Expedition)` owns the offer, complete room vector, position index, optional battle, carried gold, boss flag, two death-save counts, original pack boundary and combat/check streams. The hero and pack remain on `Game`. Exploration means no battle and positive HP. At zero HP only death saves resolve. Completion and rescue are transitions with events. No resolution state survives separately. `Fallen` permits Normal revival or Hardcore archival at the server boundary.
- **Authority.** [management::handle](apps/server/src/management.rs) validates the selected character, version, request and revision/action pair. [Session::lock](apps/server/src/characters/session.rs) fences stale control with a row lock and epoch. [scene::command](apps/server/src/characters/play/scene.rs) translates moves. `Game::apply` resolves on a copy, checks time arithmetic and replaces state only on success. No idle simulation. The projector separately reconstructs the choices, which can drift from command validation.
- **Durability.** [Migration 0004](migrations/0004_expeditions.sql) stores immutable books by realm and digest, one current JSON save and latest events per character, and ordered commands/events with initial and departure snapshots. The server checks the character’s active-adventure marker against the saved context, pins the older book if necessary and updates history, marker, settlement or archival transactionally. It validates the projected size before commit. The same action one revision behind re-reads the current result. A conflicting or older retry fails. Request numbers correlate responses. They are not durable action IDs.
- **Compatibility limit.** Save version 1 stores release version, generated rooms and live stream words. The opportunity stream is saved after board generation. The original UUID and master draw are not separately recorded. SplitMix64 and generator semantics live in code. A realm ruleset comes from the realm binding. There are no independent per-run engine, generator, RNG and ruleset version fields. A content digest alone cannot preserve old behavior after a rules rewrite.

## 2. What the Dungeon Master generates

[game_content::load_play](crates/content/src/play.rs) loads [release 1](content/play/release.json) and validates references, bounds, dice, class coverage and one weapon per starting package. The Dungeon Master is the engine’s `adventure` module. There is no separate process.

1. **Seed and board.** PostgreSQL computes `hashtextextended(gen_random_uuid()::text,0)` for initial play. Its signed bits become a `u64`. [Stream](crates/engine/src/resolution.rs) advances SplitMix64, forks by drawing the next word and maps indices by multiply-high. `board` forks one seed per slot, draws size 5–8, assigns threat 0–3 by index and bounty `10 + 8 × index`. No level, class, party, biome or recent-offer input. Offers persist. Rest and reconnect do not reroll them. Returning, stabilization and revival create a new board. Leaving after visiting a non-entry room and returning to the entrance can refresh it without killing the boss.
2. **Geometry.** [layout, generate and construct](crates/engine/src/adventure/layout.rs) start at (0,0). The layout stream uses offer seed XOR `0x834b2a39`. Repeatedly select one unoccupied cardinal neighbor of any placed room. Duplicate frontier entries give a square touching two rooms more weight. All orthogonally adjacent cells connect in both directions. There are real branches, loops and alternative routes. No explicit edge objects, doors, secret paths, one-way links, floors or stair transitions.
3. **Placement.** Breadth-first traversal in north, south, east, west order numbers rooms. The last room is one of the farthest and always gets `widow`. The first `min(1 + threat, size − 2)` non-entry rooms get one guard each, chosen with replacement from Shroud moth or Clay sentinel at weights 3:2. This is a count rule. It never prices enemy strength, number of actions or party capability. A guard need not lie on the boss route.
4. **Composition.** Four forks of the offer seed draw archetypes, population, loot and flavor. Select room names without replacement by swap removal. Independently sample one repeatable flavor sentence per room. For example, `cistern` gives “Slate cistern” and `roots` gives “White roots thread the mortar.” They do not change verbs or terrain. The release fixes the theme, residents and boss. There is no compatibility, exclusion, purpose or narrative grammar.
5. **Rewards and hazards.** Every non-entry room has 1–6 gold. Room 1 and the boss always have a uniformly chosen tonic. Other non-entry rooms have a one-in-four chance. Positive threat marks the penultimate BFS room with one falling stone, potentially alongside a guard. Walking consumes it, checks Dexterity against 10 and removes 1 HP on failure. No inspect, disarm, containers, interactable props, modifiers or secondary objectives.
6. **Safety and memory.** Construction checks 5–8 rooms, size agreement, coordinate bounds ±8, origin, distinct reachable cells, threat, pools and boss existence. Authored coordinates can enter the same constructor. No shipped authored layout or general dependency solver exists. Unlocked adjacency guarantees a path, not a winnable fight. No budget validation, dependency repair or bounded regeneration pass. New layouts can repeat. `visited`, consumed hazard, removed enemy, uncollected gold/tonic and current battle persist. Exits derive from coordinates. Visiting a neighbor changes its label. There is no independent discovery state.

### Two actual Bell crypt instances

Offline probe using [the expedition fixture pattern](crates/content/tests/expedition.rs), the recommended level-one human Mage with ash staff, `Game::new("tin_bell", …)` and `Depart(1)` (Even). Both runs followed a shortest route, took available loot along it, cast when affordable and defended against charges. These are full private layouts for review. The clients never receive undiscovered rooms. Coordinates increase east and south. Neighbors are bidirectional. Each exit allows walking when clear. Loot requires **Take** after combat. B = Pearl brine (+3 HP), R = Rowan cordial (+5 HP).

**Game seed 2 · offer seed 10987583248141275951 · eight rooms**

| Room | (x,y) | Neighbors | Archetype / feature IDs | Encounter or trigger | Gold / tonic |
|---|---|---|---|---|---|
| 0 | 0,0 | 1,2 | choir / roots | Entrance | 0 |
| 1 | 0,−1 | 0,3 | well / chimes | Moth | 1 B |
| 2 | −1,0 | 0,3,4 | cistern / roots | Moth | 5 B |
| 3 | −1,−1 | 1,2 | chapel / wax | Clear | 3 B |
| 4 | −2,0 | 2,5 | vault / chalk | Clear | 6 |
| 5 | −3,0 | 4,6 | stairs / chalk | Clear | 2 |
| 6 | −3,−1 | 5,7 | niche / chalk | Falling stone | 3 |
| 7 | −4,−1 | 6 | gallery / wax | Bell Widow | 4 R |

Loop 0–1–3–2–0. Route 0–2–4–5–6–7 avoided one guard, passed the stone check and collected 20 of 24 gold. **Complete and return** paid 20 + 18 = **38 gold and 90 XP**. The Mage returned with 4 HP and 2 mana.

**Game seed 6 · offer seed 1039343067777871686 · five rooms**

| Room | (x,y) | Neighbors | Archetype / feature IDs | Encounter or trigger | Gold / tonic |
|---|---|---|---|---|---|
| 0 | 0,0 | 1,2,3 | gallery / roots | Entrance | 0 |
| 1 | 0,−1 | 0,4 | niche / chalk | Clay sentinel | 3 R |
| 2 | 0,1 | 0 | vault / chalk | Clay sentinel | 4 |
| 3 | −1,0 | 0 | choir / wax | Falling stone | 6 |
| 4 | 1,−1 | 1 | stairs / roots | Bell Widow | 6 R |

Three branches and no loop. Route 0–1–4 bypassed the hazard and the second sentinel. It collected 9 of 19 gold, then paid **27 gold and 90 XP** with bounty. Both maps allow backtracking and extraction from the entrance after visiting another room. Extraction keeps collected loot and forfeits bounty and XP. Once the boss falls, completion is available anywhere outside battle. Uncollected loot stays behind. Neither graph changes what the assignment asks the player to do.

## 3. Combat and the Mage playtest

[combat.rs](crates/engine/src/combat.rs) defines `Hero`, `Discipline`, `Enemy`, `Battle`, `Action`, `Strike` and `Turn`. Combat is a duel. The hero lives outside the battle. The battle stores one enemy definition ID, remaining enemy HP, round, two initiative totals, `enemy_first` and `quick_spent`. There are **no** combatant collections, allied or enemy slots, target IDs, formation, summon ownership, current-actor cursor, reactions or effect durations. [Company](crates/engine/src/lib.rs) can validate up to three deployed companion IDs alongside a founder. Combat never reads that list. It cannot represent the approved four-member fight.

**Initialization.** `Hero::initialize` derives level-one HP from hit die + Constitution modifier (minimum 1), later levels from fixed increments. Armor uses 10 + Dexterity modifier when unarmored, light base + Dexterity, medium base + Dexterity capped above at 2, or heavy base, plus shield. A legacy missing weapon falls back to d4 with Strength. Grant IDs resolve once into statistics. The engine does not carry an editable loadout. The combat projection uses class and derived attributes, with no general interpreter for background, trait, proficiency or equipment effects.

**Turns.** `Battle::start` rolls d20 + Dexterity modifier for each side. Higher raw Dexterity breaks tied totals, then the hero wins exact ties. An enemy winner attacks immediately. `Battle::act` takes Attack, Ability or Defend against the only possible target, then executes the surviving enemy’s response and advances the round. The response uses the current round’s charge rule even when the foe opened. No separate actor timeline. `respond` always attacks. Intent is derived, not a planned decision. The Widow doubles damage every third round. Defend imposes disadvantage and fully blocks a charge. No enduring Dexterity-save buff or general condition system.

A wounded, conscious hero may consume the **last** packed tonic once before the main action. The main action advances immediately, so there is no post-main quick action. No escape roll or mid-battle extraction. Fight and death save cost 6 fictional seconds each, walking 300, drinking outside battle 60 and resting 28,800. Quick drink, departure, collection and extraction cost zero.

**Rolls.** [resolution.rs](crates/engine/src/resolution.rs) supplies bounded d4/6/8/10/12/20/100 terms, up to eight terms and 32 dice plus one signed constant. `Edge::check` supports advantage/disadvantage and cancellation. Natural 1 misses, natural 20 hits and doubles eligible dice once, other attacks hit when kept d20 + bonus ≥ AC. `attack_chance` enumerates the same rule without consuming RNG. Weapon and class actions add proficiency to hit and their attribute modifier to hit and damage. Proficiency is assumed for these attacks. There is no per-action eligibility check. The strike clamps damage at zero. Actual HP floors at zero, so reported damage can exceed HP lost.

The common engine is used for strikes and checks. Initiative directly rolls two d20s. Healing, charge multiplication and stone damage use fixed arithmetic. Death saves compare the kept die with 10. No universal roll record, typed damage, resistance, concentration, spell-save framework or selectable roll verbosity. A stored `Roll` contains first, optional second, kept, aggregate bonus and target. A `Strike` keeps total damage. Damage faces, named bonus sources and raw initiative dice are lost. The client gets formatted lines.

### What each class can actually do

[Starting disciplines](content/play/disciplines/starting.json) contain **one paid action per class**. Every class gets resource-free weapon Attack and Defend. **Zero** class-specific free actions exist. A tonic uses an item. A paid action spends points and applies any capped self-heal before the hit check, even on a miss. Damage below adds the listed attribute modifier.

| Class | Ability | Damage / self-heal | Resource cost / cap | Recovery in combat |
|---|---|---|---|---|
| Warrior | Sundering Chop | 2d8 STR | Rage 1/3 | +1 on basic attack or defense, clears on kill |
| Paladin | Dawn Smite | 2d6 STR / 2 | Conviction 1/3 | +1 on basic attack or defense |
| Ranger | Heartseeker | 2d6 DEX | Focus 3/4 | +1 each main action |
| Cleric | Mercy Flame | 1d8 WIS / 4 | Mana 2/6 | None |
| Druid | Briar Bloom | 2d4 WIS / 3 | Mana 2/6 | None |
| Bard | Rallying Verse | 2d4 CHA / 2 | Inspiration 1/3 | None |
| Rogue | Kidney Strike | 2d8 DEX | Energy 4/5 | +2 each main action |
| Warlock | Hollow Star | 3d8 CHA | Pact charges 1/2 | None |
| Mage | Glass Comet | 2d10 INT | Mana 2/8 | None |

Rest restores HP, resets Rage and Conviction to zero and fills the others. Recovery branches on `Resource`, not class ID. The names and numbers are data. The ability is embedded in the discipline, with a fixed “spend, optionally heal self, strike” operation. It cannot compose a different target, status, utility spell or second ability. Validation rejects a zero-cost discipline.

- **Why only Attack and Defend?** Glass Comet consumes 2 of 8 mana. Four casts, including misses, exhaust it. The projector removes unaffordable actions. With no eligible tonic, only those two choices remain. Reproduced at game seed 3, Even, revision 8. This is a real usability gap. The brief requires useful free actions, without specifically mandating a named cantrip.
- **Why D6 −1?** The [recommended Mage](content/classes/mage/class.json) has Strength 8. Its ash staff is [melee d6](content/play/gear/weapons.json). The modifier is floor((8−10)/2) = −1. The label previews damage. Level-one attack bonus is +2 proficiency −1 = +1. Glass Comet instead uses Intelligence. The alternative dirk uses the better of Strength or Dexterity. The class hit die also happens to be d6 and does not set weapon damage.
- **Why a zero-damage hit?** For ordinary successful, unblocked hits, the moth’s d4−1 yields zero on 1 (25%). The sentinel’s d4−2 yields zero on 1 or 2 (50%). Critical dice differ. At seed 4, Even, revision 2 the sentinel rolled **17 + 1 against AC 11**, hit and dealt **0**. The retained event cannot identify which low damage face occurred. This is authored tuning plus the damage floor. A defended Widow charge separately becomes zero by rule.

**Defeat and payout.** At zero HP only death saves remain. Three successes truncate newly acquired tonics, return the hero to the tavern at 1 HP and discard run gold. There is no intervening unconscious rescue phase. Three failures yield `Fallen`. Normal immediately revives at 1 HP with the same loss. Hardcore uses the archival transition. Kills remove enemies without awarding per-kill XP. Completion adds collected gold, the bounty and five times the bounty in XP. The pack holds eight tonic IDs. No post-combat reward choice, spendable services or level-up follows.

## 4. What crosses the wire and what the clients can render

[CharacterRequest and CharacterReply](crates/protocol/src/roster.rs) wrap [Move, ChoiceView and Scene](crates/protocol/src/play.rs). The 4,096-byte protocol budget includes the envelope. The server reserves 100 bytes before sending. A scene allows **8 details, 6 log strings and 9 choices** with individual text limits of 200 bytes. Oversize projection can prevent a transaction from committing. The structured fields include hero HP, armor, resource pool, banked gold/XP and revision. The location is a display name. There is no scene-kind tag.

[scene::project and history](apps/server/src/characters/play/scene.rs) combine floor, carried gold and objective into a line, enemy HP and AC into another, initiative and round into another. Threat, room count, reward, ability costs and chance appear inside labels. `ChoiceView.action` is a genuine semantic enum. **Clients number the ordered choices**. `Depart0`…`Depart3` encode slot count. `Ability` carries no ability or target ID. The server has already chosen how to group most information. Clients could rearrange the scalar fields but cannot reliably separate enemies, rolls, effects or turns without parsing prose.

| Client | Actual path and behavior |
|---|---|
| Native | [Roster::input and Mode::Play](apps/cli/src/accounts/roster.rs) hold a scene, cached sheet and reading flag. [Roster renderer](apps/cli/src/accounts/view/roster.rs) renders an information pane and numbered action pane using shared wrapping and scroll. Page Up/Down scroll, digits submit immediately. No separate combat focus, ability chooser, target cursor or inspectable timeline. |
| Browser | validScene (`7b0699c:apps/web/src/play.ts`) validates the same shape. roster.ts (`7b0699c:apps/web/src/roster.ts`) stores lastScene, calls play, rebuilds the two areas and focuses the first action. There are real buttons, keyboard navigation and click handlers. Every context uses this same renderer. No independent combat selection state. |
| Sheet | The inspection snapshot originates in [characters/read.rs](apps/server/src/characters/read.rs). Native calls [allocation](apps/cli/src/accounts/view/sheet.rs) on the stored creation preview. Browser showSheet calls summary and allocation (`7b0699c:apps/web/src/sheet.ts`). Hence Base/Add/Total/Mod/Cost. Neither represents a dedicated live combat sheet. |
| Esc | With the sheet open it returns to the scene. In normal play it requests the roster list. The server calls Session::leave, releasing control by epoch. The battle stays saved, without a turn, retreat, extraction or reward. While a browser request is pending Esc can instead back out of the realm. A committed action still counts. |

### Actual messages from seed 2

Replies use the real projector with synthetic request numbers. The requests illustrate the corresponding commands for a synthetic character ID. Object key order and whitespace are normalized. The read uses null action and revision. Intermediate moves are omitted.

**1 · Tavern read and reply**

```json
{"version":4,"request":1,"command":{"type":"play","id":"42","revision":null,"action":null}}
```

```json
{"type":"playing","request":1,"scene":{
  "revision":"0","location":"The Tin Bell","description":"The keeper pins fresh contracts beneath a cracked bell. A bunk upstairs is yours for the asking.",
  "hp":8,"max_hp":8,"armor":11,"resource":"Mana","points":8,"capacity":8,"gold":"0","xp":"0",
  "details":["Tonics 0/8",
    "Dungeon board · Bell crypt · Defeat The Bell Widow"],
  "log":[],
  "choices":[{"action":"depart0","label":"Low · 7 rooms · 10 gold"},
    {"action":"depart1","label":"Even · 8 rooms · 18 gold"},
    {"action":"depart2","label":"Hard · 6 rooms · 26 gold"},
    {"action":"depart3","label":"Deadly · 7 rooms · 34 gold"},
    {"action":"rest","label":"Rest upstairs · free"}]
}}
```

**2 · Dungeon opportunities.** The preceding choices are the entire board response. There is no separate board message. Selecting Even sends this command immediately.

```json
{"version":4,"request":2,"command":{"type":"play","id":"42","revision":"0","action":"depart1"}}
```

**3 · Exploration after departure**

```json
{"type":"playing","request":2,"scene":{
  "revision":"1","location":"Choir stalls","description":"White roots thread the mortar.",
  "hp":8,"max_hp":8,"armor":11,"resource":"Mana","points":8,"capacity":8,"gold":"0","xp":"0",
  "details":["Tonics 0/8",
    "Bell crypt · Floor 1 · 0 gold carried · Hunt the boss"],
  "log":["Find and defeat the keeper of the crypt."],
  "choices":[{"action":"north","label":"North · unexplored"},
    {"action":"west","label":"West · unexplored"}]
}}
```

**4 · Active combat.** After the moth and subsequent rooms, the Mage reaches the Widow. The initiative tie goes to Dexterity 13 over 10.

```json
{"type":"playing","request":12,"scene":{
  "revision":"11","location":"Gallery of masks","description":"Beeswax drips from a hundred cold wicks.",
  "hp":8,"max_hp":8,"armor":11,"resource":"Mana","points":6,"capacity":8,"gold":"0","xp":"0",
  "details":["Tonics 1/8",
    "Bell crypt · Floor 1 · 16 gold carried · Hunt the boss",
    "The Bell Widow · 22/22 HP · AC 11",
    "Round 1 · Your turn · Initiative you first (you 16, foe 16)",
    "Intent · Attack",
    "Glass Comet · 2d10 +3 damage"],
  "log":[],
  "choices":[{"action":"attack","label":"Attack · D6 -1 · 55%"},
    {"action":"ability","label":"Glass Comet · 75% · costs 2"},
    {"action":"defend","label":"Defend · hinder attacks"}]
}}
```

**5 · Combat action and result**

```json
{"version":4,"request":13,"command":{"type":"play","id":"42","revision":"11","action":"ability"}}
```

```json
{"type":"playing","request":13,"scene":{
  "revision":"12","location":"Gallery of masks","description":"Beeswax drips from a hundred cold wicks.",
  "hp":4,"max_hp":8,"armor":11,"resource":"Mana","points":4,"capacity":8,"gold":"0","xp":"0",
  "details":["Tonics 1/8",
    "Bell crypt · Floor 1 · 16 gold carried · Hunt the boss",
    "The Bell Widow · 15/22 HP · AC 11",
    "Round 2 · Your turn · Initiative you first (you 16, foe 16)",
    "Intent · Attack",
    "Glass Comet · 2d10 +3 damage"],
  "log":["You · 7 +5 vs 11 · hit · 7 damage",
    "Enemy · 11 +2 vs 11 · hit · 4 damage"],
  "choices":[{"action":"attack","label":"Attack · D6 -1 · 55%"},
    {"action":"ability","label":"Glass Comet · 75% · costs 2"},
    {"action":"defend","label":"Defend · hinder attacks"},
    {"action":"drink","label":"Quick · Drink Pearl brine · +3 HP"}]
}}
```

For comparison, these are the **private engine fields** before that action and the **structured event** returned by the same call to Game::apply. Neither object is sent to the client.

```json
{
  "hero": {
    "ability_modifier": 3,
    "ac": 11,
    "class": "mage",
    "dexterity": 13,
    "hp": 8,
    "max_hp": 8,
    "points": 6,
    "proficiency": 2,
    "weapon": "D6",
    "weapon_modifier": -1
  },
  "battle": {
    "enemy": "widow",
    "enemy_first": false,
    "hp": 22,
    "initiative": [
      16,
      16
    ],
    "quick_spent": false,
    "round": 1
  },
  "events": [
    {
      "Fought": {
        "enemy": {
          "damage": 4,
          "roll": {
            "bonus": 2,
            "first": 11,
            "kept": 11,
            "second": null,
            "target": 11
          }
        },
        "healed": 0,
        "player": {
          "damage": 7,
          "roll": {
            "bonus": 5,
            "first": 7,
            "kept": 7,
            "second": null,
            "target": 11
          }
        }
      }
    }
  ]
}
```

The spell spends 2 mana. The 7 + 5 attack beats 11 and deals 7, leaving 15 enemy HP. The response hits exactly and reduces the Mage from 8 to 4 HP. The stored turn lacks the spell ID and individual damage dice. History retains the command on the same revision. The next scene replaces both log lines.

**6 · Expedition resolution.** After the second cast, Take and Extract, the return value is already the next tavern. Only the log conveys completion.

```json
{"type":"playing","request":16,"scene":{
  "revision":"15","location":"The Tin Bell","description":"The keeper pins fresh contracts beneath a cracked bell. A bunk upstairs is yours for the asking.",
  "hp":4,"max_hp":8,"armor":11,"resource":"Mana","points":2,"capacity":8,"gold":"38","xp":"90",
  "details":["Tonics 2/8",
    "Dungeon board · Bell crypt · Defeat The Bell Widow"],
  "log":["Complete · +38 gold · +90 XP"],
  "choices":[{"action":"depart0","label":"Low · 7 rooms · 10 gold"},
    {"action":"depart1","label":"Even · 6 rooms · 18 gold"},
    {"action":"depart2","label":"Hard · 6 rooms · 26 gold"},
    {"action":"depart3","label":"Deadly · 5 rooms · 34 gold"},
    {"action":"rest","label":"Rest upstairs · free"}]
}}
```

## 5. Content inventory and limits

Counts come from the [authored tree](content/README.md) and the consumers above. A named record and a functioning mechanic are counted separately.

| Area | Authored today | Mechanical reach |
|---|---|---|
| Locations | 2 tavern definitions, 0 service definitions | One home per character. Two fixed operations, depart and rest. |
| Dungeons | 1 theme, 0 objective records, 0 modifiers | One implicit boss-kill objective. No optional objectives. Four threat tiers, one floor. |
| [Rooms](content/play/rooms/crypt.json) and [features](content/play/features/crypt.json) | 8 archetype names, 4 independent sentences | 32 possible name/sentence pairs. Zero mechanical feature types, environmental conditions, interactive object definitions or encounter templates. Movement and pickup work. |
| [Enemies](content/play/enemies/crypt.json) | 3 total, including 1 boss | Two weighted residents and the Widow. Zero independently authored enemy abilities. One shared attack and one parameterized charge pattern. |
| Player abilities | 9 paid entries, one per class, 0 independent ability records | Two universal free main actions. One fixed strike-and-optional-heal template. |
| Effects and hazards | 0 reusable effect or condition definitions, 0 authored traps | One coded falling-stone event. Defense, healing, charging and incapacity are specific rules or flags. |
| [Loot](content/play/loot/tonics.json) | 0 selectable loot tables, 2 usable consumables | One flat tonic list. Gold/tonic placement and bounty are code. No equipment drops. |
| Equipment | 18 kits, 43 item records | 7 weapons, 2 body armors and 2 shields have play rules. The 8 implements and 24 possessions have no separate combat gear effect. Grants and creation requirements still exist. |
| Narrative and people | 0 narrative template sets, 0 companion definitions | 2 fixed tavern descriptions, 8 room titles, 4 flavor lines, hardcoded event text. No generated conversations or recruits. |
| Creation catalog | 8 races and 8 name pools, 9 classes, 27 specialization records, 12 backgrounds, 6 starting traits, 19 skills, 13 proficiencies | Creation supports choices and grants. Specialization names and pending trait descriptions do not provide active combat effects. |

**Small catalog versus fixed structure.** The files are grouped by category. There is no single giant adventure JSON file. [starting.json](content/play/disciplines/starting.json) holds all nine disciplines, while one release selects all encounters and the only theme. Authors can add names, flavor, tonics and compatible weighted enemies, edit stats or replace the selected boss. More room names cannot increase floor size. More class entries cannot add a second ability to a class. Multiple simultaneous themes, interactive features, services, target rules, new effects, variable boards, more floors or additional hazard types require Rust changes, often wire and client changes too. The major concentration of unrelated rules is in `Game::resolve`, `Battle::act`, `scene::project` and the roster renderers.

There is no evidence of fake combat, fake rewards or a predetermined tutorial route. The placeholders in practical terms are text-only features, names without implemented effects, and fixed substitutes for future systems. The permanent design risk is treating these restricted shapes as general interfaces.

## 6. Independent review and requirements assessment

**Snapshot comparison.** HEAD was `7b0699c` throughout the source audit. Both staged and unstaged tracked diffs from that commit were empty before audit documentation. The only new working file at comparison was this report. No gameplay drift was found. The report and handoff update change documentation only.

All listed independent-review concerns are supported, with four qualifications. Actions have semantic identifiers even though choices are numbered locally. Tavern identity exists independently of generation even though its active state embeds a board. Four feature records are sampled independently but have no mechanical semantics. History is durable even though the player sees only the latest result. The release-upgrade concern is confirmed by the save query, including at home.

The baseline is the original P4 assignment, especially §§1, 3–13, 15–16, 19–24 and 28–30, [requirements](docs/product/requirements.md), [gameplay](docs/product/gameplay.md), [ADR 002](docs/decisions/002-content.md), [ADR 006](docs/decisions/006-location-and-time.md), [interface standards](docs/engineering/interface.md) and [roadmap](docs/roadmap.md). The local solo layout guidance explains the current shared panes. It does not fulfill the full interaction requirements. Prior client victories establish reachability of the loop, not adequacy of the architecture.

| Classification | Evidence and disposition |
|---|---|
| Implemented and functional | Existing character entry, private seeded layout, reversible walking, actual d20 fights, loot, boss counterplay, settlement, transactional resume and both clients. Preserve these behaviors. |
| Partially implemented | Home identity, ability differentiation, recovery, item use, time, roll transparency, state-aware choices and history. Real behavior exists, but information, interaction or compatibility is incomplete. |
| Implemented through a simplified architecture | Fixed four-slot offers, count-based encounters, BFS placement, one floor, one opponent, two initiative totals, automatic retaliation and immediate solo rescue. Some simplifications are reasonable for solo content. Their use as fixed storage and protocol shapes restricts expansion. |
| Presentational only | “Low” through “Deadly” as estimates of relative danger, the invariant floor label, atmospheric features and some named abilities’ implied secondary effects. Threat changes guards, hazard and bounty. It does not measure the character. Kidney Strike, for example, applies no stun. |
| Missing | Independent board browsing, typed service access, encounter budgets, objective dependencies, inspectable prior rounds, full roll breakdowns, a live gameplay sheet, encounter escape, distinct abandonment and durable player-facing summaries. |
| Intentionally scheduled later | B covers companions, rows, reactions, targeting and tactics. C covers services, equipment, supplies and journal. D expands generation and objectives. E covers progression and persistent consequences. F covers content scale and balance. The §30 targets of 3+ themes, 15–20+ enemies and 3–5 abilities per class are milestone goals, not conditions for the first playable checkpoint. |
| Requires architectural correction | A duel-only state, one paid ability per discipline, board size in commands, location tied to offers, hard layout bounds, renderer-owned gameplay navigation inside rosters, duplicated choice rules and preformatted state on the wire. More content or styling cannot remove these constraints. |

**Verdict.** P4-A delivers the minimum sequence of playable events. Its reusable foundation is strongest below the presentation layer, in storage, determinism, checks and graph construction. The permanent architecture requirement remains unmet across orchestration, encounter state, content progression and player interaction. A four-member party can be deferred. Having nowhere to represent the second actor is a design debt now.

## 7. Recommended correction sequence for owner approval

1. **Protect existing saves first.** Retain the creation snapshots, stable IDs, epochs, leases, transaction boundary, revision checks, release digests and deterministic streams. Capture reference JSON fixtures for home, an active room, a mid-round quick action, depleted mana, death saves and settlement. Include rejected, duplicate and stale requests. Preserve an unchanged v1 reader/resolver for ongoing runs.
2. **Separate location, service, offer and expedition.** Give a location typed service capabilities and give the company its own offer collection with stable IDs. Make inspecting a board or contract non-mutating. Keep the challenge fixed while separately assessing the party. Let the headless rules enumerate legal actions and denial reasons once. The server filters visibility. Browsing should never advance simulated time.
3. **Generalize encounters before authoring more skills.** Use identified combatants on sides, ordered turns, action budgets, target legality and structured effects. Compose abilities from costs, target rules, checks, damage, healing and effects. Reuse the dice kernel and record faces, modifier sources, actual damage and prevention. Keep the one-on-one case. Decide free magical actions, minimum damage and recovery balance explicitly with the owner.
4. **Version the play contract alongside both clients.** Separate location, board, exploration, combat and result variants. Return structured exits, threats, combatants, intent, costs, timing, visible odds, events and valid targets. Submit stable IDs plus revision. Bound pages for history and long lists. Preserve hidden information and the byte ceiling. Negotiate a new play version, keep the old projector for compatible runs and explicitly reject incompatible clients.
5. **Give play its own client controllers.** Retain shared shell, panes, accessibility and network code. Tavern needs service navigation and recovery state. Board needs comparison, inspection and explicit departure. Exploration needs orientation, discovered exits, interactables and objectives. Combat needs turn order, party/enemy rows, action → ability → target focus, costs, cancellation, inspection and scrollable history. Results need a persistent reward and consequence summary. Provide a live sheet with creation provenance secondary. Label leaving control separately from gameplay escape. Verify keyboard, mouse, 80×24, narrow layouts and reconnect on both clients.
6. **Expand the Dungeon Master through shared construction.** Retain the frontier algorithm as one layout strategy and BFS as one validator. Add versioned specifications, room purposes, explicit links, dependency and alternate-path checks, compatibility tags, budgeted encounters, stateful objects and bounded failure handling. Route authored and generated layouts through the same rules. Measure differences in choices and paths as well as layout counts.
7. **Migrate deliberately.** A current `play_states.release` pins the entire book, even across later tavern returns. Replacing JSON or publishing a new default does not update that row. Keep active expeditions on their original definitions and rules. At a compatible safe boundary, explicitly map home, outstanding offers, granted items, HP, resources, pack, RNG, rewards and history. Preserve old version references per historical run, record migration receipts and reject incompatible mappings. Rehearse on disposable populated copies, compare before/after and retain rollback backups. Never silently reroll a board, recreate a character, reissue a grant or resettle a victory.

## 8. Infrastructure pause and evidence limits

[Handoff](docs/handoff.md) records the current pause. Local checkpoints are `0b0109c` for playable source with dependency upgrades, `615e83b` for the migration decision, `1bb3585` for operator PKI and `7b0699c` for the incomplete migration. Before the pause, a disposable deployment established two TLS realm registrations, encrypted account database connections, cleartext rejection and both WSS upgrades. The final directory changes built but were not exercised in that deployment. Its owned containers and volumes were removed. The owner’s installation was not cut over.

The intermediate checkout is **not ready for deployment**. Setup and lifecycle wiring, credential migration, certificate activation and renewal, lease and routing failure tests, both clients’ dynamic discovery, third-realm creation during a live battle, populated rollback and external ingress remain open. Do not run deployment commands from this checkpoint against the playable installation.

The audit used code inspection, existing evidence, JSON counts and 12 small headless Mage traces, including the two layouts above. This is not a balance study. No broad suite, deployment rebuild, authentication journey, new player mutation or gallery run was performed for the audit. **Pause here for owner direction.**
