---
title: Enemies and encounters
---

A Goblin Scout can lead a group in the Warrens or answer another scout’s alarm. To define an enemy, start with this entry from [the warren list](https://github.com/sxmxc/termyra/blob/main/content/play/enemies/warren.json). The file wraps entries in an array.

```json
{
  "id": "scout", "name": "Goblin Scout",
  "hp": 4, "ac": 12, "dexterity": 13,
  "attack": 2, "damage": "d4-2", "weight": 3,
  "reactions": [{"when": "Outnumbered", "intent": "Alarm"}],
  "pattern": ["Attack", "Alarm", "Attack", "Attack"],
  "allies": ["cook", "scout"], "summon": "scout",
  "weak": "Nature", "resist": null,
  "levels": [1, 7], "role": "Scout",
  "rank": "Minion", "variant": "Armored", "hp_tenths": 5
}
```

## Design a patrol

1. Copy the entry with a fresh ID and name. Choose base health, armor class, Dexterity, attack bonus and damage dice. The scout is weak to Nature and has no resistance.
2. Set the ordered intentions in `pattern`. The scout normally attacks before sounding the alarm. When outnumbered it can call for help immediately. `allies` lists possible companions at placement and `summon` supplies the reinforcement. Check the level ranges of both.
3. Choose a role and rank. Rank affects the patrol budget. A possible variant such as Armored changes a particular encounter. Check the [patrol rules](/termyra/authoring/dungeon-master/#patrols) before setting a positive selection weight.
4. Add the ID to `inhabitants` in the [family](https://github.com/sxmxc/termyra/blob/main/content/play/families/warren.json) to allow it to lead, or include it in other enemies’ ally lists for support. For movement and rivalries put the lead in a [population](/termyra/authoring/dungeon-master/#inhabitants).
5. Check coverage across levels 1–20. With the scout’s range, test levels 1 and 7 and verify that level 8 excludes it from ordinary selection. Inspect the intention before and after an alarm and compare the result with the [enemy reference](/termyra/reference/enemies/scout/).

## Change an intention

Give an enemy one to eight entries in `pattern` including `Attack`, `Crush` or `Surface`. Reserve `Interrupted` for combat results. Optional `reactions` can replace an `Attack` once per foe. The first matching rule wins. A role such as Scout doesn’t grant a reaction on its own.

| `when` | Test when planning the attack |
| --- | --- |
| `Outnumbered` | The deployed company outnumbers living foes. |
| `AllyWounded` | Another living foe has half its HP or less. |
| `Vulnerable` | This foe has at most a third of its HP and no Armor effect. |

Include `Attack` in the pattern if using reactions. Use each condition once. Choose a replacement intent other than `Attack`, `Prepare` or `Interrupted`. Supply a `summon` only when `Alarm` or `Toll` occurs in the pattern or a reaction. Test both sides of the trigger by changing the company or the state of the fight.

## Tune difficulty

In [Director settings](https://github.com/sxmxc/termyra/blob/main/content/play/director.json), level offsets follow base board tiers. Rank costs follow Minion, Standard and Elite. The specialist surcharge applies once to enemies with Cover, Mend or Alarm. Set opening and alert armor, company threshold, wave size and health percentage here. Armored, Frenzied, Brace, Cover and Mend defaults also live here. In [enemy lists](https://github.com/sxmxc/termyra/tree/main/content/play/enemies/), use `"reach": "Any"` to bypass front screening or omit it for melee. An enemy with Mend may override `mend` in HP. Summons respect both ends of their natural range.

Keep six completion XP entries. In [Director settings](https://github.com/sxmxc/termyra/blob/main/content/play/director.json), give each threat a budget (5–30 in nondecreasing order) and elite percentage (0–100, zero below budget 10). Set variant chance in percent and companion contribution to 1–60. The [progression](https://github.com/sxmxc/termyra/blob/main/content/play/progression.json) difficulty intervals count levels above first.

Set these fields on the individual opponent.

| Field | Use |
| --- | --- |
| `hp_tenths` | Required, 1–60. Multiply by levels above first, divide by ten and round down for extra HP. |
| `company_divisor` | Optional, 50–200. Multiply adjusted HP by company percentage points above 100 and divide by this number for extra HP. |
| `escort_cost` | Optional pair of costs, each 1–30. Reserve the first cost below Deadly and the second at Deadly or above. Use ordered, non-elite escorts. |
| `reserve_wave` | Permit a reinforcement wave in eligible battles. Requires allies. |

## Conditions and hazards

In [field.json](https://github.com/sxmxc/termyra/blob/main/content/play/field.json), give each condition a unique nonzero numeric ID, name, description and signed attack adjustment. One persistent illness can be active at a time. A new exposure replaces it. Rest clears it. On a [physical obstruction or hazard](https://github.com/sxmxc/termyra/blob/main/content/play/entities/objects.json), `force` accepts independent `damage`, `drain` and `condition` fields. A hazard’s `treats` applies on successful disarmament. Set the skill, DC and outcomes on the relevant interaction.

After changing a pattern or adding an inhabitant, check [compatibility](/termyra/authoring/validation/). Even a new ID can change earlier seeded draws once it enters a pool.
