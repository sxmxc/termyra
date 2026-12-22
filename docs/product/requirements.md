# Approved direction

Players use a keyboard-first native or browser terminal to play private, action-driven adventures and join a shared realm community. Prioritize enjoyable play, reliability, maintainability, extensibility, client parity, operational simplicity and accessibility.

## Intended flow

Launch either client → authenticate or restore → choose a realm → create or select → enter the current location or resume a private adventure. New characters start at their realm’s Tin Bell, the only playable hub. See [approved gameplay and ownership](gameplay.md) for preparation, adventure, consequences and optional social play. Account registration, verification, login, logout and recovery work in the secure stack. Realm entry requires a one-use grant. A diagnostic handshake grants no access.

- One account spans official realms. Each realm has persistent identity, independent state, community and a predefined versioned ruleset. No transfers, cross-realm trading, inventories or progression.
- Allow multiple persistent characters within realm slot limits. Players explicitly choose a class. Validate names, ownership and identifying data server-side.
- Normal permits recovery from death. Hardcore permanently archives dead characters in a memorial, freeing active slots. Gameplay flags cannot override these rules.
- Each character initially has at most one active solo adventure. Generate from a seed, define an objective and completion conditions, save and resume without offline progress. Apply outcomes once, transactionally. Retain completed, failed and abandoned history.
- An authored, rule-driven game master responds to deterministic commands. Support contextual help, aliases, autocomplete and available actions. Keep social state separate. No LLM, continuous shared simulation or synchronous group runs.
- Both clients need persistent drafts, history, scrollback, independent adventure/chat/status areas, resize support, visible focus and reconnection. Use structured events and readable typography. Never fabricate activity.

## Accounts and realm access

One account spans all official realms. Both the username and the private email address must be globally unique. Accept either at login. Reserve @ for email and use the same validated canonical keys for registration, login, recovery and uniqueness. Account usernames and character names are separate identities. Character names must be unique within a realm.

Account usernames preserve capitalization for display. Require 3–24 ASCII letters, digits or underscores, starting with a letter. Reject consecutive or trailing underscores. Reserve admin, administrator, moderator, system, server, gamemaster and support regardless of case. Apply identical registration validation in both clients with clear feedback and authoritative server enforcement. Character naming has a separate realm policy.

Enforce globally unique lowercase keys in PostgreSQL for both identifiers. Lowercase the entire email including the local part. Preserve the original validated address for delivery, including dots and plus tags. Never apply provider-specific transformations. Use the same normalization for verification, recovery and future email changes.

Both clients must support keyboard-driven registration, verification, protected resend, login, forgotten password, reset, optional remembered login, logout and realm selection. Show actionable account and connection errors. Keep sensitive input out of ordinary output, history, diagnostics and logs. Never persist plaintext passwords or expose private email or authentication data.

Require verified email before public gameplay. Recovery uses expiring single-use email credentials, indistinguishable responses for unknown accounts, secure password replacement and session revocation. Local and production flows must exercise real SMTP delivery and redemption.

Allow concurrent account sessions with expiration and revocation. Use platform-secure storage for remembered authentication. Recover gracefully after interruption. Only one active gameplay connection may control each character. Prevent concurrent mutation.

Authenticate with the account service before accessing its official directory. Authorize entry server-side before character selection. Realm servers never receive passwords. Characters stay in their originating realm under its independently configured ruleset.

## Content ownership and layouts

The development agent implements systems and original content under the owner’s creative direction. The owner can author and extend content independently without engine changes within supported mechanics. Support explicitly authored and procedurally generated layouts through common definitions, construction, validation and simulation. Reproduce seeded construction under compatible versions. See [ADR 002](../decisions/002-content.md).

## Characters and ownership

Termyra is a dark fantasy world of independent adventuring companies on the frontier. See the [approved setting](../design/narrative/README.md). Build a headless, deterministic actor model shared by players, persistent companions, NPCs, creatures and summons through composition. Keep account/session concerns outside simulation. Version data-driven content and expose authoring and validation to the owner.

Each account defaults to five active slots per realm, configurable by that realm. Each character exclusively owns one adventuring company, progression, equipment, inventory, currency, personal storage, companions, reputation, knowledge and adventure history. No transfers, inheritance or shared gameplay inventory. Confirm creation once, grant starting items atomically and prevent retries from duplicating effects. Support one controlling connection per character with safe reconnect and fencing.

Names preserve capitalization. Enforce transactional lowercase uniqueness per realm, 3–24 ASCII letters and separators combined. Permit internal apostrophes and hyphens and an optional surname separated by one ordinary space. No consecutive or outer separators, digits, underscores or other punctuation. Reserve system and administrative identities and misleading variants. Race-specific generated suggestions undergo the same availability checks. Pronouns are optional. Exclude appearance customization, portraits, generated descriptions and mandatory biographies. Acquired features may emerge in play.

