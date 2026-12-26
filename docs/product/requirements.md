# Approved direction

Players use a keyboard-first native or browser terminal to play private, action-driven adventures and join a shared realm community. Prioritize enjoyable play, reliability, maintainability, extensibility, client parity, operational simplicity and accessibility.

This specification describes approved direction. Some examples describe design goals. Check the [player handbook](../src/content/docs/playing/index.md) for available actions, [tuning notes](mechanics.md) for measurements and the [roadmap](../roadmap.md) for acceptance.

## Intended flow

Launch either client → authenticate or restore → choose a realm → create or select → enter the current location or resume a private adventure. New characters start at their realm’s Tin Bell, the only playable hub. Account registration, verification, login, logout and recovery work in the secure stack. Realm entry requires a one-use grant. A diagnostic handshake grants no access.

- One account spans official realms. Each realm has persistent identity, independent state, community and a predefined versioned ruleset. No transfers, cross-realm trading, inventories or progression.
- Allow multiple persistent characters within realm slot limits. Players explicitly choose a class. Validate names, ownership and identifying data server-side.
- Normal permits recovery from death. Hardcore permanently archives dead characters in a memorial, freeing active slots. Gameplay flags cannot override these rules.
- Each character initially has at most one active solo adventure. Generate from a seed, define an objective and completion conditions, save and resume without offline progress. Apply outcomes once, transactionally. Retain completed, failed and abandoned history.
- An authored, rule-driven game master responds to deterministic commands. Support contextual help, aliases, autocomplete and available actions. Keep social state separate. No LLM, continuous shared simulation or synchronous group runs.
- Both clients need persistent drafts, history, scrollback, independent adventure/chat/status areas, resize support, visible focus and reconnection. Use structured events and readable typography. Never fabricate activity.

### Entering play

Selection opens play directly once the realm grants control, without another connection or confirmation. Inspection stays separate. Creation still requires review. Initialize play on the first authorized read only when no state exists. Restore preparations or an unfinished adventure on return. Missing definitions and incompatible saves require explicit recovery. Never silently relocate, reroll or overwrite.

Both clients present actions and effects in order, showing health, resources and conditions at each step. Offer local pacing, detail and accessibility settings. Reconnection shows the saved scene. Playback cannot advance play. Distinguish named speech from narration and show costs, targets and consequences. Identify the wearer and the destination of displaced gear before a transfer.

## Accounts and realm access

One account spans all official realms. Both the username and the private email address must be globally unique. Accept either at login. Reserve @ for email and use the same validated canonical keys for registration, login, recovery and uniqueness. Account usernames and character names are separate identities. Character names must be unique within a realm.

Account usernames preserve capitalization for display. Require 3–24 ASCII letters, digits or underscores, starting with a letter. Reject consecutive or trailing underscores. Reserve admin, administrator, moderator, system, server, gamemaster and support regardless of case. Apply identical registration validation in both clients with clear feedback and authoritative server enforcement. Character naming has a separate realm policy.

Enforce globally unique lowercase keys in PostgreSQL for both identifiers. Lowercase the entire email including the local part. Preserve the original validated address for delivery, including dots and plus tags. Never apply provider-specific transformations. Use the same normalization for verification, recovery and future email changes.

Both clients must support keyboard-driven registration, verification, protected resend, login, forgotten password, reset, optional remembered login, logout and realm selection. Show actionable account and connection errors. Keep sensitive input out of ordinary output, history, diagnostics and logs. Never persist plaintext passwords or expose private email or authentication data.

Require verified email before public gameplay. Recovery uses expiring single-use email credentials, indistinguishable responses for unknown accounts, secure password replacement and session revocation. Local and production flows must exercise real SMTP delivery and redemption.

Allow concurrent account sessions with expiration and revocation. Use platform-secure storage for remembered authentication. Recover gracefully after interruption. Only one active gameplay connection may control each character. Prevent concurrent mutation.

Authenticate with the account service before accessing its official directory. Authorize entry server-side before character selection. Realm servers never receive passwords. Characters stay in their originating realm under its independently configured ruleset.

## Content ownership and layouts

Authors can extend content within supported mechanics without changing the engine. Support explicitly authored and procedurally generated layouts through common definitions, construction, validation and simulation. Reproduce seeded construction under compatible versions. See [ADR 002](../decisions/002-content.md).

