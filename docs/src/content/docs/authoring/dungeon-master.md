---
title: Dungeon Master
description: Build a destination from weighted sites, encounters and relationships, then test how the inhabitants and available actions change during play.
---

The Dungeon Master uses the [RPG engine](/termyra/development/rpg-engine/) to construct a place and respond to the company’s actions. A family supplies the local possibilities. A seed makes the choices reproducible. A request can offer payment for an outcome in that place. Players can also [set out on their own](/termyra/playing/dungeon-master/) or follow an [authored route](/termyra/authoring/expeditions/).

## What the seed determines

With the same company state, compatible rules and catalogue, opening the board again shows the same opportunities. Each offer carries its own seed. Geography, encounters, site selection and treasure use separate streams. Each site draws its members and their access together. Changing the wording of an observation won’t reroll a fight.

- **Geography.** [Generation](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/generation.rs) grows a connected route with branches and possible loops. A second floor has a single crossing. A featured group can occupy a distant room. Locks and secrets can protect side routes. The company must be able to reach a key before it needs the key.
- **Rooms.** Mark `shelter` where inhabitants might gather and `obscured` where a passage breaks sight. Junctions and shelter attract groups. Local `features` are preferences. Write room descriptions that still work if an object appears elsewhere.
- **Sites.** [Composition](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/world/compose.rs) draws from sites compatible with the family and available space. A weight of six gives twice the chance of a weight of three *when both compete in the same draw*. A dependency can bring in a site without a separate draw. Shared dependencies appear once. Sites that would reuse a placement key cannot appear together.
- **Work.** On the board, a [request](/termyra/authoring/contracts/) must fit the sites and groups present. The Director favors requests the company hasn’t seen recently. If none fit, it can try once more with a compatible site included. A direct visit skips this matching entirely.

## Define what players can interact with

