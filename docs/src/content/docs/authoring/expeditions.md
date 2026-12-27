---
title: Creating an adventure with an authored layout
---

Use an authored expedition for a place whose geography matters to the story. The Broken Culvert always begins on the coach road. For a [generated destination](/termyra/authoring/contracts/#prepare-a-family), the Dungeon Master chooses a layout. Both use the same commands for walking, fighting and leaving.

## Plan the route

1. Open [adventures/relief.json](https://github.com/sxmxc/termyra/blob/main/content/play/adventures/relief.json) and trace adventure 101. Start a new entry with a fresh ID, a name, a briefing in `description` and a concrete `objective`. Choose a recommended level (1–20), threat (0–5) and bounty (0–65535 gold). The catalogue allows 48 adventures.
2. Choose the entrance and a different `destination`. On paper, draw the smallest route between them. Place optional paths and shortcuts after the main route works.
3. Add the rooms and connections. Check that the player can reach the destination along the intended paths.

<details data-pagefind-ignore>
<summary>Spoilers — The Broken Culvert layout</summary>

This excerpt from the culvert lists every connection. From the outfall there are two ways to reach the crawl. Check both against the room access conditions.

```json
{
  "destination": "outfall",
  "connections": [
    ["road", "outfall"], ["outfall", "nest"], ["outfall", "drain"],
    ["nest", "crawl"], ["drain", "crawl"], ["crawl", "ledge"],
    ["nest", "boards"], ["ledge", "boards"]
  ]
}
```

</details>

Supply 2–22 rooms with unique string IDs, names (48), descriptions (8192 UTF-8 bytes) and unique `at` pairs of signed grid coordinates within ±21. East and south increase x and y. The entrance and withdrawal point at [0,0] cannot be the destination or hold an enemy or discovery. Supply up to 44 undirected pairs of room IDs joining adjacent cardinal neighbors, once per link. Connect every room to the entrance.

A room may set an enemy ID, ground item ID, gold, a discovery ID, and up to 12 people by ID. Combine up to eight world `entities` and feature `objects`. Place each independent entity only once. Linked evidence, witness accounts and subject substitutions require procedural construction. For objects select the adventure’s `features` family and give each object a `feature` ID from its [freestanding features](/termyra/authoring/contracts/#choose-capabilities). For a cache, optional `hazard` uses a stable trap ID from that family and `gold` allows 0–255. Omit the family for layouts without these objects.

## Make the objective achievable

Room `access` filters incoming walks. Keep the entrance open and test both directions after each change. A `victory` key on a guarded room remembers a defeated group on subsequent departures. Each entry in `work` shares the eight placement slots with objects and entities. Give it a unique decision `id`, target `name`, supported `verb`, examination `hint`, `result` and optional `when`. Success records the ID and applies any gold `cost` and `reward` once.

For a `check`, supply `skill`, `dc` (5–30), separate `failed` decision and `failure` message. Offer a reachable alternative. Test every route with commands because a connected layout alone cannot prove conditional access.

Use `when` for listing and departure. A visited, cleared destination ordinarily suffices for completion. Add `requires` with [quest conditions](/termyra/authoring/quests/#requirements) when the player must do more. Every room and entity in a local condition must exist in this layout.

<details data-pagefind-ignore>
<summary>Spoilers — Alternative objectives at the culvert</summary>

The ledge has two work actions. Each excludes the other with `none`. In this excerpt, either decision qualifies the company for settlement back at the outfall.

```json
{
  "assignment": 1101,
  "requires": {"any": [{"decided": "plank"}, {"decided": "arch"}]}
}
```

The corresponding `endings` select outcome 1 for `plank` and 2 for `arch`. Test both routes, then withdraw before the choice and again after it. A saved decision can affect the next departure even when the quest remains open.

</details>

## Settle the expedition

An optional `assignment` accepts a quest on departure. Match its `endings` to mutually exclusive requirements, each with a quest, outcome and text. For work promised in conversation require that quest active instead. Only extraction at a qualifying destination settles it. Set `bonus_xp` up to 300 for the completed expedition. A concluding expedition can supply conditional `return_lines` with an unconditional final passage.

Safe completion pays the bounty and normal threat-based completion XP and retires the listing. Optional `completed` and `returned` name decision IDs for completion and safe extraction respectively. A voluntary withdrawal can record return alone. Room discoveries and conversation decisions can survive loss. Check current custody separately.

The home location and authored rooms may provide `descriptions` in addition to the default description. An authored expedition may provide `unfinished` for withdrawal, abandonment or defeat. Each list has up to twelve editorial passages with `when` requirements and `text`. The first match replaces the default description or adds a line to the unfinished receipt. Keep tavern text within 120 bytes, rooms within 8192 and unfinished lines within 1024. These conditions only select prose. Access, work and rewards retain their own gates. Match directions to open exits and name the verb and target that actually perform the work. Revisit the room after a decision to check the changed description from each approach.

## Track a particular item

The [Crossing test fixture](https://github.com/sxmxc/termyra/tree/main/crates/content/tests/fixtures/crossing/) uses these fields to require both a decision and custody of a particular item.

```json
{"destination":"pier","requires":{"all":[{"decided":"rope_confirmed"},{"possession":555}]}}
```

In the alternative test, place `"entities":["deed"]` at the pier and replace the requirements with `{"any":[{"read":"deed"},{"decided":"rope_confirmed"}]}`. Either approach qualifies. Examination alone does not establish reading. Room and entity tests in objectives must refer to this layout.

For a unique item without `usage`, use `"item":"dirk","unique":555,"recovered":511` on the room. Use a positive unique ID across all room placements. The optional discovery records pickup even if the item is lost. Ordinary items can recur. A unique stack cannot merge or be sold. The realm skips placement while the company retains it, including storage and reserve equipment. Losing it before completion allows recovery on another attempt.

For a handoff after completion, require `completed_550` in the option’s `when` and use `then: [{deliver: 555}]` to take that exact secured, unworn, unprotected item. Ordinary `take` excludes unique items. Once the source is complete, the company cannot drop that unique item while an unused delivery references it. This includes handoffs whose other conditions are still hidden or temporarily false. Storage, loans and the authored delivery remain available. Avoid mutually exclusive delivery branches that leave an unused handoff forever.

Check [validation and compatibility](/termyra/authoring/validation/) before changing a released layout. Test every conditional route, including interrupted visits and a second attempt after losing the item.