## Characters and ownership

Termyra is a dark fantasy world of independent adventuring companies on the frontier. See the [approved setting](../design/narrative/README.md). Build a headless, deterministic actor model shared by players, persistent companions, NPCs, creatures and summons through composition. Keep account/session concerns outside simulation. Version data-driven content and expose authoring and validation to the owner.

Each account defaults to five active slots per realm, configurable by that realm. Each character exclusively owns one adventuring company, progression, equipment, inventory, currency, personal storage, companions, reputation, knowledge and adventure history. No transfers, inheritance or shared gameplay inventory. Confirm creation once, grant starting items atomically and prevent retries from duplicating effects. Support one controlling connection per character with safe reconnect and fencing.

Names preserve capitalization. Enforce transactional lowercase uniqueness per realm, 3–24 ASCII letters and separators combined. Permit internal apostrophes and hyphens and an optional surname separated by one ordinary space. No consecutive or outer separators, digits, underscores or other punctuation. Reserve system and administrative identities and misleading variants. Race-specific generated suggestions undergo the same availability checks. Pronouns are optional. Exclude appearance customization, portraits, generated descriptions and mandatory biographies. Acquired features may emerge in play.

Deletion releases the slot, with seven days for recovery and name reservation. Restore only with a valid available name and a free slot. Voluntary retirement is permanent, archives history, releases the slot and reserves the name for 30 days. Final Hardcore death archives character and company permanently and releases the slot. Reserve the name for seven days except for immediate reuse by the originating account. Keep immutable internal IDs across name reuse. Never bypass Hardcore death via deletion or retirement. Block both during active adventures. Require clear confirmation for destructive actions.

## Creation

See the [creation catalogue](../../content/) for class paths, skill associations and background grants.

Both clients provide a compact keyboard-first roster, empty state, Quick and Custom creation, contextual help, inspection, review, selection, entry, deletion, recovery, retirement and archive access. Quick selects race and class, applies editable recommendations, takes a name or suggestion and requires review and confirmation. Custom also selects background, attributes, skills, zero to two compatible starting traits, equipment and identity. Show costs, remaining points, capabilities, grants and consequences in context. Navigate back without unnecessarily losing work, explain invalidated choices and recalculate dependencies. Both paths use one server validator. Persist only after explicit confirmation.

All race, class and background combinations are valid. Races confer no mandatory attribute distribution. Human adaptability grants an extra skill. Elf grants perception, darkvision and magical sleep resistance. Dwarf grants resilience, poison resistance and stonework knowledge. Halfling offers luck with limited rerolls. Orc offers exceptional endurance. Gnome grants mechanical aptitude and magical resistance. Goblin grants scavenging, improvisation and trap interaction. Tiefling grants infernal heritage, fire resistance and innate magic. Vampirism, undeath and lycanthropy are acquired transformations.

One permanent base class, no multiclassing. Start at level 1. Unlock specialization at 5 with level cap 20. Equipment access depends on proficiency. Cross-class skill learning is permitted.

Purchase scores 8 through 15 at costs 0, 1, 2, 3, 4, 5, 7, 9 with a budget of 27. Add +2 and +1 to different attributes. Starting maximum 17 and natural cap 20. Use floor((score − 10) / 2). Track purchases, bonuses, permanent improvements, equipment and temporary modifiers separately.

Untrained adds zero, Trained adds level proficiency, Expert adds one and a half times proficiency rounded down and Master doubles proficiency. Track race, class, background and player selection sources. Resolve duplicates with alternative eligible selections. Keep skills, equipment proficiencies and abilities distinct. No unlimited advancement from repetition.

Each background provides a capability, possessions, knowledge, narrative identity and potential hooks. Starting traits pair meaningful benefits and costs across builds and may conflict. Keep acquired traits, conditions, diseases, curses, injuries and transformations separate.

## Combat and progression

