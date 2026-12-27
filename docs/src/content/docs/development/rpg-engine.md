---
title: RPG engine
---

Two Rust libraries can run without a Termyra catalogue, server or client. [`rpg`](https://github.com/sxmxc/termyra/tree/main/crates/rpg/src) resolves mechanical choices. [`dungeon-master`](https://github.com/sxmxc/termyra/tree/main/crates/dungeon-master/src) uses `rpg` to construct places, choose groups and propose responses to play. A host supplies its own identities, content, turn schedule and persistence.

[`termyra-game`](https://github.com/sxmxc/termyra/tree/main/crates/game/src) is one such host. It defines the company, classes, equipment slots, combat intentions, tavern services, expeditions, time, rewards and story consequences. It combines the two libraries with Termyra’s game types and Dramaturge dialogue. The realm authorizes commands and saves the results.

## Use the libraries independently

For a Rust project beside a Termyra checkout, add these local dependencies. A project using mechanics alone can omit `dungeon-master`.

```toml
[dependencies]
rpg = { path = "../termyra/crates/rpg" }
dungeon-master = { path = "../termyra/crates/dungeon-master" }
```

This program builds a connected map and authorizes a main action costing one point. The host’s roster puts actor 41 at index zero. The host decides which actors are eligible. A bad selection returns an error before any roll.

```rust
use dungeon_master::space::{grow, Layout};
use rpg::combat::{Action, Targets};
use rpg::resolution::{Edge, Stream};

fn main() {
    let mut terrain = Stream::new(8);
    let rooms = grow(8, &mut terrain).unwrap();
    let map = Layout::connect(&rooms, 35, false, 8, &mut terrain).unwrap();
    assert!(map.dist.iter().all(|distance| *distance < 8));

    let action = Action { cost: 1, quick: false, targets: Targets::Select(1) };
    let payment = action.authorize(3, false, [(0, 41_u16)], &[41]).unwrap();
    assert_eq!(payment.targets, vec![0]);
    assert_eq!(payment.remaining, 2);

    let mut checks = Stream::new(17);
    let roll = Edge::default().check(&mut checks, 4, 13);
    println!("{:?}", roll.degree(true));
}
```

Apply a successful payment and the consequences of the roll together. Store the streams with the resulting state. Keeping checks separate from terrain lets you add a room without changing the next check.

## Where rules live

| Operation | Library behavior | What the host supplies |
| --- | --- | --- |
| Check or attack | `rpg::resolution` rolls dice and resolves d20 checks. `combat::Attack` previews and resolves a strike. | Modifier, difficulty, damage and the effect of success or failure. |
| Take a turn | `combat::order` orders initiative. `Action::authorize` checks cost, quick action availability and distinct eligible targets. `Conditions` tracks amounts and sources. | Actors, usable abilities, durations, triggers and when to end a turn. |
| Manage belongings and people | `inventory` merges and splits stacks and handles equipment conflicts. `Party` checks membership and deployment. | Implement `Stack`, define slot conflicts and choose roster and active limits. |
| Build a place | `dungeon_master::composition` draws weighted modules with dependencies. `space` connects rooms and finds distances. | Implement `Module`, choose the eligible pool, size, loop probability and floors. |
| Populate the map | `encounter::Budget` compares affordable combinations. `population::Snapshot` plans movement and confrontations from a common starting state. | Eligible inhabitants, costs, rivalries, noise and consequences of each response. |
| Track a request | `interaction::Gate` records a resolution once. `Custody` checks transfers. `Progress::evaluate` counts required conditions and alternatives. | Which facts hold, how they were achieved and what they earn. |

### Limits and choices

- The d20 proficiency table returns `None` outside levels 1–20. For custom progression, pass your own ordered XP thresholds to `rpg::attained` and supply your own bonus to `Edge::check`.
- The grid generator grows up to 81 places in a nine-by-nine area with cardinal movement. This bounds the search for a connected layout. Termyra uses [smaller maps](/termyra/authoring/contracts/#configure-the-board).
- Encounter selection takes at most 12 candidates per draw to cap exhaustive search at 4,096 subsets. Termyra chooses which enemies qualify and what each costs.
- `Party` takes roster and deployment limits as type parameters. Termyra allows 12 companions on the roster and three in the field alongside the founder.

## From command to consequence

Consider a Termyra player trying to get past a barrier. The client sends an action and a target. The words the player typed, the drawing of the map and the description of the barrier have no authority over the result.

| Question | Where to look under [`adventure/`](https://github.com/sxmxc/termyra/tree/main/crates/game/src/adventure) |
| --- | --- |
| Whose turn is it, and can the company act here? | `mod.rs` routes the command according to the current game state, including any battle in progress. |
| Is this action available on this target? | `world/actions.rs` uses the same live facts to offer and check actions. A blocked object may be visible before the company can take it. |
| Is a roll needed? | A placement can name a fact that makes an action reliable. Otherwise an attempt can specify a skill and difficulty. `discovery.rs` resolves field checks with the acting character, available help and the expedition’s check stream. |
| What changed? | An attempt can spend resources, leave an injury, record a failure or open access. An action that takes time can also draw attention. `world/mod.rs` tests conditions against the resulting state. |
| Has the company earned payment? | `settlement.rs` handles extraction and its effects on equipment, progression and story. Meeting a condition and returning safely are separate events. |

A failed roll is a valid turn. Trying a closed action is a rejected command. `Game::apply_in_realm` resolves changes on a copy and publishes them only on success. Rejection leaves the original state and random streams intact. See [checks and combat](/termyra/reference/rules/) for the arithmetic.

### A Warrior’s first technique

The [Warrior discipline](https://github.com/sxmxc/termyra/blob/main/content/play/disciplines/starting.json) gives Sundering Chop skill ID 0. It costs one Rage, targets one foe and deals 2d8 Slashing damage before modifiers. [Combat actions](https://github.com/sxmxc/termyra/blob/main/crates/game/src/encounter/actions.rs) translate the technique into an `Action`, check the selected foe and build an `Attack` with the Warrior’s modifiers and the target’s response to Slashing. The preview uses no randomness. Resolution rolls to hit and rolls damage only on a hit. A miss still costs the Rage.

Authors can change the dice or cost in [disciplines](/termyra/authoring/characters/). The rule that equipment magic excludes Slashing belongs to Termyra’s [combat code](https://github.com/sxmxc/termyra/blob/main/crates/game/src/combat.rs). The reusable strike receives the resulting numbers.

## Identity and relationships

A definition describes capabilities. A placed instance owns its history. Two barriers can use the same definition and still have different people behind them. A room and slot identify the particular obstruction. A placement key identifies a subject across rooms, so a witness can supply information about one piece of evidence even when several look alike.

Conditions read those facts directly. A request might require contact with someone and accept either custody of their papers or a clear route for them. The order of actions is up to the player. Information can also affect an action on an independent visit, where there is no request to satisfy.

The catalogue can change the skill, access, relationships, support and consequences of existing actions. A new kind of action or lasting effect needs Rust rules and validation. Expose its meaning through the realm and shared client if players need to see or choose it. The [worked example](/termyra/authoring/dungeon-master/#a-stray-animal) follows a change in available actions without adding a command.

## Movement and perception

Rooms form a graph. Movement follows a passage that is open in the current state. Opening a gate changes the routes available to the company and other occupants. Sight requires a clear view. Sound travels along open passages and can carry around an obscured approach. Hearing movement gives less information than seeing the group. The realm sends observations appropriate to the company’s position and discoveries.

In [`inhabitants.rs`](https://github.com/sxmxc/termyra/blob/main/crates/game/src/adventure/inhabitants.rs), Termyra builds a snapshot with each group’s home, location, attention, behavior and surviving strength. `Snapshot::responses` takes the company’s previous position, noise and a test for rivalries. It returns travel, attention and opponent choices indexed by the original groups. Termyra applies those decisions and resolves clashes, so one group moving first cannot change another group’s observation. A rival’s victory can open a route without earning the company a victory. Nothing advances while the player reads, chats or disconnects.

## Save, resume and replay

The seed can reconstruct a fresh visit under compatible rules and definitions. It cannot tell you which gate the player opened. The realm persists the game, including issued offers, the active map, company, discoveries, relationships, encounters and random stream positions. It records accepted commands and results transactionally. An identical retry of the latest accepted decision returns the current view without applying its effects again.

To replay, start from the recorded initial state, use the matching engine, content and realm rules, and apply the accepted commands in order. Cosmetic wording uses separate choices. To resume, load and validate the saved state, including the existing expedition. Regenerating it from the current catalogue would lose decisions.

See [realm persistence](/termyra/development/architecture/) for service boundaries, [catalogue compatibility](/termyra/authoring/validation/) for definition changes and [upgrades](/termyra/updates/) for checking an installation before changing versions.
