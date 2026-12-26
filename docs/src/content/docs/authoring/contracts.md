---
title: Dungeon families and optional quests
---

Add a [family](#prepare-a-family) when you need a new destination. To offer work at an existing destination, look for circumstances the [Dungeon Master](/termyra/authoring/dungeon-master/) can already produce. Use an [authored expedition](/termyra/authoring/expeditions/) when the geography or staging matters to the story.

## Write a request

Give the [request](https://github.com/sxmxc/termyra/tree/main/content/play/requests) a stable `id`, a public `request`, a precise `task` and an `ending` that makes sense after any successful approach. Its `skill` can influence equipment rewards. Each actual check uses the skill of the interaction.

Use `sites` to name alternative sites where the request makes sense. The site or its dependencies must supply every member the request mentions. Omit `sites` for work that depends only on geography or opponents. An optional `families` list narrows eligibility.

List facts that must all hold in `all`. A nonempty `any` list also requires at least one of its facts. For example, Termyra’s `payday` request needs contact with the crew and either their papers or an open way out.

```json
{
  "all": [{"Contacted": "workers"}],
  "any": [{"Collected": "shipment"}, {"Accessible": "workers"}]
}
```

| Condition | What to supply |
| --- | --- |
| `Collected`, `Accessible`, `Examined`, `Disabled`, `Friendly`, `Helped`, `Learned`, `Read`, `Contacted` | The placement key. Check that every possible entity can meet the condition. Examining a clue and establishing what it means are separate facts. |
| `Defeated`, `Peace` | The featured group’s lead. A peaceful resolution needs a matching family parley. A rival’s victory gives no credit. |
| `"Cleared"` | No argument. The company must defeat all ordinary patrols on a visit that has them. |
| `Survey` | Maximum number of unvisited rooms allowed when the company returns to the entrance, from zero to three. |

Plan for failed checks. For example, a witness can make an investigation reliable or the client can accept the physical evidence instead. Keep the brief true for every draw, even when the company finds its target before meeting anyone.

For a separate posting, choose an unused `source` from 1 to 1024. Only independent postings can use [campaign requirements](/termyra/authoring/quests/#requirements) in `when`, a `bonus` of up to 80 gold, an `npc` as the named client or a `finish` outcome. See [Elian’s medicine request](/termyra/authoring/quests/) for a complete example. Test with and without the prerequisites. Keep issued terms stable across [catalogue updates](/termyra/authoring/validation/).

## Configure the board

The required `board_tiers` list in [play/release.json](https://github.com/sxmxc/termyra/blob/main/content/play/release.json) provides one opportunity per entry in authored order. Direct visits are available separately. Use at least one tier and keep tiers and independent postings within 24 entries combined. Each tier is an integer 0–3 controlling the existing guards, hazard and bounty rules. Repeated tiers are allowed.

Give `sizes` one or more inclusive room ranges within 5–22. Termyra uses 5–8, 9–14 and 15–22. Tier and size are separate. Posted jobs rotate through families and names. For a direct visit each family draws its own name, size band and base threat (0–3) independently of the postings. Both kinds of visit raise a base threat of 2 or higher by one at level 10 and again at 15. Threat above 3 requires at least 15 rooms. The board shows the midpoint of the authored size band. A guardian can occupy a farthest reachable room. Optional gates and hidden passages can protect side rooms. The key must be accessible before the lock.

## Prepare a family

[Families](https://github.com/sxmxc/termyra/tree/main/content/play/families/) provide unique names, an entry, ordinary room templates, passage narration, weighted enemy references, optional hazards and ordered IDs from [features](https://github.com/sxmxc/termyra/tree/main/content/play/features/). Share an ID only for the same definition. Choose floor layout with `lower_floor` independently of parley. If you use gates or secret routes, supply a Chest or Rubble. Secret routes need a Lever. Gates need a `Gate` and either a `Book` or an unlocked `Chest` to hold the key. An optional `boss` names an enemy outside the ordinary lead pool. An optional `lair` names a distinct room. For ordinary patrols keep a Minion or Standard lead available at every level from 1 to 20. Keep names short enough for a 46-cell room panel.

Give each object a short first-sight `observation` (up to 86 bytes) and a closer `detail`. Keep both independent of the final placement. The [interaction guide](/termyra/authoring/dungeon-master/#define-what-players-can-interact-with) covers evidence and witnesses.

Each family’s exploration block specifies loop, gate and secret chances in percent, a key label, inclusive `cache_gold` bounds of 1–20 and up to four traps. Each trap needs a stable `id`, a unique display name, a save attribute and a consequence. Use `{"Damage": 2}` for HP, `{"Drain": 1}` for class points (both 1–6), `{"Condition": 1}` or `"Exhaustion"`.

The game supplies the actual key label when describing a lock. Keep key names out of reusable gate details.

A DC 10 save prevents that consequence. Passive notice, disarm and technique targets range from 5 to 30.

Give a Clue a `technique` with a known skill, DC, verb and success and failure text. Supported verbs include `sound`, `consecrate`, `silence`, `vent`, `interpret`, `sneak` and `brace`. Set `neutralizes` inside the technique to a family trap ID to remove that hazard here and one open passage away. Alternatively, set `noise` (1–2 passages) or `reveal` (true) on the feature itself for a signal or a look through open passages into adjacent rooms. A successful lookout reports nearby groups after movement, including an explicit result when none are present. See the [mine features](https://github.com/sxmxc/termyra/blob/main/content/play/features/mine.json). A Rubble technique offers another way to expose a cache and cannot neutralize a named hazard. Use `just test content invalid_family` to exercise validation.

For `parley`, identify the group by `lead`, name the meeting feature in `place` and list features that can earn support in `accepts`. Use an empty list for open talks. Otherwise include a `Book` or `Chest` among up to three accepted features so a failed check leaves another way to earn support. Give a `hint`, a `ready` message and a `result`. In the [Archive](https://github.com/sxmxc/termyra/blob/main/content/play/families/archive.json), a writ and a bell offer different ways to earn a hearing. The company can negotiate when it reaches the altar outside combat with the group still present.

Optional family `relief` names its exact Clue in `feature`. Only success on that instance can grant aid. Give its `group` a short label (up to 18 bytes) and set `bonus` to 1–50 XP. Success on the clue technique qualifies the company for that bonus and a remembered favor on quest completion and extraction. Independent exploration can still benefit from hazard relief. See [Glass Garden](https://github.com/sxmxc/termyra/blob/main/content/play/families/glasshouse.json). Keep each family ID stable across releases.

## Test the posting

Run `cargo test --locked -p termyra-content --test sources independent_requests_share_a_site_without_changing_prior_offers` to check how the loader and board handle an additional source. For your new posting, exercise every eligible pairing in a disposable realm and check what the employer can actually know.
