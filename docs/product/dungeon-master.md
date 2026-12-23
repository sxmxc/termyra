# Authoring adventures

These examples include hidden circumstances. For player controls see [exploration](https://sxmxc.github.io/termyra/playing/exploration/#field-interactions). The realm loads a validated [play book](../../crates/content/src/play.rs). Follow [play compatibility](../../content/README.md#play-compatibility) when changing an existing catalogue.

## Build an incident

Start with the people and property a place can support. Keep the world usable for several employers. The examples below use the [shipped populations](../../content/play/settings/populations.json), [site groups](../../content/play/sites/locations.json) and [accidents](../../content/play/incidents/accidents.json). Array files in each directory load by stable ID.

1. **Population.** A setting lists eligible families, groups and local people. The works can have surveyors, their supplies, an alarm and travellers. Other populations use the same alarm and travellers. Each group shares a reachable room. Use `Anywhere` to allow the entrance or `Approach` to favor an unguarded approach for a referral. Ordinary placement avoids the entrance. Groups with a chance use the [Director settings](../../content/play/director.json). Optional danger has an 80% chance. Handlers occur only in eligible depots and convoys, with a 28% chance even on referrals. The loading group stands alone at the Archive quay. Optional `availability_percent` gives a population a chance to compete normally (18% here). Otherwise it serves as a fallback if no other setting can supply a job.
2. **Possession and access.** A group member has a unique local `key` and a list of eligible entity IDs in `choose`. The supplies member has `"owner":"workers"`. The owner key identifies the group member elsewhere in this population. If the owner is affected, the papers become separated. Their own access pool determines what happens to them. This can be `"Open"`, `"Locked"` using the family's chest and key, `{"Through":"grille"}` using another entity, or `{"Local":"keeper"}` to use an existing member of this group. A member controlling access must itself be accessible.
3. **Event.** Give an incident a public `report`, a short `title` with its article, a relevant equipment `skill`, eligible families and an `affects` key. Use `requires` for a necessary site. For example, the collapse affects the workers at a survey. Its `obstructions` allow a grille or a beam. A second blast can instead `add` a live timer. The collapse definition says nothing about the papers, their placement, a culprit, who must be interviewed or how to finish.
4. **Causes and knowledge.** Each optional cause has a weight, a trace group, a stable ID and a private conclusion. A cut support has weight two and flood damage has weight one. The cut leaves a strut with tooth marks. A foreman’s `accounts.strut` describes hearing a saw. An actor already present with a matching account can speak about it. Otherwise the Director draws an eligible local. Keep reports accurate for all outcomes. Dialogue is testimony. The journal records the conclusion only after successful investigation.
5. **Employer interests.** Affected groups supply requests and desired changes. For example, the survey office has `{"request":"The survey office has lost contact.","goals":[{"change":"Rescue","targets":["workers"]},{"change":"Investigate","targets":["trace"]}]}`. The owner of the separated property can instead request `{"change":"Recover","targets":["shipment"]}`. A request must be achievable under the resulting circumstances. A referral needs a route without the Keeper.

An independent [contract source](../../content/README.md#contract-sources) uses the same checks. The board derives each eligible posting from its own seeded draw. The Director tries families in seeded order until a setting and event can meet the employer’s interests. It compares the candidates in that family against the ordinary board and recent events. When the same setting, incident, goal and targets are already advertised, try other families and a second population draw before falling back to the original posting. A narrow interest can still repeat. Another employer becoming available cannot change an existing offer. Only the public report, task and commission appear in the brief.

The [Director](../../crates/engine/src/adventure/world/compose.rs) uses separate draws for population, incident consequences and physical placement. It compares feasible offers across populations for each family. Repeated employers, goals, subjects, target keys, populations and incidents incur bounded penalties. Compare entity IDs for named subjects and incident IDs for investigations and negotiations. Display names and titles never change the score. Recent incidents carry a larger penalty than matching an employer. A referral compares the replacement with the offers that remain. Seeded order breaks ties. The offer pins the population, event, seed and required outcomes. Room slots identify instances even when names repeat. Only the goal's named targets count for settlement. The [rules reference](mechanics.md#contracts-and-settlement) lists the required states.

For assigned groups on ordinary jobs, compare open paths that avoid the Keeper. Count steps plus the fewest patrols on a shortest path. At higher threat, sample up to one site per tier including the first, cap scores at that sample size and keep sites at least as challenging as the best sample. Room capacity, seeded order and occupancy still matter. Referrals retain their approach preference.

## Define what players can interact with

[People](../../content/play/entities/people.json), [objects](../../content/play/entities/objects.json) and [evidence](../../content/play/entities/evidence.json) share a format. These are sample entries from the [temporary authoring test](../../crates/content/tests/sources.rs).

```json
[
  {"id":"reeve","name":"reeve","aliases":[],
   "observation":["A reeve holds a lead."],"after":["The lead hangs slack."],
   "dialogue":["Can you help my {subject}?"],"reply":["My thanks. The {subject} is quiet again."]},
  {"id":"foal","name":"foal","aliases":[],
   "observation":["A foal shies."],"after":["The foal nuzzles your hand."],
   "calm":{"skill":"animal_handling","dc":9,"success":"The foal settles.","failure":"The foal shies away."}},
  {"id":"parcel","name":"parcel","aliases":[],"portable":true,
   "observation":["A wax seal closes the parcel."]},
  {"id":"schedule","name":"loading order","aliases":[],
   "observation":["An order bears two seals."],"reading":"Millers load before noon. Weavers load after noon."}
]
```

In the handlers group use `{"key":"client","choose":["reeve"],"subject":"traveller"}` alongside `{"key":"traveller","choose":["foal","mare"],"needs_help":true}`. The same action helps either actor. The reeve can react even if the player helped before talking. Put the parcel in the supplies pool. To share a site with a custodian, add a member with a check using the persuasion skill and use its key in `Local`. That person can also have an account of an event. In the loading group replace the deed with the schedule. Each participant's `reference` points at the group member holding the document. Each can accept the site's `proposal` independently. Keep the proposal consistent with the reading and avoid quoting it in opening dialogue.

To add an environmental feature, copy the alarm wire under a fresh ID and include it in the signal group's choices. Use `disarm`, observations before and after, `force` costs and a `forced` response. For example, `"force":{"damage":2,"drain":1}` costs up to two HP and one resource point. Use a valid condition ID for illness or `treats` for a cure on careful success. A `shift` check lets a physical obstacle move. Use `blocked` and `trapped_dialogue` only for restricted access. For an ordinary lock use a Chest in [features](../../content/play/features/mine.json) and reference it from the family. An optional `inscription` makes a feature readable. BookPage already has key discovery behavior.

Use observations for visible features, success and failure for events, and `after` for what remains on a later visit. Name physical features before an action uses them. Add aliases for visible components. A hidden trigger gains its alias on detection. Check `actions <target>` before and after failure and after a change of circumstances.

Names and aliases allow 24 bytes. Provide one to twelve observations per applicable list, each up to 100 bytes after expansion. Check responses allow 96 bytes. Bind `{subject}` to a local member or, in a blocked observation, the actual obstruction. Accounts have no substitutions. The private seed, room and slot select wording independently of gameplay draws. Review every pairing for grammar and unintended spoilers. Validation cannot check the meaning of prose.

The [engine](../../crates/engine/src/adventure/world/actions.rs) owns eligibility, checks, consequences and retries. A genuinely new operation needs rules, projection, shared command handling and tests. Run `just test content` after editing.

Help from a handler’s linked subject can improve a move or rescue for the assigned objective and reopen that attempt. Ordinary kindness elsewhere grants no such retry. Only testimony linked to the incident can substantiate its evidence. Friendly contacts need an actual agreement to satisfy negotiation. Alarm pressure belongs to the generated incident. An explicit layout can use the same physical actions without inheriting those links.

## Patrols

Rotate among the least used level-eligible leads before applying the rank draw, adjacency preference and authored weights. Threat sets the elite chance and the budget scaled by the deployed company. The lead is guaranteed. Minions, standard enemies and elites cost 3, 5 and 10. Add one for Alarm, Mend or Cover and adjust by the level difference from the contract (minimum cost two). A Keeper reserves seven points, reduced to one from Deadly or with Banner. The remaining budget buys eligible allies from its own list. Elite escorts become eligible from Dire, or from Mythic when the lead is elite. Patrols compare legal combinations within `variety_slack` points (twice that at Dire and Mythic) of the best spend. Prefer avoiding the last lineup and frequently encountered combinations, comparing IDs including duplicates regardless of order. Spending, overlap and roles break ties. A repeated ally ID permits another copy. See [combat growth](mechanics.md#class-techniques).
