# Locations, companies and private adventures

The [current runtime](../architecture/system.md) implements the first solo expedition. Later capabilities below remain planned. The [requirements](requirements.md) govern accounts, creation, ownership and lifecycle. [ADR 006](../decisions/006-location-and-time.md) governs isolation and time. The [roadmap](../roadmap.md) sequences delivery.

## Entering play

Launch either terminal, authenticate or restore a session, choose an authorized realm, then create or select a character. Selection should open play directly after the server grants control. Keep inspection separate. Do not add a second connection or confirmation screen. Creation still requires its existing review.

A new character begins at that realm’s designated starting tavern. On return restore the authorized context, including preparations or an unfinished private adventure. A missing definition or incompatible save requires explicit recovery. Never silently relocate, reroll or overwrite. Existing P3 characters receive a home on the first successful gameplay read under exclusive control.

At the tavern, inspect the company, gather information, review offers and prepare. Choose an opportunity, arrange companions and equipment, then embark. Explore, interact, make consequential decisions and fight where applicable. Resolve the outcome, return to safety if allowed, inspect changes and history, recover and prepare again.

## A working tavern

Each realm initially designates one tavern. Configure a stable location key independently of name, description, NPC identities, available services, rumors, narrative variants and realm-specific settings. Realms sharing a preset may have different places and communities. Service availability also respects the current rules and character state. No names, lore or NPC personalities are fixed here.

The terminal remains compact and keyboard-first. Use short descriptions, changing opportunities, rumors and useful NPC exchanges to convey activity. Show only implemented interactions. Explain an unavailable action when a real rule prevents it. Preserve draft, focus, scroll and context on both clients.

| Service | Player outcome | First dependency |
| --- | --- | --- |
| Character sheet | Inspect attributes, grants and available abilities, later progression | P4-A8 live inspection, P5 progression |
| Recruitment and party | Meet private NPC candidates, recruit individuals, switch active and reserve members | P6 |
| Inventory and storage | Manage equipment and carried items. Private storage remains future work. | P4-A9 inventory, P7 storage |
| Merchant and rooms | Buy and sell supplies and equipment, choose rest and eligible condition recovery | P7 |
| Barkeep and board | Ask about rumors, obtain leads, compare and accept adventures | P8 |
| Journal | Resume active objectives and review completed, failed or abandoned runs | P8 active, P11 outcomes |
| Chat and presence | Opt into local conversation and see participating players | P12 |

Additional taverns, settlements, guild halls, temples, shops or camps illustrate future uses only. No travel network, continuous simulation, scripting language or plugin system is implied.

## Ownership and visibility

| State | Authority and visibility |
| --- | --- |
| Account and authorization | Global account service. Realm access uses a scoped grant and renewable lease. |
| Character and company | Realm and authenticated owner. One character exclusively owns one company. It cannot be inherited, transferred or shared between characters on the same account. |
| Tavern identity and services | Realm configuration selects a location definition. Local rules decide availability. A shared place grants no access to another character’s state. |
| Current context | Private character state, including location or adventure and company participation. Online presence is separate. |
| Rumors and world events | Realm-wide where applicable. Personal knowledge and resulting offers stay private. |
| Chat and presence | Authorized realm and current location, subject to participation and visibility policy. |
| Offers, recruit candidates, companions, party | Private to the founding character and company. Other players cannot deplete either list. |
| Equipment, inventory, currency, storage | Character-owned. Allocating gear to a companion cannot change the founder’s ownership boundary. |
| Journal, adventure instance, combat, rewards and progression | Private character/company state. Only specifically approved public ranking data can leave this boundary. |

The founder is the ownership root. Future decisions include where to record company-wide versus individual knowledge, conditions, reward credit and item custody. These choices cannot introduce an account stash, player trades or cross-realm effects. No cooperative adventures, real-time multiplayer combat or player interference.

## Companions

Characters start alone and can continue solo. Recruit individually generated, persistent NPCs through the tavern. Manage active and reserve companions privately. Composition should affect preparation, exploration and combat. The player controls every active member. Integrate individual equipment, progression, conditions and recovery when their systems arrive. Preserve the company on archival under the character rules.

**Approved for P4-B.** The active party has one player character and up to three manually controlled companions. P3’s [Company](../../crates/engine/src/lib.rs) currently allows up to twelve roster IDs and at most three deployed companions, plus membership and uniqueness. [Storage](../../migrations/0002_characters.sql) records the founder. Neither establishes playable recruitment. Earlier planning specified immediate guild recruitment, a free first hire, no wages or upkeep, personality, loyalty and relationships, full eligible XP for active members and half for reserves, Normal resurrection and permanent Hardcore companion loss. These earlier approvals are historical where this assignment reopens their mechanics. Keep personality and relationships as narrative direction without prescribing a simulation. The tavern now hosts recruitment. Do not infer final active or reserve limits, availability refresh, hiring costs, compensation, loyalty systems, mortality, progression formulas or equipment restrictions. Reconcile any revised limits with existing checks and saves before changing them. Character Hardcore death remains binding.

