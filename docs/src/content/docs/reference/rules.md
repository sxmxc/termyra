---
title: Proficiency, armor class and dice rolls
---

Use this page to check a roll. For the controls that show the dice, see [combat and tactics](/termyra/playing/combat/). For help choosing an assignment, see [difficulty and progression](/termyra/playing/rules/).

## Attributes and training

Spend 27 points on six scores from 8 to 15. Add +2 and +1 to different scores. To find the modifier, subtract 10 from the score, divide by two and round down. A 9 gives −1 and a 15 gives +2. The natural score cap is 20.

Race, class and background grant training in that order. Overlap earns a replacement choice.

1. Resolve the class option first. If every class option is taken, choose any remaining skill.
2. Choose replacements for overlapping training.
3. Make any extra racial picks.

[Equipment proficiency](/termyra/reference/proficiencies/) lets you wear or wield an item. [Skill training](/termyra/reference/skills/) changes what you add to a roll. Compare the company’s skill bonuses before changing the lead.

### Proficiency bonus

Proficiency grows with your applied level. Your rank determines how much of that bonus you add to a skill check. Use just the highest rank you have in that skill. An untrained character still adds the attribute modifier.

| Level | Proficiency |
| --- | ---: |
| 1–4 | +2 |
| 5–8 | +3 |
| 9–12 | +4 |
| 13–16 | +5 |
| 17–20 | +6 |

| Training | Add to the roll | How to get it |
| --- | --- | --- |
| Trained | Proficiency | Race, background or class |
| Expert | One and a half times proficiency, rounded down | Choose different trained skills at levels 7 and 13 |
| Master | Twice proficiency | Choose one Expert skill at level 17 |

## Checks and saves

A skill check succeeds when the total meets or beats the difficulty class (DC). Roll a twenty-sided die (d20), then add the attribute modifier and the bonus for your skill rank. Equipment, path bonuses and traits can change the total. Exhaustion subtracts one. A matching race or background specialty adds +2 once, even when both match.

A standing, deployed ally trained in the skill can assist. Advantage keeps the higher of two dice, disadvantage the lower. They cancel each other. Changing the lead cannot reopen a spent approach.

### Worked example — Investigation

A level 1 [Mage](/termyra/reference/classes/mage/) with Intelligence 17 and training in [Investigation](/termyra/reference/skills/investigation/) inspects a closed ore chest in the Mine. Assume no other bonuses or penalties. Before examination, the Investigation check has DC 15.

| Part of the check | Value |
| --- | ---: |
| Die roll | 10 |
| Intelligence modifier | +3 |
| Trained at level 1 | +2 |
| **Total** | **15** |

The check succeeds exactly. A roll of 9 would give 14 and fail. Using `examine` **before** investigating lowers this chest’s DC to 10. The same roll of 9 would then succeed. Examining the chest after a failed roll won’t restore the attempt.

### Environmental checks

When you enter a room the company can notice a trap passively. The scout’s Perception bonus plus 10 must meet the trap’s notice threshold. Bonuses specific to active checks do not apply.

| Approach | Skill | DC |
| --- | --- | ---: |
| Search a chest or rubble, even if safe | Perception | 10 |
| Investigate an ordinary chest, rubble, page or lever | Investigation | 15, or 10 after examination |
| Pick a lock | Sleight of Hand | 10 |
| Force a lock or move ordinary rubble | Athletics | 15 |
| Pray for healing at the Salt altar | Religion | 10 |

