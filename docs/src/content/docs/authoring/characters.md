---
title: Characters and progression
---

Try tracing a Warrior from the creation screen to their first fight. [The class](https://github.com/sxmxc/termyra/blob/main/content/classes/warrior/class.json) supplies training and a recommended build. [Equipment packages](https://github.com/sxmxc/termyra/blob/main/content/equipment/packages/warrior.json) list the grants. The matching `warrior` record in [disciplines](https://github.com/sxmxc/termyra/blob/main/content/play/disciplines/starting.json) supplies Rage and Sundering Chop. A sentence in the class description cannot grant either.

## Build a starting character

**Race**. Copy [Elf](https://github.com/sxmxc/termyra/blob/main/content/races/elf.json), change `id`, `display_name`, `description` and `lore`. Reference a [pool](https://github.com/sxmxc/termyra/blob/main/content/names/elf.json) by ID, or add a file in names. Choose `trained_skills` and set `additional_trained_skill_choices` to zero or one as in [Human](https://github.com/sxmxc/termyra/blob/main/content/races/human.json). Keep `pending_capabilities` consistent with field effects. A race imposes no attribute requirements.

**Class**. Copy the [Warrior directory](https://github.com/sxmxc/termyra/tree/main/content/classes/warrior/). Edit [class.json](https://github.com/sxmxc/termyra/blob/main/content/classes/warrior/class.json), with fixed training, options for one pick, equipment proficiencies, packages, default background and a 27-point preset. Use all six named purchased scores, 8–15 each, with distinct `plus_two` and `plus_one` keys. Give the class unique [specializations](https://github.com/sxmxc/termyra/blob/main/content/classes/warrior/specializations.json). Each entry supplies an ID and label. Match their order to the paths in progression. The current classes each offer three paths.

**Background**. Copy [Gravekeeper](https://github.com/sxmxc/termyra/blob/main/content/backgrounds/gravekeeper.json). Set two different trained skills and unrestricted starting possessions. Record starting knowledge, personal lore, an adventure hook and the pending capability separately.

**Trait**. Copy [Restless](https://github.com/sxmxc/termyra/blob/main/content/traits/starting/restless.json). Describe both sides of the trade-off in pending fields. List incompatible starting trait IDs in conflicts. Either direction blocks the pair. Mutual conflicts are valid. Self conflicts are invalid. A build accepts zero to two distinct traits.

**Skill**. Define a [skill](https://github.com/sxmxc/termyra/blob/main/content/skills/core.json) with an attribute and unique positive `recommendation_order`. Lower numbers come first for open picks. Equipment proficiencies are separate from skill ranks. The play loader fixes the skill count, so extending the list also requires implementation work.

For creation fields with short labels and descriptions, use trimmed text without control characters and stay within 200 UTF-8 bytes. Each name list takes 1–128 distinct entries. Check every given name and surname combination against the naming rules. Players can enter their own names when suggestions run out.

Each race supplies an `opening` about upbringing. The background describes leaving work and the class describes arrival at the Tin Bell. Read different combinations aloud. Keep the whole introduction near 150–250 words. Prose is editorial and rebuilt for the Journal. It does not enter the creation or play digest.

## Check training and field effects

Termyra resolves fixed skills from race, class and background in that order. A repeated grant earns an alternative pick for that source. Resolve the class option first, then overlap replacements, then additional racial choices. If all class options are taken the pick opens to remaining skills. Both creation modes use the same point buy, bonuses, training, restrictions and item grants. The realm persists a distinct instance for each grant at confirmation.

In [field.json](https://github.com/sxmxc/termyra/blob/main/content/play/field.json) pair each standard field action with its skill in `checks`. Entity actions and feature techniques specify their own checks. Set `training_bonus` for race and background skill lists. Overlap counts once. A trait accepts signed skill adjustments, initiative, capacity and an optional travel pair of rooms visited and skill modifier. The luck flag enables the existing reroll. Keep displayed creation text consistent with the mechanic. Validation derives skill attributes and copies the current trade-off text into the play catalogue for inspection.

Test the recommended build and a custom one that doubles up on a skill. Warrior and Soldier provide a useful overlap. Check the available alternatives, starting scores and whether each granted item can be equipped.

[Recruitment](https://github.com/sxmxc/termyra/blob/main/content/play/recruitment.json) draws one candidate per nonempty group. Include each eligible base class at most once. Omit the file or use an empty `groups` list for no candidates. The loader validates each recommended build against creation definitions and pins possible names and equipment with gameplay content. The fee is in gold. Personality labels are narrative.

## Plan later training

[Disciplines](https://github.com/sxmxc/termyra/blob/main/content/play/disciplines/starting.json) reference class IDs and supply hit dice, two saves, resource limits, costs, ability dice, attack attribute and flat healing. Put the signature first in `skills` with `id` 0. It must be available immediately, cost class points and deal damage to one target as a main action. Also include a free starting main attack against one target.

The installed classes have three starting techniques, two class unlocks at 3 and 11 and two actions per specialization. Give each path a technique at each of the first two path levels (currently 5 and 10). Count shared techniques and the selected path together, up to 13. A path action requires a rider from the shared vocabulary. Give each additional skill a stable numeric ID, name, aim, cost, quick flag and effect. Damaging skills also need dice and an element.

In [progression](https://github.com/sxmxc/termyra/blob/main/content/play/progression.json), keep decision levels distinct. Set `attributes`, `expert`, `master`, `mastery` and four ascending `path_levels` for entry, second technique, choice and culmination. Each path supplies a description, skill, first and late feature, two different directions and two cumulative capstone grants. Match technique unlocks to the first two levels. Set `retraining_per_level` in gold (1–100).

In [disciplines](https://github.com/sxmxc/termyra/blob/main/content/play/disciplines/starting.json), `growth` lists ordered [level, capacity increase] pairs. A technique’s `mastery` offers up to four alternatives such as `"Efficient"` (cost above one), `{"Pair":"d6"}`, `{"Focus":"2d8"}`, `{"Damage":"d8+2"}`, `{"Control":"Interrupt"}`, `{"Healing":4}` or `{"Strength":7}`. Healing adds HP and strength replaces potency. Keep enough distinct earlier techniques for every path. Order matters for recommendations and persisted selections. Changing these rules requires a play release.

The `resource` field supplies the displayed name. Use `rest_empty` to start empty after resting and `reset_after_battle` to clear remaining points after battle. Specify `gain` separately. For example, this rule restores one point on a defeat while the target bears a Curse applied by the recipient, at most once per battle.

```json
{
  "on": { "defeat": { "required_condition": "Curse", "applied_by_recipient": true } },
  "amount": 1,
  "once_per_battle": true
}
```

Other triggers include `"interrupt"` and `{"main_action":{"free_only":true,"exclude_flee":true}}`. Use the latter for gains from free actions other than fleeing. The class and ability names do not activate these rules.

Set `strength` for Iron, Ward and Sanctuary in absorbed HP, or for Regrowth in turns. A damage rider such as `{"Fury": 6}` supplies its own bonus. [Progression](https://github.com/sxmxc/termyra/blob/main/content/play/progression.json) owns training levels, wound mortality, Regrowth HP per turn and Burn damage and duration.

Dice accept up to eight additive terms totaling 32 dice, with an optional signed final modifier up to 1000 in magnitude. For example, `2d6+d4-1`. Critical hits double dice and apply the modifier once.

Compare the result with [class references](/termyra/reference/classes/) and the [rules](/termyra/playing/rules/). Test each specialization at the levels immediately before and after its unlocks.