## Offers and adventure lifecycle

The board presents multiple distinct private choices. Vary objectives, risks, environments and rewards. Useful previews include title, premise, objective, category, difficulty, risks, preparation advice, potential rewards, known conditions and restrictions. Exact fields, presentation, count, difficulty, reward calculation, generation timing and rerolls need owner approval.

| Transition | Observable guarantee |
| --- | --- |
| Generate an offer | Derive a stable opportunity from compatible definitions and private state. Persist enough to keep the choice intact. Refresh through completed adventures and explicit gameplay events only. |
| Present | Show comparable alternatives. Reading, disconnecting or reconnecting cannot consume or regenerate them. |
| Accept | Authorize ownership, location and current eligibility. Commit one decision transactionally. Reject stale or competing requests without partial changes. Acceptance alone does not start exploration. |
| Prepare | Manage the eligible party, supplies and equipment. Revalidate restrictions before departure. Decide cancellation and reservation rules before release. |
| Construct | Use [ADR 002](../decisions/002-content.md) for authored and seeded construction. Validate before publishing a playable state. A failed attempt cannot spend resources twice or strand the player. |
| Enter | Atomically verify control, party and one-active-adventure constraint. Commit the initial state, compatibility references and applicable costs before acknowledging. Retry returns the committed outcome. |
| Play and resolve | Commands advance exploration, interactions, encounters and objectives. Determine success, partial completion, withdrawal, failure or applicable incapacity and death through versioned rules. |
| Apply consequences | Commit final state, history, company changes, rewards, progression, applicable death and slot changes exactly once. Logical resolution and settlement must never expose a partially applied outcome. |
| Continue | Restore the permitted safe location, recovery state or archive. Show a durable journal result and updated opportunities when eligible. |

Completion may advance objectives and progression. Partial completion preserves the actual objective record. A voluntary withdrawal records abandonment where terminal. Failure records the failed outcome. Incapacitation may require further resolution before the run is terminal. Apply companion consequences only under approved rules. Normal permits recovery. Final Hardcore character death permanently archives character and company, preserves a memorial and history, releases the slot and enforces the [name reservation](requirements.md#characters-and-ownership). Never route a deceased Hardcore character back to play. Destination, retention, penalties, loss, resurrection details and companion outcomes remain decisions. A session interruption is suspension, never automatic withdrawal or failure.

## Game master and content

The server orchestrates rule-driven events using validated definitions, current state and commands. Compose modular encounters, generated objectives, reusable narrative and conditional choices with persistent consequences. Owners can extend content without hand-authoring every quest, dungeon or sequence. Explicit adventures remain optional. Both paths share construction, validation, representation, deterministic engine and resolution. Preserve alternatives around essential failed checks. No runtime generative AI. The P8 game master discussion must settle objective models, bounded selection, failure handling, authoring controls and replay compatibility before algorithms are chosen.

## Time and recovery

Ordinary decisions have no real-time deadline. Explicit actions alone can advance simulated time under future rules. Rest and recovery are deliberate. No passive character gains, adventure refresh, offline progress or background combat. Suspend on disconnect or lost authority. Reauthorize and resume the last committed context after reconnect or restart, including RNG continuation. Session expiry, administrative deadlines, deletion recovery, reservations and security controls still use real time. Calendar, costs, recovery amounts and condition durations remain open.

## Optional social play

Allow realm communication with tavern chat and participation scoped to the current location. The full private game works with chat hidden or unavailable. Provide keyboard controls to show, hide, focus and leave chat. Keep chat drafts and commands separate. Present incoming messages quietly without stealing focus, interrupting creation or displacing gameplay output. Never consume turns, change RNG, advance time or require a social connection for private actions.

Authenticate subscriptions and sends. Validate membership, message type, size, character safety and rate on the server. Reject terminal controls, render text safely, bound queues and handle slow clients. Remove presence and stop delivery on departure, disconnect, lease loss or revocation. Reauthorize on reconnect. Protect email, account credentials, private activity and undisclosed identity. Provide abuse reporting and enforceable moderation before opening communication. Decide display identity, visibility defaults, blocking, sanctions, reporting escalation, retention, deletion and channels before P12. Evaluate delivery architecture then. No IRC, external provider or new deployed service is assumed.
