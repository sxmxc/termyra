---
title: Building procedural adventures with the Dungeon Master
---

Start with the [family](/termyra/authoring/contracts/#prepare-a-family). A visit needs rooms, connections and things to discover. It can be quiet. The [Dungeon Master](/termyra/playing/dungeon-master/) can build a destination without a quest, a battle, an incident or a final opponent.

## From rooms to choices

1. [Generation](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/generation.rs) grows a route and branches, then adds eligible loops. Optional floor separation keeps a single crossing. The entrance is fixed. A guardian, if present, occupies a distant room. Ordinary templates draw from a shuffled pool with preference for a different template next door.
2. Set `shelter` on rooms that make good starting positions for inhabitants. Junctions also attract groups. The generator favors sites away from the entrance and other groups. Set `obscured` where the approach breaks sight in both directions. People can still hear through an open passage.
3. List useful feature IDs in a room’s `features`. These are preferences. The generator favors unused definitions, especially local preferences. Write descriptions that still work when a feature is absent. Optional locks and secrets protect extra routes or caches. Keys must be reachable before the lock. A lever or gate affects its own passage from either end of the connection, with the control in the room containing the feature.
4. For ordinary visits the engine can draw `Danger` and `Assistance` sites from one compatible setting. A quest can instead require specific people, objects and local relationships. Keep required targets on reachable routes. Use an [authored expedition](/termyra/authoring/expeditions/) when the exact sequence of rooms matters.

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

## Build an incident

Add an incident for a request with related circumstances. A single cave-in can support rescuing a crew, recovering a ledger or investigating the collapse. These definitions concern the optional quest.

All paths below start in [content/play](https://github.com/sxmxc/termyra/tree/main/content/play). The catalogue loader resolves the arrays in each resource directory by stable ID.

### Set the scene

A **family** supplies the dungeon’s rooms, features, hazards and inhabitants. A **setting** lists compatible sites and locals. This entry from [settings/populations.json](https://github.com/sxmxc/termyra/blob/main/content/play/settings/populations.json) puts the same worksite in four families.

```json
{
  "id": "works",
  "families": ["mine", "archive", "warren", "crypt"],
  "sites": ["supplies", "survey", "signal"],
  "locals": ["foreman", "miner", "sapper"]
}
```

Each **site** is a group whose members share a room. In [sites/locations.json](https://github.com/sxmxc/termyra/blob/main/content/play/sites/locations.json), the survey has a member with the local key `workers`. Its `choose` pool contains the entity `crew`. The supplies group contains this member.

```json
{
  "key": "shipment",
  "choose": ["records", "dispatch"],
  "access": ["Open", "Locked", {"Through": "porter"}, {"Through": "grille"}],
  "owner": "workers"
}
```

The key identifies one role in this population. The entity supplies its name, observations and actions. When the incident affects the workers, their shipment gets separated and draws its own access rule.

| Access | How the engine places the subject |
| --- | --- |
| `Open` | Within reach |
| `Locked` | In a family chest with a reachable key |
| `{"Through":"porter"}` | Behind a newly placed controller, here a person |
| `{"Local":"keeper"}` | Behind an accessible member with that key in the same group, if you define one |

The signal site is optional. [director.json](https://github.com/sxmxc/termyra/blob/main/content/play/director.json) gives optional danger an 80% chance unless the incident adds its own site. Optional assistance has a separate 28% chance in eligible convoys and depots. A setting’s `availability_percent` governs whether it competes normally or serves as a fallback. For example, the quay has a 42% chance to compete normally in the Archive, Mine and Warrens.

### Describe what changed

Find `collapse` in [incidents/accidents.json](https://github.com/sxmxc/termyra/blob/main/content/play/incidents/accidents.json). These are selected fields from that entry.

```json
{
  "id": "collapse",
  "title": "the cave-in",
  "skill": "engineering",
  "requires": "survey",
  "affects": "workers",
  "report": "The roof fell during a survey.",
  "obstructions": ["grille", "beam"]
}
```

The family must match both the incident and the setting. The incident requires the survey site and affects a particular member. The obstruction restrains that member. Another incident can `add` a site instead, as the second blast adds a timer. The title includes its article so the task can read “Investigate the cave-in”. The incident skill influences equipment offered as an assignment prize. Unrelated treasure uses its own draws. Each interaction defines its own check.

Keep the public report true for every possible cause. Put the explanation in the cause’s private `conclusion`. The Director draws a cause by weight and adds its `trace` site. Someone present who knows that cause can testify. Otherwise the Director draws an eligible person from `locals`.

<details data-pagefind-ignore>
<summary>Spoilers — Connect the survey evidence to an account</summary>

The two causes have weights 2 and 1. The first points to the `strut` group. Its member is keyed `trace` and uses the broken strut in [entities/evidence.json](https://github.com/sxmxc/termyra/blob/main/content/play/entities/evidence.json). Engineering can establish what made the marks. The foreman’s `accounts.strut` in [entities/people.json](https://github.com/sxmxc/termyra/blob/main/content/play/entities/people.json) mentions hearing a saw. The other cause leaves a split post and calls for Nature.

An account alone leaves the investigation open. Once heard, it allows the matching evidence to be investigated without a roll, even after a failed check. Keep the initial observation, testimony, check result and conclusion distinct so players can discover them in different orders.

</details>

### Match a request to the circumstances

Affected sites supply eligible employers. This is one entry from the survey’s `employers` array.

```json
{
  "request": "The survey office has lost contact.",
  "goals": [
    {"change": "Rescue", "targets": ["workers"]},
    {"change": "Investigate", "targets": ["trace"]}
  ]
}
```

A rescue needs a movable obstruction. An investigation needs an investigable trace belonging to the selected cause. The displaced supplies can support a separate request to recover `shipment` because it’s portable. Only the named targets count towards [contract completion](/termyra/playing/dungeon-master/#how-contracts-work). A player can take the ledger without freeing the crew.

Use [procedural contracts](/termyra/authoring/contracts/) to add an independent source with its own conditions and premium. Each eligible posting has its own seeded draw. The Director tries families in seeded order and compares candidates within a family. If a matching setting, incident, goal and targets already appear, it can try other families and a second population draw before falling back. A narrow request can repeat.

## From the board to the map

The [composition code](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/world/compose.rs) separates population, incident consequences and physical placement into different random streams. With the same offer seed, pinned definitions and rules, the engine can reconstruct the plan. A replay of the whole expedition also needs the same initial company, game state and ordered commands.

1. **Compare requests.** Prefer eligible requests that differ from recent incidents and the other offers. A repeated goal for the same subject costs more. Seeded order breaks ties. The choice concerns quest details. It does not require constructing several dungeons.
2. **Keep the terms.** The issued offer records its seed, family, setting, event, goal and target keys. A referral needs an objective achievable without a guardian.
3. **Place the related objects.** Follow open passages from the entrance without crossing the guardian’s room. Each site needs room for its members and controllers within eight object slots. `Anywhere` permits the entrance. `Approach` favors an unguarded approach on referrals. Room and slot distinguish two grilles with the same name.

For assigned groups on ordinary contracts, the Director scores open routes by distance plus the fewest patrols on a shortest path. Higher threat increases the sample size from one site by one per tier. The score is capped at that size. Sites matching or exceeding the best sampled score compete on occupancy in seeded order. A high threat can still produce a short route.

## Define what players can interact with

[People](https://github.com/sxmxc/termyra/blob/main/content/play/entities/people.json), [objects](https://github.com/sxmxc/termyra/blob/main/content/play/entities/objects.json) and evidence share an entity format. Use the fields for actions the target supports. These two entries come from the disposable `author_without_new_dispatch` test in [sources.rs](https://github.com/sxmxc/termyra/blob/main/crates/content/tests/sources.rs).

```json
[
  {
    "id": "reeve", "name": "reeve", "aliases": [],
    "observation": ["A reeve holds a lead."],
    "after": ["The reeve ties a loose knot."],
    "dialogue": ["Can you help my {subject}?"],
    "reply": ["My thanks. The {subject} is quiet again."]
  },
  {
    "id": "foal", "name": "foal", "aliases": [],
    "observation": ["A foal shies."],
    "after": ["The foal nuzzles your hand."],
    "calm": {
      "skill": "animal_handling", "dc": 9,
      "success": "The foal settles.", "failure": "The foal bolts away."
    }
  }
]
```

In the handlers group use `{"key":"client","choose":["reeve"],"subject":"traveller"}` alongside `{"key":"traveller","choose":["foal","mare"],"needs_help":true}`. The reeve can respond even if the player helped before talking. Helping the linked subject reveals nearby movement through open passages. It also reduces Move and Free difficulty by two on assignment obstructions and reopens those failed attempts. Helping elsewhere has no such effect.

| To add | Definition and relationship |
| --- | --- |
| A parcel | Give an object `portable: true` and put its ID in the supplies pool. A custodian can have a check and an account of the incident. Set `persuade.skill` to the skill that fits the approach. |
| A disputed document | Give it a `reading` and put it in the loading group. Point each participant’s `reference` at that member. Each can accept the site’s `proposal` independently. |
| A hazard | Follow the alarm wire in the signal group. Define `disarm`, observations, force costs and a `forced` response. `{"damage":2,"drain":1}` costs up to two HP and one class point. Use a condition ID for illness or `treats` for a cure on careful success. |
| A barrier | Use `shift` for a movable obstacle. Reserve `blocked` and `trapped_dialogue` for restricted access. For an ordinary lock use a Chest in [features](https://github.com/sxmxc/termyra/blob/main/content/play/features/mine.json) and reference it from the family. An `inscription` adds reading. BookPage already supports key discovery. |

Name the feature before asking the player to act on it. Add aliases for visible parts. Hidden triggers gain their aliases on detection. Use `after` for what remains on a later visit. Check `actions <target>` before and after failure and after changing the circumstances.

Names and aliases allow 24 bytes. Provide one to twelve observations per applicable list, each up to 100 bytes after expansion. Check responses allow 96 bytes. Bind `{subject}` to a local member or, in a blocked observation, the actual obstruction. Accounts have no substitutions. The seed, room and slot select wording independently of gameplay draws. Read every pairing for grammar and unintended revelations.

The [action resolver](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/world/actions.rs) owns eligibility, checks, costs and retries. Standard field actions use fixed RPG skills. The creation catalogue supplies the attribute for each skill. A new operation needs rules, projection, shared command handling and tests. An authored layout can reuse physical actions without inheriting incident links or alarm pressure.

## Patrols

Every generated visit has a one-in-six chance to skip ordinary patrols, except when a contract offers patrol clearance as an alternative. A required guardian can still be present on a quiet visit. Otherwise the map starts with one guard site plus one per threat step above Low and one per eight rooms beyond five, limited by eligible rooms. The [Director](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/director.rs) favors less-used eligible leads and considers rank, neighboring enemies and authored weights. Threat sets the elite chance and a budget scaled by the [deployed company](/termyra/playing/rules/).

- The lead is guaranteed. Minions, standard enemies and elites cost 3, 5 and 10 points. Add one for Alarm, Mend or Cover and adjust by level difference from the expedition, with a minimum cost of two.
- Remaining points buy allies from the lead’s list. A repeated ID permits another copy. Ordinary groups below level 4 through Hard start with at most two opponents. Otherwise the cap is four.
- For ordinary patrols, elite escorts become eligible from Dire, or Mythic alongside an elite lead. Compare legal groups within `variety_slack` points of the best spend, doubling the allowance at Dire and Mythic. Compare IDs including duplicates regardless of order. Avoid the last lineup and frequent repeats first, then consider spending, overlap and roles.
- A lead with [ordered escorts](/termyra/authoring/enemies/#tune-difficulty) reserves the cost set on its definition and excludes elite escorts. A reinforcement wave requires its own eligibility and free slots.

## Try a change and check the result

Use a disposable checkout with the normal Rust toolchain. From the repository root, reproduce the production example first.

```sh
cargo test --locked -p termyra-content --test expedition incident_facts_and_contracts_vary_independently -- --nocapture
```

Look for `shared` in the output. Compare offers with the same people and evidence but different requests. The `separate` example shows what happens when the company takes the papers before rescuing the crew. The test compares circumstances independently of exact room layouts.

1. In the disposable copy, edit only the `collapse` report in `content/play/incidents/accidents.json` to read “The roof gave way during a survey.” Leave the keys, targets and cause weights intact.
2. Repeat the command. The brief should use the new report. The same pairs should still demonstrate the difference between a situation and a task.
3. Run the following tests. The first checks invalid references, including a trace that points at the handlers. The second loads new entities in a temporary catalogue and exercises their actions. Finish with the content suite.

```sh
cargo test --locked -p termyra-content --test sources reject_incompatible_incident_and_unbound_narration
cargo test --locked -p termyra-content --test sources author_without_new_dispatch
just test content
```

If the loader rejects a relationship, check the key in every eligible population and whether the selected entity supports the requested action. A successful load cannot establish that the report reads naturally or a witness knows only what they could have seen. Review the combinations and [check compatibility](/termyra/authoring/validation/) before distributing changed definitions.
