# Locations, companies and private adventures

The [current runtime](../architecture/system.md) supports private solo and company expeditions. See the current [training schedule and path effects](mechanics.md#class-techniques). The [requirements](requirements.md) govern accounts, creation, ownership and lifecycle. [ADR 006](../decisions/006-location-and-time.md) governs isolation and time. The [roadmap](../roadmap.md) sequences delivery.

## P6 — RPG Depth and Player Experience

Players should see actions and their effects in order, with the relevant health, resources and conditions visible at each step. Both clients offer local pacing, detail and accessibility settings. Reconnecting shows the current saved scene. Presentation never advances play. Use character names, distinguish speech from narration and keep mechanical costs, targets and consequences explicit. Identify the wearer and where replaced gear will go before a transfer.

See [campaign and company requirements](requirements.md#p7--campaigns-class-identity-and-company-progression) for later additions and the [roadmap](../roadmap.md) for acceptance.

## Entering play

Launch either terminal, authenticate or restore a session, choose an authorized realm, then create or select a character. Selection should open play directly after the server grants control. Keep inspection separate. Do not add a second connection or confirmation screen. Creation still requires its existing review.

A new character begins at the Tin Bell in that realm. On return restore the authorized context, including preparations or an unfinished private adventure. A missing definition or incompatible save requires explicit recovery. Never silently relocate, reroll or overwrite. The first authorized read under character control initializes play when no state exists.

At the tavern, inspect the company, gather information, review offers and prepare. Choose an opportunity, arrange companions and equipment, then embark. Explore, interact, make consequential decisions and fight where applicable. Resolve the outcome, return to safety if allowed, inspect changes and history, recover and prepare again.

## A working tavern

The Tin Bell is the sole playable hub. Each realm has an independent community and private character saves. Service availability respects the current rules and character state. Realm configuration does not determine the [fictional setting](../design/narrative/README.md).

The terminal remains compact and keyboard-first. Use short descriptions, changing opportunities, rumors and useful NPC exchanges to convey activity. Show only implemented interactions. Explain an unavailable action when a real rule prevents it. Preserve draft, focus, scroll and context on both clients.

The [tavern](https://sxmxc.github.io/termyra/playing/tavern/) provides the sheet, company, inventory, trading, storage, rest and board. Use the pack for the journal. Keep chat and presence optional. Visitors respond to established decisions. A founder can pursue a personal story alongside the main campaign while ordinary contracts remain available.

The Tin Bell in Lastbridge is the permanent and only playable town hub in the campaign design. Other settlements provide origins, clients and adventure destinations. Keep their services accessible through the inn where applicable.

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

Completion may advance objectives and progression. Partial completion preserves the actual objective record. Withdrawal at the entrance secures collected loot. Abandoning elsewhere forfeits field loot. Both forfeit the bounty. Failure records the failed outcome. Incapacitation may require further resolution before the run is terminal. Apply companion consequences only under approved rules. Normal permits recovery. Final Hardcore character death permanently archives character and company, preserves a memorial and history, releases the slot and enforces the [name reservation](requirements.md#characters-and-ownership). Never route a deceased Hardcore character back to play. A session interruption is suspension, never automatic withdrawal or failure.

## Game master and content

The server orchestrates rule-driven events using validated definitions, current state and commands. Compose modular encounters, generated objectives, reusable narrative and conditional choices with persistent consequences. Owners can extend content without hand-authoring every quest, dungeon or sequence. Explicit adventures remain optional. Some accept a journal assignment on departure. Field work can change available actions and routes. A commitment made in conversation can require another expedition before settlement. Both paths share construction, validation, representation, deterministic engine and resolution. Preserve alternatives around essential failed checks. No runtime generative AI.

## Time and recovery

Ordinary decisions have no real-time deadline. Explicit actions alone can advance simulated time under future rules. Rest and recovery are deliberate. No passive character gains, adventure refresh, offline progress or background combat. Suspend on disconnect or lost authority. Reauthorize and resume the last committed context after reconnect or restart, including RNG continuation. Session expiry, administrative deadlines, deletion recovery, reservations and security controls still use real time. Inn rest is free and restores health and class resources and clears treatable conditions. See [recovery](https://sxmxc.github.io/termyra/playing/recovery/).

## Optional social play

Allow realm communication with tavern chat and participation scoped to the current location. The full private game works with chat hidden or unavailable. Provide keyboard controls to show, hide, focus and leave chat. Keep chat drafts and commands separate. Present incoming messages quietly without stealing focus, interrupting creation or displacing gameplay output. Never consume turns, change RNG, advance time or require a social connection for private actions.

Authenticate subscriptions and sends. Validate membership, message type, size, character safety and rate on the server. Reject terminal controls, render text safely, bound queues and handle slow clients. Departure ends Tavern presence and delivery. Realm chat and whispers remain available on expeditions. Disconnect, lease loss or revocation ends all delivery. Reauthorize on reconnect. Protect email, account credentials, private activity and undisclosed identity. The public username connects a player’s social identities. Enforce realm-local participation, blocks, evidence access and restrictions across characters. See [staff procedures and retention](../src/content/docs/hosting/commands.md#realm-staff-and-maintenance). Evaluate delivery architecture before expanding community features. No IRC, external provider or new deployed service is assumed.

## P5 — Dynamic adventures and itemization

See [current mechanics](mechanics.md#contracts-and-settlement) and [Director guide](dungeon-master.md) for the supported subset. A company returning to the same family should face different situations, make different decisions and see the consequences. Keep typed exploration, fast manual JRPG turns and the existing deterministic server game master. Compose reusable authored parts so authors can design a situation once and use it across compatible adventures.

A player character can hear a personal request under People and agree to help without departing. Check the ordinary board for work from that contact. The [contract rules](mechanics.md#contracts-and-settlement) describe how a return affects the promise.

### Adventure composition

Choose a family and environment, situation, objective, opportunities, complications, inhabitants and motives together. Match conditions, secrets, rewards and possible consequences by eligibility and compatibility tags. Let these choices shape topology, placement and resolutions. For example, a mine collapse traps workers. Tool marks on damaged supports point to sabotage. Toxic air complicates rescue, an exposed seam offers silver and the outcome affects guild standing.

Extend the validated generator and its versioned RNG streams. Bound repetition against recent private company history. Pin offers and persist generated decisions and discovered facts. Project only known information. Check reachability and multiple viable resolutions including after failed checks. Every complication should have a reason to be there.

### Interactive encounters and identity

Build reusable encounters around survivors, injured strangers, hostages, rivals, rituals, machinery, suspicious witnesses, evidence, territorial creatures and unstable routes. Offer applicable checks, tool use, environmental changes, companion help, negotiation, fighting, detours or accepting a cost. A failed attempt can spend supplies, increase danger, give partial information or open another approach. Bound retries and keep a way forward without any one specialty.

Review racial and background capabilities, knowledge, proficiencies, neglected skills, companion opportunities and both benefits and drawbacks of each starting trait before activation. Verify each approved effect in the engine and show its actual use in creation and on the sheet. Use a small typed Rust vocabulary of conditions, checks, actions and consequences in validated data. Bound resolution and reject executable content and recursive rule chains.

### Dynamic combat and environmental consequences

Extend the existing planner before intent commitment. Consider health, available allies, party composition, conditions, battlefield hazards, alarms, disposition, morale and earlier choices. An injured opponent might retreat or surrender and a healer might prioritize an injured ally. Silencing an alarm could prevent reinforcements, convincing a scout could avoid a fight, restoring ventilation could clear a hazard and freeing a prisoner could expose a keeper weakness. Keep explicit company control and readable forecasts. Explain any rule that changes a committed action and update the visible intent accurately.

### Procedural equipment and loot

Resolve a durable instance from an authored base, eligible material, rarity, generation strength and weighted compatible prefix and suffix tiers. Bound rolls and stacking for d20 math. Mix conditional effects with environmental and exploration uses. Weight pools by family and situation. Keep distinctive authored uniques and allow exceptional or cursed trade-offs. Favor infrequent build choices over percentage growth, disposable upgrades or automatic rarity wins. Comparisons should suffice without an external calculator.

Generate once on the server with persisted randomness and idempotent commands. Test exact identity, values and effects from discovery through collection, drop and retrieval, equipment replacement, companion loans and returns, storage, sale and buyback, extraction, withdrawal, applicable loss and death. Verify reconnect, restart and later releases cannot reroll an item or restore lost gear. Preserve slots, training, capacity and simple fungible stacks. Apply modifiers in authoritative calculations and expose them through paginated inspection and comparison within wire limits.

### Campaign memory and consequences

Keep rescued people, agreements, keeper fates, standing, secrets, local relationships, decisions and companion participation private to the company. Use relevant facts to change future offers, rumors, merchant availability, advance intelligence, encounters, solutions and companion reactions. Explain decisions and outcomes in the journal alongside receipts. Optional floods, structural failures, awareness or ritual progress advance only through relevant actions and simulated time. Disconnection and suspension stop play.

### Family identities and planning estimates

| Family | Distinctive interactions to explore |
| --- | --- |
| Crypt | Burial rites, curses, restless spirits, sealed tombs and forbidden sacred knowledge |
| Warren | Alarms, rival groups, prisoners, ambushes and negotiation |
| Mine | Structural damage, ventilation, excavation, deposits and trapped workers |
| Archive | Flooding, damaged records, ancient mechanisms, forbidden knowledge and contradictory evidence |
| Glasshouse | Toxic growth, contamination, alchemy, dangerous specimens and environmental controls |

Provisional estimates are 10–15 situations, 6–8 primary objectives, 25–35 encounters, 8–12 complications, 2–3 distinctive mechanics per family, 8–12 materials, 40–60 modifiers and 10–15 authored uniques. Prioritize distinct decisions, interaction quality and maintainable authoring. These estimates impose no quotas or separate approvals.

### Integrated acceptance

Play three adventures in one family and demonstrate materially different decisions and resolutions, including a keeper alternative. Identify each family's mechanics, coherent surprises, opportunities from character identity and equipment, and a prior choice that changes a later fight and a subsequent opportunity. Show responsive enemies with reliable intentions and a generated item that changes a build or approach. Trace custody, interrupt play and recover generated content, items, facts and consequences intact. Exercise existing characters and expeditions and equivalent play in both clients.

The independent P5 evaluation at fcdaa63 also scored 6/10 across 15 starts. Five extra outings probed specific issues. The seven-start corrective replay supported closure. It was shorter, used arranged progression and received no score. Preserve the comparison against the P4 baseline in artifacts/playtest/report.md (6/10 across 15 starts). Compare observed repetition, narrative coherence, discovery and willingness to replay through actual decisions and outcomes. Seed counts and catalogue size alone cannot establish improvement.

Keep crafting, enchanting, durability and repair, player trading, open-world travel, continuous simulation, extensive diplomacy, romance, general dialogue trees, independent persistent summons and persistent alternate forms outside initial scope. Exclude runtime generative AI, new infrastructure, clients or frontend frameworks and general scripting. Differentiate all five families before considering another.
