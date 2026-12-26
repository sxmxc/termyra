---
title: Building procedural adventures with the Dungeon Master
---

Suppose a survey crew is trapped after a cave-in. The crew needs a rescue, the foreman wants an explanation and the survey office wants its payroll ledger. You can support all three contracts by describing one accident, who owns the ledger and what each employer wants.

The **Director** is the part of the game’s [Dungeon Master](/termyra/playing/dungeon-master/) that composes these situations and arranges opposition. Authors supply reusable definitions. The engine chooses compatible combinations and tracks what the player changes. An authored expedition instead specifies its own rooms, links, destination and work. Both use the same field actions and combat rules.

## Build an incident

This is a map of dependencies. The Director can evaluate several candidate plans before constructing any rooms.

```text
Dungeon family ── compatible settings ── sites and members
       │                                      │
       └──────── compatible incident ─────────┘
                         │
            affected people and property
                │                 │
          possible cause      employer goals
          trace + account     feasible targets
                └────────┬────────┘
                     board offer
                         │
             reachable rooms and patrols
```

All paths below start in [content/play](https://github.com/sxmxc/termyra/tree/main/content/play). The catalogue loader resolves the arrays in each resource directory by stable ID.

### Set the scene

A **family** supplies the dungeon’s rooms, features, hazards and inhabitants. A **setting** describes a population that could be there. This entry from [settings/populations.json](https://github.com/sxmxc/termyra/blob/main/content/play/settings/populations.json) puts the same worksite in four families.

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

The family must match both the incident and the setting. The incident requires the survey site and affects a particular member. The obstruction restrains that member. Another incident can `add` a site instead, as the second blast adds a timer. The title includes its article so the task can read “Investigate the cave-in”. The incident skill influences equipment generation. Each interaction defines its own check.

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

1. **Compare offers.** Penalize recent incidents and overlap with advertised goals, subjects, employers, incidents, target keys and settings. A repeated goal with the same subject costs more. The subject is the entity ID for a named target or the incident ID for investigations and negotiations. Display names never decide a tie. Seeded order does.
2. **Pin the assignment.** The offer records the seed, family, setting, event, goal and target keys. A referral replaces one offer, compares against those that remain and needs an objective achievable without the Keeper.
3. **Build the map.** [Generation](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/generation.rs) grows a connected route with branches and possible loops. It reserves a distant room for the Keeper. Only optional leaves can hide behind locked or secret passages. Required keys stay reachable on open routes. Referrals omit the Keeper and these optional gates.
4. **Place the groups.** Follow open passages from the entrance without crossing the Keeper’s room. Each group needs enough space for its members and controllers within eight object slots. `Anywhere` permits the entrance. `Approach` favors an unguarded approach on referrals. Other groups normally stay beyond the entrance. Room and slot identify each instance even if two grilles have the same name.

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

In the handlers group use `{"key":"client","choose":["reeve"],"subject":"traveller"}` alongside `{"key":"traveller","choose":["foal","mare"],"needs_help":true}`. The reeve can respond even if the player helped before talking. Helping the linked subject reduces Move and Free difficulty by two on assignment obstructions and reopens those failed attempts. Helping elsewhere has no such effect.

| To add | Definition and relationship |
| --- | --- |
| A parcel | Give an object `portable: true` and put its ID in the supplies pool. A custodian can have a persuasion check and an account of the incident. |
| A disputed document | Give it a `reading` and put it in the loading group. Point each participant’s `reference` at that member. Each can accept the site’s `proposal` independently. |
| A hazard | Follow the alarm wire in the signal group. Define `disarm`, observations, force costs and a `forced` response. `{"damage":2,"drain":1}` costs up to two HP and one class point. Use a condition ID for illness or `treats` for a cure on careful success. |
| A barrier | Use `shift` for a movable obstacle. Reserve `blocked` and `trapped_dialogue` for restricted access. For an ordinary lock use a Chest in [features](https://github.com/sxmxc/termyra/blob/main/content/play/features/mine.json) and reference it from the family. An `inscription` adds reading. BookPage already supports key discovery. |

Name the feature before asking the player to act on it. Add aliases for visible parts. Hidden triggers gain their aliases on detection. Use `after` for what remains on a later visit. Check `actions <target>` before and after failure and after changing the circumstances.

Names and aliases allow 24 bytes. Provide one to twelve observations per applicable list, each up to 100 bytes after expansion. Check responses allow 96 bytes. Bind `{subject}` to a local member or, in a blocked observation, the actual obstruction. Accounts have no substitutions. The seed, room and slot select wording independently of gameplay draws. Read every pairing for grammar and unintended revelations.

The [action resolver](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/world/actions.rs) owns eligibility, checks, costs and retries. A new operation needs rules, projection, shared command handling and tests. An authored layout can reuse physical actions without inheriting incident links or alarm pressure.

## Patrols

A generated map starts with one guard site plus one per threat step above Low and one per eight rooms beyond five, limited by eligible rooms. The [Director](https://github.com/sxmxc/termyra/blob/main/crates/engine/src/adventure/director.rs) favors less-used eligible leads and considers rank, neighboring enemies and authored weights. Threat sets the elite chance and a budget scaled by the [deployed company](/termyra/playing/rules/).

- The lead is guaranteed. Minions, standard enemies and elites cost 3, 5 and 10 points. Add one for Alarm, Mend or Cover and adjust by level difference from the contract, with a minimum cost of two.
- Remaining points buy allies from the lead’s list. A repeated ID permits another copy. Ordinary groups below level 4 through Hard start with at most two opponents. Otherwise the cap is four.
- For ordinary patrols, elite escorts become eligible from Dire, or Mythic alongside an elite lead. Compare legal groups within `variety_slack` points of the best spend, doubling the allowance at Dire and Mythic. Compare IDs including duplicates regardless of order. Avoid the last lineup and frequent repeats first, then consider spending, overlap and roles.
- A Keeper reserves seven points, reduced to one from Deadly or with Banner. Its escort selection excludes elites and leaves room for later reinforcements if slots remain.

## Try a change and check the result

Use a disposable checkout with the normal Rust toolchain. From the repository root, reproduce the production example first.

```sh
cargo test --locked -p termyra-content --test expedition incident_facts_and_contracts_vary_independently -- --nocapture
```

Look for `shared` in the output. With play release 29, seeds 38 and 39 give the same survey crew, ledger, foreman and evidence in the Archive but different commissions. The `separate` example shows what happens when the company takes the papers before rescuing the crew. The test compares circumstances independently of exact room layouts.

1. In the disposable copy, edit only the `collapse` report in `content/play/incidents/accidents.json` to read “The roof gave way during a survey.” Leave the keys, targets and cause weights intact.
2. Repeat the command. The brief should use the new report. The same pairs should still demonstrate the difference between a situation and a task.
3. Run the following tests. The first checks invalid references, including a trace that points at the handlers. The second loads new entities in a temporary catalogue and exercises their actions. Finish with the content suite.

```sh
cargo test --locked -p termyra-content --test sources reject_incompatible_incident_and_unbound_narration
cargo test --locked -p termyra-content --test sources author_without_new_dispatch
just test content
```

If the loader rejects a relationship, check the key in every eligible population and whether the selected entity supports the requested action. A successful load cannot establish that the report reads naturally or a witness knows only what they could have seen. Review the combinations and [check compatibility](/termyra/authoring/validation/) before distributing changed definitions.
