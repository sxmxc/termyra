---
title: Procedural contracts
---

The [Dungeon Master](/termyra/authoring/dungeon-master/) can put a crew behind an obstruction and leave traces of the accident. An employer decides which part of that situation merits payment. Use a procedural contract when the job can happen in several places. Use an [authored expedition](/termyra/authoring/expeditions/) when it depends on a particular route.

## Add an employer

Edit the affected group's `employers` in [sites](https://github.com/sxmxc/termyra/blob/main/content/play/sites/locations.json). The Director offers only work the resulting incident supports. A survey can support a rescue under an obstruction or an investigation with evidence. A property group can request recovery of a displaced shipment. Choose local keys from the group, or the cause’s trace for an investigation. Test each pairing against the actual reports and possible subjects.

<details data-pagefind-ignore>
<summary>Spoilers — A survey referral and its requirements</summary>

This existing entry in the survey group offers work only after outcome 1 of quest 12 and discovery 102. It adds six gold to the bounty. Rescue and investigation are alternatives for the Director to select from when composing an offer.

```json
{
  "source": 1,
  "request": "Harrowden mine office · Mara filed your freight run.",
  "when": {"all": [{"outcome": [12, 1]}, {"discovered": 102}]},
  "bonus": 6,
  "goals": [
    {"change": "Rescue", "targets": ["workers"]},
    {"change": "Investigate", "targets": ["trace"]}
  ]
}
```

When adding a similar employer, choose a fresh source ID. Reusing 1 would collide with this posting. Test with neither prerequisite, each alone and both together.

</details>

- Leave `source` absent for the ordinary draw. Its employer order and goals are pinned. To add independent work, use an unused positive source ID through 1024. Keep the same group and ID thereafter. The combined limit is 24 ordinary slots and independent postings, with at most 16 employers per group.
- Write a short public `request` (64 UTF-8 bytes) explaining the connection. Include the origin. Use `npc` to show an existing person’s name or identify the commissioning office in the request itself. The offer can come from elsewhere. It does not place the employer at the inn.
- On independent postings, use the [usual requirements](/termyra/authoring/quests/#requirements) in `when`. Use persistent knowledge for discoveries made in the field. The board checks eligibility at home. Omit `bonus` for base pay or add up to 80 gold to the completion bounty. Give 1–12 achievable goals.

To connect a posting to a promise, follow [Elian’s medicine request](/termyra/authoring/quests/). A fresh independent posting leaves earlier draws intact. Changing an existing source, site, goal, condition or payment affects [compatibility](/termyra/authoring/validation/).

## Configure the board

The required `board_tiers` list in [play/release.json](https://github.com/sxmxc/termyra/blob/main/content/play/release.json) creates one independent contract per entry in authored order. Use 1–24 entries to bound the wire projection. Each tier is an integer 0–3 controlling the existing guards, hazard and bounty rules. Repeated tiers are allowed.

The three inclusive sizes default to 5–8, 9–14 and 15–22. Tier and size are separate. A seeded rotation varies families and name selection. The board shows the midpoint of the authored size band. The keeper occupies a farthest reachable room. Optional gates and hidden passages lead to leaves. The key must be accessible before the lock.

## Prepare a family

[Families](https://github.com/sxmxc/termyra/tree/main/content/play/families/) provide unique names, entry and lair room IDs, ordinary templates, an objective verb, passage narration, weighted enemy references, one boss, hazards and ordered IDs from [features](https://github.com/sxmxc/termyra/tree/main/content/play/features/). Share an ID only for the same definition. Choose floor layout with `lower_floor` independently of accord wording. Supply Book, Lever, Gate, Chest, Shrine, Rubble and Clue definitions. Each uses an existing rule and accepts additional aliases. Keep names short enough for a 46-cell room panel.

Give each object a short first-sight `observation` (up to 86 bytes) and a closer `detail`. Keep both independent of the final placement. The [interaction guide](/termyra/authoring/dungeon-master/#define-what-players-can-interact-with) covers evidence and witnesses.

Each family’s exploration block specifies loop, gate and secret chances in percent, a key material, inclusive `cache_gold` bounds of 1–20 and one to four named traps. Each trap requires a save attribute and a consequence. Use `{"Damage": 2}` for HP, `{"Drain": 1}` for class points (both 1–6), `{"Condition": 1}` or `"Exhaustion"`.

A DC 10 save prevents that consequence. Passive notice, disarm and technique targets range from 5 to 30.

Clue techniques use Consecrate, Silence or Vent and must name a local trap in `neutralizes`. Rubble techniques use Interpret, Sneak or Brace to expose the cache safely. Author success and failure text and choose history, engineering, religion, arcana or stealth. Keep the physical alternative available. Reference an existing skill and keep trap names unique. Use `just test content invalid_family` to exercise validation.

An optional family `accord` supplies the keeper’s response. Provide an upper BookPage and lower Shrine with clear clues. The generator selects reachable sites independently, including a separate upper Clue for relief. Write an accord that works with either testimony or a writ and avoids repeating the rescue. The server adds the outcome of attempted aid. Match aliases and instructions to executable verbs and keep purely decorative details clear.

Optional family `relief` places the Clue at the entrance. Give its `group` a short label (up to 18 bytes) and set `bonus` to 1–50 XP. Success on the clue technique qualifies the company for that bonus and a remembered favor at successful settlement. See [Glass Garden](https://github.com/sxmxc/termyra/blob/main/content/play/families/glasshouse.json). Keep each family ID stable across releases.

## Test the posting

Run `cargo test --locked -p termyra-content --test sources independent_employers_share_a_survey_without_changing_prior_offers` to check how the loader and board handle an additional source. For your new posting, exercise every eligible pairing in a disposable realm and check what the employer can actually know.
