# Authoring adventures

These examples include hidden circumstances. For player controls see [exploration](../playing.md#field-interactions). The realm loads a validated [play book](../../crates/content/src/play.rs). Follow [play compatibility](../../content/README.md#play-compatibility) when changing an existing catalogue.

## Build an incident

Start with a physical situation in [accidents](../../content/play/incidents/accidents.json) or [trade](../../content/play/incidents/trade.json). Use stable IDs and lists of compatible choices. Every combination in a pool must make sense in **every** listed family. Add a new array file in the same directory or extend an existing one.

1. Choose a short noun phrase for `title`, including the article, and a relevant equipment `skill`. Choose families where the people, objects and activity belong. A collapsed support works in a mine or a vaulted archive.
2. Add the circumstances independently of payment. For example, `"captives":["crew"], "barriers":["grille","beam"]` puts a crew behind one obstacle. Add `"cargo":["dispatch"], "custody":["Loose","Locked",{"Held":"porter"},{"Blocked":"grille"}]` for a separate recoverable item. Locked uses the local chest and key. Never require an item from behind its own lock.
3. For an investigation, bind an observation to its witness and a conclusion to its evidence. One entry from the collapse pool is `{"evidence":"strut","witness":"foreman","conclusion":"Someone sawed through a support before the roof fell.","weight":2}`. The other entry has weight one. Keep the witness's account true for that entry, even if encountered after proof.
4. Give employers only public information. For example, `{"request":"The survey office lost contact when the roof fell.","goals":["Rescue","Recover","Investigate"]}`. Another employer can request a different subset. Each goal requires its corresponding component. Negotiate requires a dispute with two distinct participants, a readable document and proposed terms. Prevent and Contain require a local danger. Explore uses the family's Keeper terms and needs another option for referrals.
5. Add optional relationships such as `{"speaker":"courier","frightened":["mule","mare"]}` in `assistance`. The speaker and selected subject appear together. The subject can be helped before anyone asks.

The [Director](../../crates/engine/src/adventure/world/compose.rs) draws cause, possessions, barriers, danger and help before choosing an employer and goal. It prefers incidents outside recent departures, then goals missing on the board. The offer pins its seed, incident and goal. The private plan can be reconstructed without storing a second copy of the world. Placement uses open routes before the Keeper, favors less crowded rooms and keeps related entities together. Check optional rates, placement, memory and referral chance in [director.json](../../content/play/director.json). The default optional danger and assistance rates are 80% and 75%.

## Define what players can interact with

[People](../../content/play/entities/people.json), [objects](../../content/play/entities/objects.json) and [evidence](../../content/play/entities/evidence.json) share an entity format. These are complete example entries from the disposable authoring test.

```json
[
  {"id":"reeve","name":"reeve","property":"Speaker","aliases":[],
   "observation":["A reeve holds a lead."],"after":["The reeve ties a loose knot."],
   "dialogue":["Can you help my {subject}?"],"reply":["My thanks. The {subject} is quiet again."]},
  {"id":"foal","name":"foal","property":"Frightened","aliases":[],
   "observation":["A foal shies."],"after":["The foal nuzzles your hand."],
   "test":{"skill":"animal_handling","dc":9,"success":"The foal settles.","failure":"The foal bolts away."}},
  {"id":"parcel","name":"parcel","property":"Portable","aliases":[],
   "observation":["A wax seal closes the parcel."]},
  {"id":"schedule","name":"loading order","property":"Readable","aliases":[],
   "observation":["An order bears two seals."],"reading":"Millers load before noon. Weavers load after noon."}
]
```

Use the reeve and foal as assistance, the parcel as cargo and the schedule as the loading dispute's document. To add an environmental feature, copy the alarm wire in objects, change its ID and text, then include that ID in `dangers`. A Hazard needs a test, an observation before and after, force costs and a `forced` line. For example, `"force":{"damage":2,"drain":1}` costs up to two HP and one class point. Use a defined condition ID for illness and `treats` for a cure on careful success. To add a conventional locked container, add a Chest to [family objects](../../content/play/families/mine.json). An optional `inscription` makes an ordinary feature readable. BookPage already has key discovery behavior.

Use one to twelve complete variants per applicable list. Names and aliases take up to 24 bytes, observations and dialogue up to 100 after expansion, check responses up to 96. Only `{subject}` is supported, for a handler's animal or a captive's barrier. Ordinary witnesses have no subject. Write restrained actors' initial lines for the obstruction in place and replies for freedom. Keep unknown evidence out of public text. A private seed, room and slot select wording. Changing the number of lines leaves gameplay draws untouched.

The [engine](../../crates/engine/src/adventure/world/actions.rs) owns eligibility, checks, consequences and retries. Define new instances in JSON. A genuinely new operation needs engine rules, projection, shared command handling and tests. Run `just test content`. The [temporary content tests](../../crates/content/tests/sources.rs) exercise these extensions through the production loader and engine. Review all possible pairings for plausibility, grammar and unintended spoilers. Structural validation cannot check the meaning of prose.

## Patrols

A separate seeded draw per room picks a weighted, level-eligible inhabitant. Threat sets the elite chance and the budget scaled by the deployed company. The lead is guaranteed. Minions, standard enemies and elites cost 3, 5 and 10. Add one for Alarm, Mend or Cover and adjust by the level difference from the contract (minimum cost two). A Keeper reserves seven points, reduced to one from Deadly or with Banner. The remaining budget buys eligible allies from its own list. An affordable elite escort takes priority from Dire, or from Mythic when the lead is elite. Other choices favor variety across successive patrols and roles within the group. A repeated ally ID permits another copy. See [combat growth](mechanics.md#class-techniques).