Deletion releases the slot, with seven days for recovery and name reservation. Restore only with a valid available name and a free slot. Voluntary retirement is permanent, archives history, releases the slot and reserves the name for 30 days. Final Hardcore death archives character and company permanently and releases the slot. Reserve the name for seven days except for immediate reuse by the originating account. Keep immutable internal IDs across name reuse. Never bypass Hardcore death via deletion or retirement. Block both during active adventures. Require clear confirmation for destructive actions.

## Creation

Both clients provide a compact keyboard-first roster, empty state, Quick and Custom creation, contextual help, inspection, review, selection, entry, deletion, recovery, retirement and archive access. Quick selects race and class, applies editable recommendations, takes a name or suggestion and requires review and confirmation. Custom also selects background, attributes, skills, zero to two compatible starting traits, equipment and identity. Show costs, remaining points, capabilities, grants and consequences in context. Navigate back without unnecessarily losing work, explain invalidated choices and recalculate dependencies. Both paths use one server validator. Persist only after explicit confirmation.

All race, class and background combinations are valid. Races confer no mandatory attribute distribution. Human adaptability grants an extra skill. Elf grants perception, darkvision and magical sleep resistance. Dwarf grants resilience, poison resistance and stonework knowledge. Halfling offers luck with limited rerolls. Orc offers exceptional endurance. Gnome grants mechanical aptitude and magical resistance. Goblin grants scavenging, improvisation and trap interaction. Tiefling grants infernal heritage, fire resistance and innate magic. Vampirism, undeath and lycanthropy are acquired transformations.

One permanent base class, no multiclassing. Start at level 1. Unlock specialization at 5 with level cap 20. Equipment access depends on proficiency. Cross-class skill learning is permitted.

| Class | Specializations |
| --- | --- |
| Warrior | Guardian, Berserker, Duelist |
| Rogue | Assassin, Thief, Trickster |
| Ranger | Hunter, Marksman, Beastmaster |
| Mage | Elementalist, Illusionist, Battlemage |
| Cleric | Life, Judgment, Death |
| Paladin | Devotion, Vengeance, Conquest |
| Druid | Shapeshifter, Stormcaller, Warden |
| Warlock | Infernal, Eldritch, Necromancer |
| Bard | Lorekeeper, Troubadour, Bladesinger |

Purchase scores 8 through 15 at costs 0, 1, 2, 3, 4, 5, 7, 9 with a budget of 27. Add +2 and +1 to different attributes. Starting maximum 17 and natural cap 20. Use floor((score − 10) / 2). Track purchases, bonuses, permanent improvements, equipment and temporary modifiers separately.

| Attribute | Skills |
| --- | --- |
| Strength | Athletics |
| Dexterity | Acrobatics, Stealth, Sleight of Hand |
| Constitution | None initially |
| Intelligence | Arcana, History, Investigation, Nature, Engineering, Religion |
| Wisdom | Perception, Survival, Medicine, Insight, Animal Handling |
| Charisma | Persuasion, Deception, Intimidation, Performance |

Untrained adds zero, Trained adds level proficiency and expertise doubles proficiency. Historical rank labels remain readable in existing snapshots. Track race, class, background and player selection sources. Resolve duplicates with alternative eligible selections. Keep skills, equipment proficiencies and abilities distinct. No unlimited advancement from repetition.

| Permanent background | Starting skills |
| --- | --- |
| Soldier | Athletics, Intimidation |
| Criminal | Stealth, Deception |
| Scholar | History, Arcana |
| Merchant | Persuasion, Insight |
| Hermit | Survival, Medicine |
| Noble | Persuasion, History |
| Sailor | Athletics, Perception |
| Gravekeeper | Investigation, Medicine |
| Hunter | Survival, Animal Handling |
| Artisan | Engineering, Investigation |
| Acolyte | Religion, Insight |
| Charlatan | Deception, Sleight of Hand |

Each background provides a capability, possessions, knowledge, narrative identity and potential hooks. Starting traits pair meaningful benefits and costs across builds and may conflict. Keep acquired traits, conditions, diseases, curses, injuries and transformations separate.

## Companies and future play