Use traditional classes and specializations with D&D-inspired d20 checks, meaningful attributes and skills, health, mana and stamina. D&D 5e is a complexity reference only. No published ruleset is adopted wholesale. Turn-based JRPG-style combat gives the player full control of the party. Any future optional tactics must preserve that control. Target roughly two to four rounds for ordinary encounters as a balance objective, without a round cutoff. Keep persistent conditions meaningful and manageable. Resolve mechanics server-side through the deterministic headless engine using versioned data. See [rules and rolls](../src/content/docs/reference/rules.md) for implemented checks and combat.

Long-term experience progression weights objectives, with equivalent peaceful and combat opportunities and no duplicate resolution rewards. Retraining with Ysra Dain at the Tin Bell is free once, then costs level-scaled gold. No mandatory real-time cooldown or respec during adventures. Support ambiguous and evil decisions, independent NPC, companion and faction reactions, reputation and relationships without a fixed alignment or universal morality score.

Preserve issued adventures, private consequences and actual equipment rolls across reconnects and release transitions.

## Campaigns and company progression

The [narrative design](../design/narrative/README.md) owns the setting and story outcomes.

### Conversations and company knowledge

Keep existing members, formation and possessions in the shared character sheet. Only Recruit offers candidates and only the merchant handles sales and storage. Show the Tavern panel with **Services** and **People** tabs following Chat. People lists available inhabitants and visiting clients. Adventurers continues to show connected players. Keep recruitment, trade, rest, equipment, advancement, expeditions and conversations at the Tin Bell. Distinguish exploration, optional quests and stories on the board. Use selectable responses in the [shared compact interface](../design/interface.md). Preserve keyboard focus, return selection, readable browser controls and unrelated drafts. Reading a response must never choose it.

A visible inhabitant must be discoverable on arrival and through ordinary exploration commands. Use the same identity across visits and authorize any service at the current location. Share the main exchange. Vary greetings, explanations, responses and companion interjections according to race, class, background, specialization, traits, training, possessions, present companions, known facts and prior choices. Let a priest greet a Paladin differently, an Elf ask about an inscription or a Gravekeeper recognise a burial custom. Allow flavour without a bonus. Avoid assumptions about ancestry, prescribing personality or writing every combination. Respect what each speaker knows. Someone already briefed should be able to act on the news.

### Adventures and consequences

| Work | What carries it forward |
| --- | --- |
| Destinations | Explore, discover, fight or seek treasure without accepting a quest |
| Optional quests | A person or circumstance can add objectives, information or rewards |
| Personal requests | Short authored circumstances arising from a person, discovery or prior decision |
| Campaign adventures | Main and personal stories with persistent participants, decisions and consequences |

These are ways to play Termyra. Other settings may use the same [construction rules](../decisions/002-content.md) with different content and combinations of mechanics. Authored definitions can require inhabitants, objects, relationships, encounters, layouts and objectives while leaving compatible details to the generator. Reuse [world entities and environmental interactions](../src/content/docs/authoring/dungeon-master.md), party management, checks, combat, inventory, equipment, settlement and persistence. Validate bounded conditions and effects in versioned content. Exclude separate scenario engines, story-specific Rust handlers, unrestricted scripts and runtime generative AI.

Allow independent inhabitants, conversations and standalone quests. Campaigns group existing quests. Dialogue must navigate explicitly, distinguish speech, action and narration, and retain the order of exchanges. A filtered choice never redirects the player.

Check authored objective conditions against live expedition facts and custody at extraction. Preserve discoveries independently of successful return and never duplicate unique possessions on retry. Branches may return to the same event. Carry forward rescued people, evidence custody, resources, damaged infrastructure and relationships. Change participants, information, assistance, approaches and reachable outcomes where those facts matter. Keep progress private to the character and company, even when two players are talking to the same person. The player character’s permanent class determines one [class campaign](../design/narrative/class-campaigns.md). Provide other ways to reach essential main objectives through allies, discoveries or preparation, including for solo players.

A family describes the site. A person can offer a quest there. Lastbridge, Harrowden, Greywake, Saint Orra’s Rest, Briarholt, Dunwarren and royal representatives can offer work in several compatible families. Relationships and decisions can open new stock, intelligence and contracts without a reputation meter, special currency, travel interface or faction simulation.

### Advancement, equipment and preparation