Use [entities](https://github.com/sxmxc/termyra/tree/main/content/play/entities) for capabilities and [sites](https://github.com/sxmxc/termyra/tree/main/content/play/sites) for placement. Members of one site share a room. A site can require another site elsewhere. Reserve `requires` for things that need to coexist. Leave independent discoveries free to turn up on their own.

Give each member a `key` and a pool of entity IDs in `choose`. If a relationship relies on reading a document, every alternative for that document needs a `reading`. Use the member’s key for a relationship with a specific instance. For example, this member of Termyra’s supplies site refers to `workers` from its required survey site.

```json
{
  "key": "shipment",
  "choose": ["records", "dispatch"],
  "access": ["Open", "Locked", {"Through": "porter"}, {"Through": "grille"}],
  "owner": "workers"
}
```

Access can be open, locked in a family chest, controlled by a new entity (`Through`) or controlled by an existing member in the same room (`Local`). Allow room for extra controllers. `Interior` excludes the entrance, `Anywhere` permits it and `Approach` favors a room without enemies. Higher threat favors sites along longer or more heavily guarded approaches, subject to space.

Give a visible target a short observation and aliases players can discover. Use `after` for a later visit. Keep the result of a check out of the first description. Use `subject` to connect a speaker’s response to someone nearby. A witness’s `accounts` map names the evidence definitions they can explain. Set the witness placement’s `knows` to a placement key to guarantee a specific source of information after a failed check. Otherwise a local subject takes priority. Asking that witness supports investigation of the particular evidence they know.

## The grey mare in Termyra

<details data-pagefind-ignore>
<summary>Spoilers — Follow a placement through a failed check and a second approach</summary>

Run `just analyze adventures 136 0` and compare the `force` and `contract` traces in `records.jsonl`. With Termyra’s play 31 catalogue, this visit to Blackstone Ossuary includes [`stray_team`](https://github.com/sxmxc/termyra/blob/main/content/play/sites/workshops.json). It requires `stables`, which puts a [feed card](https://github.com/sxmxc/termyra/blob/main/content/play/entities/workshops.json) under the key `tack`. The card and the mare occupy different rooms. The team has this member.

```json
{"key":"traveller","choose":["mare"],"needs_help":true,"support":{"Read":"tack"}}
```

1. The `force` route finds the [mare](https://github.com/sxmxc/termyra/blob/main/content/play/entities/people.json) first and tries `calm mare`. A roll of 7 plus 1 falls short of Animal Handling DC 13. The game records the attempt. Switching to Help won’t grant another roll.
2. The player finds the oats and uses `read card`. The card explains why the mare shies. This satisfies the mare’s `support` condition. The mare still needs help.
3. Back at the mare, `calm mare` is available again and succeeds without a roll. The mare’s `reveals_on_help` also lets the company check for nearby movement. The mare’s description changes and `Helped` now holds for `traveller`.

The board offered [`loose_mare`](https://github.com/sxmxc/termyra/blob/main/content/play/requests/workshops.json). That last change satisfies the request. Extraction pays the ten gold bounty. The `contract` route reads the card first and avoids the roll entirely. The same actions and consequences for the mare are available on an unpaid visit.

</details>

## Inhabitants

A family’s `inhabitants` list names the possible leads. Attach behavior to those leads in the family’s `populations` array. Here is an entry from the [mine](https://github.com/sxmxc/termyra/blob/main/content/play/families/mine.json).

```json
{
  "id": "burrowers",
  "leads": ["rat", "beetle"],
  "hostile_to": ["cutters"],
  "disposition": "Neutral",
  "hearing": 1,
  "investigate": false,
  "pursuit": 1,
  "radius": 2,
  "cautious": true
}
```

- Give each population a unique local ID and at least one lead. A lead can belong to only one population. An unassigned lead stays put and is hostile on contact. The [patrol rules](#patrols) determine who accompanies the lead.
- `disposition` towards the player can be `Friendly`, `Neutral` or `Hostile`. A rivalry declared by either population allows a clash. Use distinct local IDs in `hostile_to`. Here a neutral group can fight cutters independently of the player.
- `hearing` limits detection to 0–2 open passages. Enable `investigate` for groups that should follow a sound. Footsteps carry one passage. Loud actions can carry two. A hostile group can also see into an adjacent unobscured room through an open passage.
- `radius` bounds travel from home in passages, up to 22. Zero holds position. `pursuit` bounds memory of a lost target to 0–6 turns. A group can move one room per reaction. A `cautious` group looks for an unoccupied escape when a rival’s surviving strength is at least one and a half times its own. A dead end can force a fight.
- Proximity affects play. Put a noisy feature near an open junction and several groups might converge. Put it beyond a closed gate and the same action can go unheard. Never promise a specific arrival in the feature’s success text.

## Patrols

A family can leave `inhabitants` empty. Even with eligible leads, a visit can have no patrols. A featured group is a separate choice. The [Director](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/director.rs) favors less-used eligible leads and considers rank, neighboring enemies and authored weights. Threat sets the elite chance and a budget scaled by the [deployed company](/termyra/playing/rules/).

- The lead is guaranteed. In [Termyra’s tuning](https://github.com/sxmxc/termyra/blob/main/content/play/director.json), minions, standard enemies and elites cost 3, 5 and 10 points. Add one for Alarm, Mend or Cover and adjust by level difference from the expedition, with a minimum cost of two.
- Remaining points buy allies from the lead’s list. A repeated ID permits another copy. Ordinary groups below level 4 through Hard start with at most two opponents. Otherwise the cap is four.
- For ordinary patrols, elite escorts become eligible from Dire, or Mythic alongside an elite lead. Compare legal groups within `variety_slack` points of the best spend, doubling the allowance at Dire and Mythic. Compare IDs including duplicates regardless of order. Avoid the last lineup and frequent repeats first, then consider spending, overlap and roles.
- A lead with [ordered escorts](/termyra/authoring/enemies/#tune-difficulty) reserves the cost set on its definition and excludes elite escorts. A reinforcement wave requires its own eligibility and free slots.

## Try a change and check the result

In a disposable copy, change a member’s support from reading a document to examining it. Check that examining the document now changes the available actions before the player reads it. Would the description alone tell the player enough?

Run `just test content` to check references, dependencies, generated visits and save integrity. Use [adventure diagnostics](/termyra/development/commands/) to sample many seeds. Then play the changed route, including a failure, a return visit and extraction. Verify that the player can discover each approach from the description and available actions. Check [compatibility](/termyra/authoring/validation/) before replacing definitions on a populated realm.
