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
| `Defeated`, `Peace` | A lead ID present on the visit. If several groups share it, the one with the lowest home room index counts, even after movement. Peace needs a matching family parley. A rival’s victory gives no credit. |
| `DefeatedAll` | A nonempty list of lead IDs. At least one matching group must be present. The company must defeat every matching group. |
| `Survey` | Maximum number of unvisited rooms allowed when the company returns to the entrance, from zero to three. |

Check the route that actually satisfies the terms. The company earns the extra prize once, when an independent route qualifies. The bounty is due at extraction. Successfully forcing a required obstruction, lock or hazard can cost the extra prize and bonus gold. A failed attempt followed by using the key preserves both. So does meeting an independent alternative later. Contact and examination can work through a barrier. For `payday`, test extraction after retrieving the papers and speaking to the crew, then repeat with a forced rescue after completion. The rescue can still cost HP without losing referral eligibility.

Plan for failed checks. For example, a witness can make an investigation reliable or the client can accept the physical evidence instead. Keep the brief true for every draw, even when the company finds its target before meeting anyone.

For a separate posting, choose an unused `source` from 1 to 1024. Only independent postings can use [campaign requirements](/termyra/authoring/quests/#requirements) in `when`, a `bonus` of up to 80 gold, an `npc` as the named client or a `finish` outcome. See [Elian’s medicine request](/termyra/authoring/quests/) for a complete example. Test with and without the prerequisites. Keep issued terms stable across [catalogue updates](/termyra/authoring/validation/).

## Configure the board

The required `board_tiers` list in [play/release.json](https://github.com/sxmxc/termyra/blob/main/content/play/release.json) provides one opportunity per entry in authored order. Direct visits are available separately. Use at least one tier and keep tiers and independent postings within 24 entries combined. Each tier is an integer 0–3 controlling the existing guards, hazard and bounty rules. Repeated tiers are allowed.

Give `sizes` one or more inclusive room ranges within 5–22. Termyra uses 5–8, 9–14 and 15–22. Tier and size are separate. Posted jobs rotate through families and names. For a direct visit each family draws its own name, size band and base threat (0–3) independently of the postings. Both kinds of visit raise a base threat of 2 or higher by one at level 10 and again at 15. Threat above 3 requires at least 15 rooms. The board shows the midpoint of the authored size band. Optional gates and hidden passages can protect side rooms. The key must be accessible before the lock.

A posting can combine two local requests if the generated sites already support both. The first has only mandatory terms. The second requires a different combination of actions and can offer alternatives. Together they may name at most four conditions, all on placement keys, with no key shared between requests. Campaign postings, combat and surveys stay separate. The combined bounty adds half the base amount, rounded down.

## Prepare a family

[Families](https://github.com/sxmxc/termyra/tree/main/content/play/families/) provide names, an entrance, other room templates, optional inhabitants, hazards and ordered IDs from [features](https://github.com/sxmxc/termyra/tree/main/content/play/features/). Use `lower_floor` for a second floor. If you include inhabitants, keep a Minion or Standard lead available at every level from 1 to 20. Keep names short enough for a 46-cell room panel.

Give each object a first-sight `observation` (up to 86 bytes) and a closer `detail`. Keep both independent of the final placement. The [interaction guide](/termyra/authoring/dungeon-master/#define-what-players-can-interact-with) covers evidence and witnesses.

### Choose capabilities

| To let the player… | Supply |
| --- | --- |
| Read a feature | An `inscription`. A readable object can also serve another purpose. |
| Expose contents | `"cache": "open"` or `"cache": "move"`. Enable `gold` for a gold draw. Enable `salvage` on a cache or technique for a chance at equipment. |
| Reach a hidden passage | A positive `secret` chance, passage narration and a feature with `"passage": "Hidden"`. |
| Unlock a passage | A positive `gate` chance, a feature with `"passage": "Locked"` and a separate `key_source`. The key can be loose or in an openable cache. Give the family a key label. |
| Try a skill | A `technique` on a freestanding feature. A movable cache can offer a technique as another way to expose its contents. |

Set `can_free` on an entity to offer Free when a movable obstacle blocks it. The optional `blocked` text describes that situation. Free uses the obstacle’s check and support.

A freestanding feature has neither a passage nor a loose key. Set `loops`, `gate` and `secret` chances in percent in `exploration`. When drawing gold, set inclusive `cache_gold` bounds within 1–20. These apply to site containers too. Set `stock_inhabited` to true to put 1–5 gold in rooms with a group more than one step from the entrance. With a nonempty `stock` list in [family treasure](https://github.com/sxmxc/termyra/blob/main/content/play/treasures/families.json), each occupied room holding gold has a 50% chance to receive one of those goods. The default leaves those floors bare. Each of up to four traps needs a stable `id`, a unique display name, a save attribute and a consequence. Use `{"Damage": 2}` for HP, `{"Drain": 1}` for class points (both 1–6), `{"Condition": 1}` or `"Exhaustion"`. A DC 10 save prevents the consequence. Passive notice, disarm and technique targets range from 5 to 30.

For a technique, supply a `verb` and a `check` containing `skill`, `dc`, `success` and `failure`. A `cost` in class points applies even on failure. Use `healing` to restore HP, `treats` for a condition or `neutralizes` for a trap ID here and one open passage away. On the feature itself, `noise` carries a signal one or two passages and `reveal` reports nearby groups through open passages after movement. See [the mine](https://github.com/sxmxc/termyra/blob/main/content/play/features/mine.json) for prayer, bracing a beam, ventilation, a signal and a lookout.

### Offer a peaceful approach

For `parley`, identify the group by `lead` and the meeting feature by `place`. Give a `hint`, a `ready` message and a `result`. Use `"accepts": []` for open talks. Otherwise list up to three different freestanding features apart from the meeting place, each paired with the action that earns support. In the [Archive](https://github.com/sxmxc/termyra/blob/main/content/play/families/archive.json) either of these works.

```json
{"accepts": [["debt_writ", "read"], ["ferry_bell", "consecrate"]]}
```

Include a `read` or `open` option so a failed check leaves a way forward. Techniques used here must be free and provide no healing or treatment. The company can negotiate at the meeting place outside combat while the group is still present.

For optional family `relief`, name a feature with a technique and no cache. Give its `group` a short label (up to 18 bytes) and set `bonus` to 1–50 XP. Success on that feature’s technique qualifies the company for the bonus and a remembered favor on quest completion and extraction. Independent exploration can still benefit from hazard relief. See [Glass Garden](https://github.com/sxmxc/termyra/blob/main/content/play/families/glasshouse.json).

## Test the posting

Run `cargo test --locked -p termyra-content --test sources independent_requests_share_a_site_without_changing_prior_offers` to check how the loader and board handle an additional source. For your new posting, exercise every eligible pairing in a disposable realm and check what the employer can actually know.