[Company and companion direction](gameplay.md#companions) governs solo play, tavern recruitment, active and reserve management and reopened policy choices.

Use traditional classes and specializations with D&D-inspired d20 checks, meaningful attributes and skills, health, mana and stamina. D&D 5e is a complexity reference only. No published ruleset is adopted wholesale. Turn-based JRPG-style combat gives the player full control of the party. Any future optional tactics must preserve that control. Target roughly two to four rounds for ordinary encounters as a balance objective, without a round cutoff. Keep persistent conditions meaningful and manageable. Resolve mechanics server-side through the deterministic headless engine using versioned data. See the [mechanics](mechanics.md) for approved resolution, resource and combat direction.

Long-term experience progression weights objectives, with equivalent peaceful and combat opportunities and no duplicate resolution rewards. Future specialization respec through a guild contact at the Tin Bell (identity still open) is free once, then costs level-scaled gold. No mandatory real-time cooldown or respec during adventures. Support ambiguous and evil decisions, independent NPC, companion and faction reactions, reputation and relationships without a fixed alignment or universal morality score.

Use the [game rules](mechanics.md) for advancement, specialization, retention and Normal recovery. Preserve issued adventures, private consequences and actual equipment rolls across reconnects and release transitions.

## P7 — Campaigns, Class Identity and Company Progression

Approved direction. The owner accepted the interface and story foundation for production authoring, the six Tin Bell regulars, the opening of The Roads Below and the first arc of The Inheritance. Campaign writing, class equipment expansion and tuning remain separate work. The [narrative design](../design/narrative/README.md) owns the setting and story outcomes. The [current mechanics](mechanics.md) remain the reference for play.

### Conversations and company knowledge

Keep existing members, formation and possessions in the shared character sheet. Only Recruit offers candidates and only the merchant handles sales and storage. Show the Tavern panel with **Services** and **People** tabs following Chat. People lists available inhabitants and visiting clients. Adventurers continues to show connected players. Keep recruitment, trade, rest, equipment, advancement, contracts and conversations at the Tin Bell. The board may separate **Contracts** and **Story**. Use selectable responses in the [shared compact interface](../design/gameplay/README.md). Preserve keyboard focus, return selection, readable browser controls and unrelated drafts. Reading a response must never choose it.

A visible inhabitant must be discoverable on arrival and through ordinary exploration commands. Use the same identity across visits and authorize any service at the current location. Share the main exchange. Vary greetings, explanations, responses and companion interjections according to race, class, background, specialization, traits, training, possessions, present companions, known facts and prior choices. Let a priest greet a Paladin differently, an Elf ask about an inscription or a Gravekeeper recognise a burial custom. Allow flavour without a bonus. Avoid assumptions about ancestry, prescribing personality or writing every combination. Respect what each speaker knows. Someone already briefed should be able to act on the news.

### Adventures and consequences

| Work | What carries it forward |
| --- | --- |
| Ordinary contracts | Repeatable procedural income, equipment and advancement independent of story progress |
| Personal requests | Short authored circumstances arising from a person, discovery or prior decision |
| Campaign adventures | Main and founder stories with persistent participants, decisions and consequences |

Use the [existing construction path](../decisions/002-content.md) for all three. Authored definitions can require inhabitants, objects, relationships, encounters, layouts and objectives while leaving compatible details to the generator. Reuse [world entities and environmental interactions](dungeon-master.md), party management, checks, combat, inventory, equipment, settlement and persistence. Validate bounded conditions and effects in versioned content. Exclude separate scenario engines, story-specific Rust handlers, unrestricted scripts and runtime generative AI.

Allow independent inhabitants, conversations and standalone quests. Campaigns group existing quests. Dialogue must navigate explicitly, distinguish speech, action and narration, and retain the order of exchanges. A filtered choice never redirects the player.

Check authored objective conditions against live expedition facts and custody at extraction. Preserve discoveries independently of successful return and never duplicate unique possessions on retry. Branches may return to the same event. Carry forward rescued people, evidence custody, resources, damaged infrastructure and relationships. Change participants, information, assistance, approaches and reachable outcomes where those facts matter. Keep progress private to the character and company, even when two players are talking to the same person. The founder’s permanent class determines one [class campaign](../design/narrative/class-campaigns.md). Provide other ways to reach essential main objectives through allies, discoveries or preparation, including for solo founders.

A source commissions work. A family describes the site. Lastbridge, Harrowden, Greywake, Saint Orra’s Rest, Briarholt, Dunwarren and royal representatives can offer work in several compatible families. Relationships and decisions can open new stock, intelligence and contracts without a reputation meter, special currency, travel interface or faction simulation.

### Advancement, equipment and preparation

Plan worthwhile decisions throughout levels 1–20 for founders and companions. Review similar level 11 abilities and the wait for level 20 specialization actions. Consider choices in ability development, class mechanics, resource recovery, Expert and Master training and retraining. Keep reserve development manageable and avoid large skill trees. Preserve the base class and existing specialization and respec constraints. Exact grants, prices and timing need balance review.

Extend the [forge](../../content/play/forge.json) across all nine classes and their paths. Distinguish universal bonuses, effects that need a particular mechanic and properties restricted to a class or specialization. Show whether the intended wearer can trigger a benefit. Support ability and resource interactions alongside general and skill modifiers. Define eligibility, materials, weights and modifiers in content over reusable triggers and effects. **Mythril Blade of the Assassin** illustrates a possible roll. Mythril is canonical and a future material. Keep named items and class-themed combinations out of Rust.

Merchants, discoveries, sources and optional expedition opportunities should tell players where useful equipment might turn up. Preserve uncertain finds and surprises worth changing the party for. Give gold competing uses in training, specialist supplies, information, recruitment and trade. Review consumables at early, middle and late levels. Keep rest free. Exclude hunger, wear, salaries, arbitrary expenses and extra currencies.

Extend private summaries, receipts and the journal to connect accomplishments, participating members, discoveries and personal objectives to actual decisions. After the campaign and at level 20, leave room to pursue a loadout, develop a different party or take work from a new client. Avoid an achievement checklist.
