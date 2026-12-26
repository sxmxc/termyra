---
title: RPG engine
---

The [engine](https://github.com/sxmxc/termyra/tree/main/crates/engine/src) decides what can happen and applies the consequences. The [Dungeon Master](/termyra/authoring/dungeon-master/) uses those rules to build a particular place, stock it and decide how its inhabitants respond. Both run inside the same headless Rust library. The realm supplies a validated catalogue, a company and an authorized command.

## Use the library from another Rust project

For a project next to a Termyra checkout, add `termyra-engine = { path = "../termyra/crates/engine" }` under `[dependencies]`. You can use a single mechanic. For example, `resolution::Edge::check` takes a mutable `Stream`, a modifier and a difficulty. Parse a dice expression into `resolution::Dice` and call `roll` with the stream and a critical-hit flag.

For a whole destination, supply validated definitions. This function generates a ten-room visit at level one and threat zero for a family with an empty `inhabitants` list.

```rust
use termyra_engine::{
    adventure::{Entity, Expedition, Family, Region, Site},
    combat::Error,
};

fn visit(
    family: &Family,
    sites: &[Site],
    entities: &[Entity],
    seed: u64,
) -> Result<Expedition, Error> {
    Region {
        family,
        sites,
        entities,
        tonics: &[],
        forces: None,
    }
    .generate(seed, 10, 1, 0)
}
```

Supply `Forces` if the family includes enemy leads. Use `Expedition::passages` and `walk` to travel. For interactions, map your skill IDs to attributes with `Guide::for_skills`. Put the guide, family, entities, class definitions and alert threshold in `FieldRules`. Ask `actions_in` for the verbs on a particular room slot and pass the chosen verb, slot, rules and a mutable `Hero` to `interact_solo`. A host can test a fact such as `Condition::Read("panel".into()).holds(&visit)` after the action, where `visit` is the resulting expedition and `panel` is a placement key.

The host owns turn scheduling, encounter handling and storage of both expedition and actor. Termyra uses the full `Book` and `Game` path below. Its content loader supplies the setting, campaign, skills, classes, equipment, populations, encounter tuning and rewards. Its realm authorizes play and commits results. Neither the server nor Termyra’s campaign files are needed to call `Region::generate`.

## From command to consequence

Consider a player trying to get past a barrier. The client sends an action and a target. The words the player typed, the drawing of the map and the description of the barrier have no authority over the result.

| Question | Where to look under [`adventure/`](https://github.com/sxmxc/termyra/tree/main/crates/engine/src/adventure) |
| --- | --- |
| Whose turn is it, and can the company act here? | `mod.rs` routes the command according to the current game state, including any battle in progress. |
| Is this action available on this target? | `world/actions.rs` uses the same live facts to offer and check actions. A blocked object may be visible before the company can take it. |
| Is a roll needed? | A placement can name a fact that makes an action reliable. Otherwise an attempt can specify a skill and difficulty. `discovery.rs` resolves field checks with the acting character, available help and the expedition’s check stream. |
| What changed? | An attempt can spend resources, leave an injury, record a failure or open access. An action that takes time can also draw attention. `world/mod.rs` tests conditions against the resulting state. |
| Has the company earned payment? | `settlement.rs` handles extraction and its effects on equipment, progression and story. Meeting a condition and returning safely are separate events. |

A failed roll is a valid turn. Trying a closed action is a rejected command. `Game::apply_in_realm` resolves changes on a copy and publishes them only on success. Rejection leaves the original state and random streams intact. See [checks and combat](/termyra/reference/rules/) for the arithmetic.

## Identity and relationships

A definition describes capabilities. A placed instance owns its history. Two barriers can use the same definition and still have different people behind them. A room and slot identify the particular obstruction. A placement key identifies a subject across rooms, so a witness can supply information about one piece of evidence even when several look alike.

Conditions read those facts directly. A request might require contact with someone and accept either custody of their papers or a clear route for them. The order of actions is up to the player. Information can also affect an action on an independent visit, where there is no request to satisfy.

The catalogue can change the skill, access, relationships, support and consequences of existing actions. A new kind of action or lasting effect needs Rust rules and validation. Expose its meaning through the realm and shared client if players need to see or choose it. The [worked example](/termyra/authoring/dungeon-master/#a-stray-animal) follows a change in available actions without adding a command.

## Movement and perception

Rooms form a graph. Movement follows a passage that is open in the current state. Opening a gate changes the routes available to the company and other occupants. Sight requires a clear view. Sound travels along open passages and can carry around an obscured approach. Hearing movement gives less information than seeing the group. The realm sends observations appropriate to the company’s position and discoveries.

In [`inhabitants.rs`](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/inhabitants.rs), groups decide how to react from the same starting positions. Their destinations, opponents and surviving members can change on a turn. A rival’s victory can open a route without earning the company a victory. Nothing advances while the player reads, chats or disconnects.

## Save, resume and replay

The seed can reconstruct a fresh visit under compatible rules and definitions. It cannot tell you which gate the player opened. The realm persists the game, including issued offers, the active map, company, discoveries, relationships, encounters and random stream positions. It records accepted commands and results transactionally. An identical retry of the latest accepted decision returns the current view without applying its effects again.

To replay, start from the recorded initial state, use the matching engine, content and realm rules, and apply the accepted commands in order. Cosmetic wording uses separate choices. To resume, load and validate the saved state, including the existing expedition. Regenerating it from the current catalogue would lose decisions.

See [realm persistence](/termyra/development/architecture/) for service boundaries, [catalogue compatibility](/termyra/authoring/validation/) for definition changes and [upgrades](/termyra/updates/) for checking an installation before changing versions.
