---
title: Quests and campaigns
---

A quest records a promise and its outcome. A campaign groups quests into chapters. An expedition supplies a place to carry out the work. The same promise can start in a conversation and finish on a generated expedition. A visit to that dungeon family without the quest carries no delivery obligation.

## Connect a conversation to a contract

Follow Elian’s request for medicine across three files. The excerpts below show the link from the quest to the reply and the Adventure Board.

<details data-pagefind-ignore>
<summary>Spoilers — Elian’s supply request and its requirements</summary>

1. Define the promise in [quests/roads.json](https://github.com/sxmxc/termyra/blob/main/content/play/quests/roads.json). This entry requires a resolution of quest 12. Outcome 1 belongs to quest 31.

```json
{
  "id": 31,
  "title": "Take Elian’s contract for medicine on the Adventure Board.",
  "when": {"all": [{"resolved": 12}]},
  "outcomes": [
    {"id": 1, "text": "I brought Elian medicine for the ward. She packed it between the sheets."}
  ]
}
```

2. In [Elian’s dialogue](https://github.com/sxmxc/termyra/blob/main/content/play/dialogue/elian.yaml), accept the quest on the answer that commits the player. Declining leaves it unaccepted. This excerpt is one option under `stores`.

```yaml
- id: need
  say: Yes. Put the particulars on the board.
  then:
    - accept: 31
  go: need
```

3. Add a [request](https://github.com/sxmxc/termyra/blob/main/content/play/requests/locations.json) for the `drugs` site. That site calls the medicine `shipment`. The board can offer this independent source while the quest is active. NPC 10 is Elian. The bonus adds six gold to the bounty.

```json
{
  "id": "sella",
  "sites": ["drugs"],
  "source": 5,
  "request": "Harrowden · These medicines are for Sella’s beds.",
  "bonus": 6,
  "when": {"all": [{"active": 31}]},
  "npc": 10,
  "finish": [31, 1],
  "task": "Bring Sella the medicine.",
  "ending": "The bottle goes straight to Sella’s ward.",
  "skill": "medicine",
  "all": [{"Collected": "shipment"}]
}
```

4. Test acceptance, withdrawal and successful extraction separately. Only success records `[31, 1]`. Elian’s [People entry](https://github.com/sxmxc/termyra/blob/main/content/play/npcs/elian.json) references that exact outcome, so the player can read the result later.

</details>

## Group quests into chapters

A standalone quest needs no chapter. For related work, give a [campaign](https://github.com/sxmxc/termyra/blob/main/content/play/campaigns/roads.json) a title, ordered chapters and the IDs of their quests. A quest belongs to at most one chapter. Both campaign and quest requirements apply to acceptance. Chapter order alone cannot force completion of an earlier task.

A quest moves from unknown to active to a single outcome. Give it a title of up to 160 bytes and 1–16 distinct local outcome IDs. Use outcomes of final quests for endings. A campaign can have up to 32 chapters. The catalogue supports 16 campaigns, 64 quests, 512 decision keys and 64 discoveries.

Check **Journal → Active** at the inn between chapters. For a campaign already underway the realm can point to an available expedition or a contact with an eligible `accept` or `finish` option in the opening exchange. Reading a lead neither visits the contact nor accepts work. Test both sides of the handoff after rejoining. Keep later revelations behind their own requirements.

## Requirements

Outside YAML, a `when` object takes optional `all`, `any` and `none` arrays, up to 24 facts total. Require every fact in `all`, at least one in `any` if that list is nonempty, and no fact in `none`. Write one key per fact. For example, `{"all":[{"level":3}],"any":[{"class":"bard"},{"trained":"investigation"}],"none":[{"decided":"printer_helped"}]}`.

| Key | Value |
| --- | --- |
| class, race, background, trait, path | Existing founder class, race, background, selected trait or specialization key |
| level, trained, member_class, companion_class | Minimum level 1–20, trained skill ID, hired or deployed companion class ID |
| home, adventure | Boolean (false means in the field) or current explicit adventure ID |
| visited, cleared | Current expedition room ID, visited or visited with no enemy remaining |
| examined, read, moved, disabled | Placed entity ID or, for examination and reading, feature ID. Test examination, reading, cleared obstruction or neutralized danger in this expedition |
| item, possession | Founder’s carried good ID or unique placement number, including equipped items. Storage, loans and loose items do not qualify |
| met, discovered, decided, completed | Person, discovery, decision or settled adventure ID respectively |
| active, resolved, outcome | Quest ID for an open quest, quest ID for any recorded ending, or pair `[quest,outcome]` for one ending |

Use `undiscovered` with an existing discovery ID to test whether the character has yet to learn a fact.

Declare a decision where the action occurs, with `decide` in dialogue or a field action ID. An adventure can also record `completed` and `returned` decisions. Check the key with `decided`. Put a discovery with a globally unique positive ID and text in its owning quest or adventure. Dialogue, arrival or recovery can record it before quest acceptance. If knowledge alone matters, check `discovered`.

## Dialogue operations

List up to eight ordered effects as single-key objects. Use `accept` with a quest ID, `finish` with a quest and outcome pair, `discover` with a discovery ID or `decide` with a stable key. A single choice can update a given quest once. Use separate choices for acceptance and completion.

Payment and exchanges require a tavern contact. If they can appear in the field too, require `home` in the option’s `when`. `gold` and `xp` grant positive amounts up to 65535 to the founder. `take` and `give` use one ordinary non-tonic good by ID. Take requires an unworn, unrolled, secured, non-favorite item from the pack. Put it before give to free capacity. A failed exchange leaves the whole choice unchanged.

Test both orders of related acceptances, a failed check and an interrupted exchange. Validation catches direct contradictions and cycles, but it cannot prove that a player can reach every ending. See [creating an NPC](/termyra/authoring/dialogue/) and [designing a procedural contract](/termyra/authoring/contracts/).
