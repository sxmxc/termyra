---
title: Dungeon Master
description: Build a destination from weighted sites, encounters and relationships, then test how the inhabitants and available actions change during play.
---

The `dungeon-master` library uses the [RPG engine](/termyra/development/rpg-engine/) to compose sites, connect rooms, choose encounters and respond to movement. Termyra supplies the eligible definitions and decides how to apply the results. A family supplies the local possibilities. A seed makes the choices reproducible. A request can offer payment for an outcome in that place. Players can also [set out on their own](/termyra/playing/dungeon-master/) or follow an [authored route](/termyra/authoring/expeditions/).

## What the seed determines

With the same company state, compatible rules and catalogue, opening the board again shows the same opportunities. Each offer carries its own seed. Geography, encounters, site selection and treasure use separate streams. Each site draws its members and their access together. Changing the wording of an observation won’t reroll a fight.

1. **Choose the destination and groups.** A visit has a family, size, level and threat. Draw the leads from the family’s eligible [inhabitants](#inhabitants). This can yield an empty list.
2. **Find sites that fit.** [Composition](https://github.com/sxmxc/termyra/blob/main/crates/game/src/adventure/world/compose.rs) considers family, space and other sites already selected. Weight six gives twice the chance of weight three when both compete in the same draw. Dependencies come along once. Sites that reuse a placement key cannot appear together.
3. **Match work on the board.** A [request](/termyra/authoring/contracts/) must fit the sites and groups present. If none fit, the board can try once more with a compatible site included. Direct visits skip this step.
4. **Build the map.** On departure, [generation](https://github.com/sxmxc/termyra/blob/main/crates/game/src/adventure/generation.rs) grows a connected route with branches and possible loops. A second floor has a single crossing. Locks and secrets can protect side routes. A key must be reachable before the company needs it.
5. **Place the inhabitants and discoveries.** Junctions and rooms marked `shelter` attract groups. Mark rooms `obscured` to break sight. Local `features` are preferences, so write room descriptions that still work if an object appears elsewhere. The [patrol rules](#patrols) determine who accompanies each lead.

When several requests fit, the board first avoids recent IDs, then recent combinations of mandatory and alternative conditions, whenever another choice exists. Earlier selections on this board also count. When all matches repeat, generation tries one more compatible site that can support different work. It compares the kinds of conditions in order. Changing just the target still repeats the pattern. A remaining request with one required condition and two alternatives has weight three against a single condition’s weight one. The board can also [combine two local requests](/termyra/authoring/contracts/#configure-the-board) that fit the sites already selected.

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

## Leave room for inference

Give players independent details they can compare and a reason to act on them. Name what the character sees or hears. Leave the significance open where the player can work it out. Decide what the client can verify and try losing each important source in turn.

<details data-pagefind-ignore>
<summary>Spoilers — Compare the mint’s marks</summary>

The [coin wrapper](https://github.com/sxmxc/termyra/blob/main/content/play/entities/evidence.json) shows a crown facing left. If the press supplied a [proof sheet](https://github.com/sxmxc/termyra/blob/main/content/play/entities/workshops.json), the player can read the mint’s instructions and investigate the marks on the rejected crowns. Examining the coins supports that investigation, even after failure. The `Learned` fact records a successful investigation. The player decides what the differences mean. The `bad_stamp` client also accepts the roll of coins itself, so a player who misses the press can still finish the job.

</details>

## A stray animal

<details data-pagefind-ignore>
<summary>Spoilers — Follow a placement through a failed check and a second approach</summary>

In [workshops.json](https://github.com/sxmxc/termyra/blob/main/content/play/sites/workshops.json), `stray_team` requires `stables`. The stables supply a feed card or a groom’s note under the key `tack`. The team has this member.

```json
{"key":"traveller","choose":["mare","mule"],"needs_help":true,"support":{"Read":"tack"}}
```

Suppose the draw gives you the [mare](https://github.com/sxmxc/termyra/blob/main/content/play/entities/people.json) and the feed card.

1. Try `calm mare`. If the Animal Handling check fails, switching to `help mare` won’t grant another roll. Both verbs address the same need.
2. Find the card and use `read card`. The instructions satisfy the mare’s `support` condition. She still needs help.
3. Return and use `calm mare`. The action is available again and succeeds without a roll. The description changes and `Helped` now holds for `traveller`. Reading the card first would have avoided the roll entirely.

That last fact satisfies [`loose_team`](https://github.com/sxmxc/termyra/blob/main/content/play/requests/workshops.json) if the company took the job. Extraction pays the bounty. The same interaction works on an unpaid visit. A different site, `hitching_rail`, can use the very same instructions to help silence an alarm.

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

A family can leave `inhabitants` empty. Even with eligible leads, a visit can have no patrols. The [Director](https://github.com/sxmxc/termyra/blob/main/crates/game/src/adventure/director.rs) favors less-used eligible leads and considers rank and authored weights. Threat sets the elite chance and a budget scaled by the [deployed company](/termyra/playing/rules/).

- The lead is guaranteed. In [Termyra’s tuning](https://github.com/sxmxc/termyra/blob/main/content/play/director.json), minions, standard enemies and elites cost 3, 5 and 10 points. Add one for Alarm, Mend or Cover and adjust by level difference from the expedition, with a minimum cost of two.
- Remaining points buy allies from the lead’s list. A repeated ID permits another copy. Ordinary groups below level 4 through Hard start with at most two opponents. Otherwise the cap is four.
- For ordinary patrols, elite escorts become eligible from Dire, or Mythic alongside an elite lead. Compare legal groups within `variety_slack` points of the best spend, doubling the allowance at Dire and Mythic. Compare IDs including duplicates regardless of order. Avoid the last lineup and frequent repeats first, then consider spending, overlap and roles.
- A lead with [ordered escorts](/termyra/authoring/enemies/#tune-difficulty) reserves the cost set on its definition and excludes elite escorts. A reinforcement wave requires its own eligibility and free slots.

## Try a change and check the result

In a disposable copy, change a member’s support from reading a document to examining it. Check that examining the document now changes the available actions before the player reads it. Would the description alone tell the player enough?

Run `just test content` to check references, dependencies, generated visits and save integrity. Use [adventure diagnostics](/termyra/development/commands/) to sample many seeds. Then play the changed route, including a failure, a return visit and extraction. Verify that the player can discover each approach from the description and available actions. Check [compatibility](/termyra/authoring/validation/) before replacing definitions on a populated realm.