Give players and companions the same advancement choices through level 20, including specialization, mastery, advanced skill training and retraining. Preserve original creation choices. First selection offers a skippable Dungeon Master introduction from race, background and class, available afterward in the Journal. See [advancement](mechanics.md#advancement).

The [forge](../../content/play/forge.json) generates equipment for all nine classes and their paths. Distinguish universal bonuses, effects that need a particular mechanic and properties restricted to a class or specialization. Show whether the intended wearer can trigger a benefit. Support ability and resource interactions alongside general and skill modifiers. Define eligibility, materials, weights and modifiers in content over reusable triggers and effects. Mythril is available on eligible generated bases in the Mine, Archive and Crypt. Material selection does not guarantee a particular modifier. Rare and better rolls can carry a [conditional property](mechanics.md#equipment-and-item-generation). Class and specialization requirements apply to that property. Keep named items and class-themed combinations out of Rust.

Merchants, discoveries, sources and optional expedition opportunities should tell players where useful equipment might turn up. Preserve uncertain finds and surprises worth changing the party for. Give gold competing uses in training, specialist supplies, information, recruitment and trade. Review consumables at early, middle and late levels. Keep rest free. Exclude hunger, wear, salaries, arbitrary expenses and extra currencies.

Extend private summaries, receipts and the journal to connect accomplishments, participating members, discoveries and personal objectives to actual decisions. After the campaign and at level 20, leave room to pursue a loadout, develop a different party or take work from a new client. Avoid an achievement checklist.

## A working tavern

The Tin Bell is the sole playable hub. Each realm has an independent community and private character saves. Service availability respects the current rules and character state. Realm configuration does not determine the [fictional setting](../design/narrative/README.md).

The terminal remains compact and keyboard-first. Use short descriptions, changing opportunities, rumors and useful NPC exchanges to convey activity. Show only implemented interactions. Explain an unavailable action when a real rule prevents it. Preserve draft, focus, scroll and context on both clients.

The [tavern](https://sxmxc.github.io/termyra/playing/tavern/) provides the sheet, company, inventory, trading, storage, rest and board. Use the pack for the journal. Keep chat and presence optional. Visitors respond to established decisions. A founder can pursue a personal story alongside the main campaign while ordinary exploration remains available.

Other settlements provide origins, clients and adventure destinations. Keep their services accessible through the inn where applicable.

## Ownership and visibility

| State | Authority and visibility |
| --- | --- |
| Account and authorization | Global account service. Realm access uses a scoped grant and renewable lease. |
| Character and company | Realm and authenticated owner. One character exclusively owns one company. It cannot be inherited, transferred or shared between characters on the same account. |
| Tavern identity and services | Content defines the inn. The realm determines available services. A shared place grants no access to another character’s state. |
| Current context | Private character state, including location or adventure and company participation. Online presence is separate. |
| Rumors and world events | Realm-wide where applicable. Personal knowledge and resulting offers stay private. |
| Chat and presence | Authorized realm and current location, subject to participation and visibility policy. |
| Offers, recruit candidates, companions, party | Private to the founding character and company. Other players cannot deplete either list. |
| Equipment, inventory, currency, storage | Character-owned. Allocating gear to a companion cannot change the player character’s ownership boundary. |
| Journal, adventure instance, combat, rewards and progression | Private character/company state. Only specifically approved public ranking data can leave this boundary. |

The player character is the ownership root. A run shares discoveries. Members retain their own health, equipment, training and experience. These choices cannot introduce an account stash, player trades or cross-realm effects. No cooperative adventures, real-time multiplayer combat or player interference.

## Companions

Characters start alone and can continue solo. Recruit individually generated, persistent NPCs through the tavern. Manage active and reserve companions privately. Composition should affect preparation, exploration and combat. The player controls every active member. Each recruit keeps individual equipment, progression, conditions and recovery. Preserve the company on archival under the character rules.

Five private candidates persist through rest and reconnect. Settlement replaces the board. Successful completion also refreshes candidates and specialty stock. The first hire per player character is free, later hires debit gold once and there are no wages. Recruit up to twelve and deploy up to three alongside the player character. Overflow hires join reserves. Rearrange at safety and return allocated company gear on dismissal. Active members earn full eligible XP and reserves half, subject to the [catch-up floor](mechanics.md#advancement). Normal companions can recover. Confirmed Hardcore companion death is permanent.

## Offers and adventure lifecycle

The board presents multiple distinct private choices. Vary objectives, risks, environments and rewards. Useful previews include title, premise, objective, category, difficulty, risks, preparation advice, potential rewards, known conditions and restrictions.

| Transition | Observable guarantee |
| --- | --- |
| Generate an offer | Derive a stable opportunity from compatible definitions and private state. Persist enough to keep the choice intact. Refresh through completed adventures and explicit gameplay events only. |
| Present | Show comparable alternatives. Reading, disconnecting or reconnecting cannot consume or regenerate them. |
| Accept | Select an offer to review without reserving it. No expense, reroll or progress occurs. |
| Prepare | Review the party, supplies and equipment. Cancel to change them at safety. Explicit departure accepts the offer and starts the run in one transaction. |
| Construct | Use [ADR 002](../decisions/002-content.md) for authored and seeded construction. Validate before publishing a playable state. A failed attempt cannot spend resources twice or strand the player. |
| Enter | Atomically verify control, party and one-active-adventure constraint. Commit the initial state, compatibility references and applicable costs before acknowledging. Retry returns the committed outcome. |
| Play and resolve | Commands advance exploration, interactions, encounters and objectives. Determine success, partial completion, withdrawal, failure or applicable incapacity and death through versioned rules. |
| Apply consequences | Commit final state, history, company changes, rewards, progression, applicable death and slot changes exactly once. Logical resolution and settlement must never expose a partially applied outcome. |
| Continue | Restore the permitted safe location, recovery state or archive. Show a durable journal result and updated opportunities when eligible. |

Completion may advance objectives and progression. Partial completion preserves the actual objective record. Withdrawal at the entrance secures collected loot. Abandoning elsewhere forfeits field loot. Both forfeit the bounty. Failure records the failed outcome. Incapacitation may require further resolution before the run is terminal. Apply companion consequences only under approved rules. Normal permits recovery. Final Hardcore character death permanently archives character and company, preserves a memorial and history, releases the slot and enforces the [name reservation](#characters-and-ownership). Never route a deceased Hardcore character back to play. A session interruption is suspension, never automatic withdrawal or failure.

## Game master and content

The server orchestrates rule-driven events using validated definitions, current state and commands. Compose modular encounters, generated objectives, reusable narrative and conditional choices with persistent consequences. Owners can extend content without hand-authoring every quest, dungeon or sequence. Explicit adventures remain optional. Some accept a journal assignment on departure. Field work can change available actions and routes. A commitment made in conversation can require another expedition before settlement. Both paths share construction, validation, representation, deterministic engine and resolution. Preserve alternatives around essential failed checks. No runtime generative AI.

## Time and recovery

Ordinary decisions have no real-time deadline. Explicit actions alone can advance simulated time under future rules. Rest and recovery are deliberate. No passive character gains, adventure refresh, offline progress or background combat. Suspend on disconnect or lost authority. Reauthorize and resume the last committed context after reconnect or restart, including RNG continuation. Session expiry, administrative deadlines, deletion recovery, reservations and security controls still use real time. Inn rest is free and restores health and class resources and clears treatable conditions. See [recovery](https://sxmxc.github.io/termyra/playing/recovery/).

## Optional social play

Allow realm communication with tavern chat and participation scoped to the current location. The full private game works with chat hidden or unavailable. Provide keyboard controls to show, hide, focus and leave chat. Keep chat drafts and commands separate. Present incoming messages quietly without stealing focus, interrupting creation or displacing gameplay output. Never consume turns, change RNG, advance time or require a social connection for private actions.

Authenticate subscriptions and sends. Validate membership, message type, size, character safety and rate on the server. Reject terminal controls, render text safely, bound queues and handle slow clients. Departure ends Tavern presence and delivery. Realm chat and whispers remain available on expeditions. Disconnect, lease loss or revocation ends all delivery. Reauthorize on reconnect. Protect email, account credentials, private activity and undisclosed identity. The public username connects a player’s social identities. Enforce realm-local participation, blocks, evidence access and restrictions across characters. See [staff procedures and retention](../src/content/docs/hosting/commands.md#realm-staff-and-maintenance). Evaluate delivery architecture before expanding community features. No IRC, external provider or new deployed service is assumed.

## Dynamic adventures and itemization

See [current mechanics](../src/content/docs/reference/rules.md#contracts-and-settlement) and [Dungeon Master guide](../src/content/docs/authoring/dungeon-master.md) for the supported subset. A company returning to the same family should face different situations, make different decisions and see the consequences. Keep typed exploration, fast manual JRPG turns and the existing deterministic server game master. Compose reusable authored parts so authors can design a situation once and use it across compatible adventures.

A player character can hear a personal request under People and agree to help without departing. Check the ordinary board for work from that contact. The [contract rules](../src/content/docs/reference/rules.md#contracts-and-settlement) describe how a return affects the promise.

### Adventure composition

A destination can be worth visiting for its own sake. Let geography, occupants and objects create opportunities that make sense together. Any visit can be quiet. A quest can offer payment for a change the company can bring about. Keep unrelated choices independent. Preserve explicitly staged encounters. In ordinary exploration, return through an accessible exit. Completed objectives may allow immediate return outside combat.

Inhabitants can notice movement, respond to sound, pursue, retreat or confront one another. Let players anticipate and exploit those responses. An empty room grants no victory credit. Preserve active expeditions through disconnects and restarts. Discard the instance on settlement, retaining earned character progress, discoveries, decisions and history. Prevent trivial abandonment from refreshing postings and supplies. See [ADR 002](../decisions/002-content.md).

### Interactive encounters and identity

Let players act on what they can observe and what their company can do. For example, a witness can explain a mark, a rival can draw off a guard and a party member can help with a difficult check. A failed attempt can spend supplies, increase danger, give partial information or open another approach. Bound retries and keep a way forward without any one specialty.

Review racial and background capabilities, knowledge, proficiencies, neglected skills, companion opportunities and both benefits and drawbacks of each starting trait before activation. Verify each approved effect in the engine and show its actual use in creation and on the sheet. Use a small typed Rust vocabulary of conditions, checks, actions and consequences in validated data. Bound resolution and reject executable content and recursive rule chains.

### Dynamic combat and environmental consequences

Extend the existing planner before intent commitment. Consider health, available allies, party composition, conditions, battlefield hazards, alarms, disposition, morale and earlier choices. An injured opponent might retreat or surrender and a healer might prioritize an injured ally. Silencing an alarm could prevent reinforcements, convincing a scout could avoid a fight, restoring ventilation could clear a hazard and freeing a prisoner could expose a keeper weakness. Keep explicit company control and readable forecasts. Explain any rule that changes a committed action and update the visible intent accurately.

### Procedural equipment and loot

Resolve a durable instance from an authored base, eligible material, rarity, generation strength and weighted compatible prefix and suffix tiers. Bound rolls and stacking for d20 math. Mix conditional effects with environmental and exploration uses. Weight pools by family and situation. Keep distinctive authored uniques and allow exceptional or cursed trade-offs. Favor infrequent build choices over percentage growth, disposable upgrades or automatic rarity wins. Comparisons should suffice without an external calculator.

Generate once on the server with persisted randomness and idempotent commands. Test exact identity, values and effects from discovery through collection, drop and retrieval, equipment replacement, companion loans and returns, storage, sale and buyback, extraction, withdrawal, applicable loss and death. Verify reconnect, restart and later releases cannot reroll an item or restore lost gear. Preserve slots, training, capacity and simple fungible stacks. Apply modifiers in authoritative calculations and expose them through paginated inspection and comparison within wire limits.

### Campaign memory and consequences

Keep rescued people, agreements, keeper fates, standing, secrets, local relationships, decisions and companion participation private to the company. Use relevant facts to change future offers, rumors, merchant availability, advance intelligence, encounters, solutions and companion reactions. Explain decisions and outcomes in the journal alongside receipts. Optional floods, structural failures, awareness or ritual progress advance only through relevant actions and simulated time. Disconnection and suspension stop play.

Keep crafting, enchanting, durability and repair, player trading, open-world travel, continuous simulation, extensive diplomacy, romance, general dialogue trees, independent persistent summons and persistent alternate forms outside initial scope. Exclude runtime generative AI, new infrastructure, clients or frontend frameworks and general scripting. Differentiate all five families before considering another.