Disarming uses Sleight of Hand against the trap’s own difficulty. [Evidence in a procedural investigation](/termyra/playing/dungeon-master/#investigation-and-testimony) can require a different skill entirely. Check the available approaches before choosing your lead.

### Saving throws

A save is a reaction to danger. Add the indicated attribute modifier and your proficiency if the class lists that save. Subtract one per wound, up to two. Triggering a trap calls for a DC 10 save. The danger determines the attribute, such as Dexterity against blades or Constitution against gas. [Death saves](/termyra/playing/recovery/) use an unmodified d20 against 10.

## Reading opposition

Expedition level sets the usual enemy level. Threat affects the size and composition of patrols. Higher threats favor assignments farther from the entrance or behind more patrols. Short routes and peaceful solutions remain possible. New boards keep easier work available as harder offers appear. Experienced companions increase opposition when deployed. Reserve members, wounds and equipment do not change the budget.

Compare LV, HP and the announced intention. Inspect an opponent for armor, conditions, rank, visible variants and what you have discovered. Minions are less durable than standard enemies and elites. A defender can protect an ally, a controller can disrupt actions and a support enemy can heal or rally others. Roles describe a foe’s place in the group. Each foe has its own pattern and can have a reaction such as calling for help when outnumbered. Rank affects group size. Each enemy has its own rate of HP growth.

## Attacks and healing

Initiative is a d20 plus your Dexterity modifier. Restless adds one and Deep Sleeper subtracts one. Opponents add the current alert modifier. Dexterity breaks ties, then the game uses a fixed order. A living front rank screens the rear. Melee attacks from behind that screen lose 2 accuracy and damage. Ranged attacks avoid the penalty.

**Armor class (AC)** is the number an attack needs to hit. Without armor, start with 10 plus your Dexterity modifier. Light armor replaces the base 10. Medium armor caps the Dexterity bonus at +2 and heavy armor ignores Dexterity. Add your shield and any other armor bonuses.

Meet armor class with a d20 plus proficiency and the weapon or class modifier, adjusted by gear, training and conditions. Equipment magic affects accuracy and damage for nonphysical techniques. Piercing, Slashing and Bludgeoning techniques still use the class modifier. A natural 1 misses. A natural 20 hits and doubles the damage dice.

Weakness adds half the damage rounded down. Resistance halves it with a minimum of 1. Immunity cancels it. Wards absorb damage last.

[Guard, Ward and Counter](/termyra/playing/combat/#combat-effects) expire at the recipient’s next turn after a foe acts. If no foe has acted, they survive one turn start and expire at the following one. Only a stronger grant renews this window. Combat effects clear after the encounter.

Single-target hits gain 2 damage against Crush, Surface, Mend, Alarm, Toll and Sing before elemental adjustments. Attacks against all foes use half the positive damage modifier, rounded down. Accuracy keeps the full modifier. A miss still spends the cost. Flat healing attached to an attack resolves independently. A support technique can benefit a healthy target if it improves protection. Use Rescue for a fallen ally.

## Contracts and settlement

Each of the five dungeon families allows exploration without a quest. A request can offer a reward for one or more outcomes. [Nearby groups](/termyra/playing/dungeon-master/) can move, withdraw or fight each other. Only your own victories count towards combat rewards. The board lists what earns payment. Actions on people and objects count as soon as the world meets those terms. You earn the extra prize once when the terms are met without relying on force. Extraction pays the bounty. During exploration use `company` for ranks and equipment. A loan remains at risk if it was found on this trip. You lose the extra prize and bonus gold only if every way you met the terms depended on successful force. Trying to break a lock, failing and then using a key preserves the reward. So does satisfying an independent alternative before you return.

Return from the entrance after exploring to keep field spoils. Completion XP, a bounty and community favors require a completed assignment. Abandoning sacrifices those spoils. Rescue preserves earned encounter and discovery XP. Check the receipt at the inn before choosing your next expedition.

A personal commission records the promised outcome on successful extraction. For a surviving company, withdrawing, abandoning or suffering defeat leaves the promise open. The next offer can send you somewhere else. An authored expedition checks both its destination and its additional requirements. Decisions made along the way can stand even if you withdraw.

<details data-pagefind-ignore>
<summary>Spoilers — Alternatives on Keeper contracts</summary>

These jobs depend on who is present. Check your own terms before attempting any alternative.

| Assignment | Alternative to defeating the Keeper |
| --- | --- |
| Crypt survey | Visit every room or leave just one unexplored, then return to the entrance. |
| Warrens patrol | Defeat every ordinary patrol yourself. A rival’s victory won’t count. |
| An accord in the Glass Garden or Drowned Archive | Read the writ or successfully help the local community, then parley at the altar. |

An accord grants encounter XP. There’s no victory drop. Check the ground separately for supplies. Helping the Gardeners or Boatmen requires the local clue technique. The whole company shares the attempt. Success neutralizes the corresponding hazard here and in rooms one open passage away. Completing the contract and extracting then earns another 10 XP and a favor with the community. If the attempt fails, the writ stays available.

</details>
