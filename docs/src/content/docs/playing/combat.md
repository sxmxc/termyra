---
title: Combat and tactics
sidebar:
  order: 8
---

Check whose turn comes next. A foe with only a few hit points left can still bring down an ally before your healer gets to act. Its announced **intention** tells you what to prepare for. Watch for changes as the fight develops. For example, an outnumbered Goblin Scout can sound the alarm instead of attacking.

Compare level (LV) and hit points (HP). Inspect a foe to see armor, rank, role, visible variants and discoveries. A defender can cover an ally and a healer can restore one. Watch for changes in protection before committing a limited resource. Weapon accuracy, damage, armor and wards still matter against higher levels.

[![Rock Rat with 3 HP, AC 12 and Attack under Intent](/termyra/screens/intent.webp)](/termyra/screens/intent.webp)

*Attack is the next move. Neris can act before the rat attacks.*

## Turn order and attack rolls

A hostile room suspends the command prompt. Read the order below the hero panel. Each living actor rolls initiative once. The realm resolves enemy turns up to your next decision. Take as long as you need.

Brackets mark the current actor. The round number after the divider starts the next turn order. An asterisk marks a delayed foe. Summons join next round. Rally and Banner can queue a heavy attack for a later decision. They leave the announced move intact.

For an ordinary attack, add the attack bonus to the roll of a twenty-sided die (d20). Match or beat the enemy’s armor class (AC) to hit. Against the rat’s AC of 12, a bonus of +5 means a roll of 7 is enough. A natural 1 always misses and a natural 20 always hits. Check [damage, healing and defenses](/termyra/reference/rules/#attacks-and-healing) if the result surprises you.

With **Detailed rolls** on, the highlighted d20 shows the actual face. Read the signed modifier and total beside it, then the target’s AC or the difficulty class (DC) of a check. A natural 20 uses gold and a natural 1 uses crimson. In monochrome, read the number and the written outcome. Initiative is shown as a total.

Watch actions, rolls, hits and conditions in order. <kbd>Space</kbd> speeds up the remaining exchange. <kbd>X</kbd> shows the final state immediately. Neither confirms a choice. During combat <kbd>L</kbd> pauses playback for history and <kbd>Esc</kbd> resumes. Reconnecting shows the saved decision. Use [Settings](/termyra/interface/#settings-and-playback) to change the pace.

## Select an action

Decide on a quick action **before** your main action. If an enemy is about to channel Mend, compare the chance of interrupting it with the chance of finishing it outright. Against an ordinary attack a defensive action may protect you better.

| Key | Choice |
| --- | --- |
| <kbd>1</kbd> | Attack with a weapon |
| <kbd>2</kbd> | Browse class actions. Each member remembers their last selection in this fight. |
| <kbd>3</kbd> | Items |
| <kbd>4</kbd> | Defend |
| <kbd>5</kbd> | More actions, including Flee |
| <kbd>H</kbd> | Rescue a fallen ally |

Use <kbd>Left</kbd> / <kbd>Right</kbd> for categories and <kbd>Up</kbd> / <kbd>Down</kbd> or a click for rows. <kbd>Enter</kbd> opens a choice or commits a final selection. <kbd>Esc</kbd> backs out.

For a pair attack you need two living foes. If only two qualify, both are selected. Otherwise mark them with <kbd>Space</kbd> and confirm with <kbd>Enter</kbd>. An all-foe ability such as Finale targets every living foe.

Press <kbd>3</kbd> for **Items**. Check the acting member and the gain before [using a supply](/termyra/playing/recovery/#treat-a-member). When you have the same item from home and from this trip, the menu spends a find first. **Quick** leaves your main action available. **Main** ends the action for that member. Healing needs missing HP. Ember tea can restore missing class points at full HP.

<kbd>I</kbd> inspects the selected foe, <kbd>C</kbd> explains conditions and <kbd>L</kbd> opens recent history. Press <kbd>L</kbd> even over an outcome to review the finishing action. Use arrows, <kbd>Page Up</kbd> and <kbd>Page Down</kbd>, <kbd>Home</kbd> and <kbd>End</kbd> or the browser wheel. <kbd>Esc</kbd> restores your prior selection. The last 48 events can be retained. Rejoining may show fewer when the scene is large.

Damage ranges exclude criticals, which double the dice. Unknown traits can change the result. Each discovery lasts through this expedition.

[![Cutting Note target preview showing 70 percent and 4 to 7 normal damage](/termyra/screens/target.webp)](/termyra/screens/target.webp)

*Read the prediction above the action bar. <kbd>Enter</kbd> confirms the target.*

Compare [starting techniques and resource costs](/termyra/reference/classes/) by class. Press <kbd>2</kbd> in combat to check the current cost for your character.

## Recover class points

| Class | Recovery |
| --- | --- |
| Warrior and Paladin | Gain one point on a weapon attack, free class attack or Defend. Rage clears after combat. |
| Ranger and Rogue | Recover one Focus or two Energy respectively per main action. |
| Bard | Gain one Inspiration per channel interrupted on hit. |
| Warlock | Once per encounter for each Warlock, a direct attack killing a foe bearing their curse can restore one missing Pact charge, even on a companion’s turn. |
| Mana users | Budget across fights until you rest. |

## Combat effects

A foe preparing a heavy blow or channel leaves an opening. A single-target attack deals 2 extra damage on a hit before weakness or resistance. Check the forecast. Against a heavy blow, Defend can be safer than risking a miss.

| Effect | What changes | When it ends |
| --- | --- | --- |
| Interrupt | A hit can stop a channel such as Mend or Sing. A regular Attack has no channel to break. | On hit |
| Root | Cancels a heavy move | Next Crush or Surface |
| Slow | Moves the foe to the end of the order | Next round |
| Mark | Adds 2 damage | Next hit |
| Expose | Lowers AC by 2 | Next attack, even on a miss |
| Curse | Adds 1 damage per hit | After two target turns |
| Weaken | Disadvantage across all targets | Affected actor’s next attack |
| Veil | Disadvantage against the recipient | Next attack against them |

**Guard** hinders attacks and blocks heavy blows. **Ward** absorbs damage before HP. **Counter** returns 2 damage on the first hit survived. Only a stronger grant renews these protections. See [timing and rolls](/termyra/reference/rules/#attacks-and-healing).

**Burn** costs HP after main actions. Cleanse removes it. **Regrowth** restores HP at turn start. [Check durations and amounts](/termyra/reference/conditions/).

## Leaving a fight

**More → Flee** shows the destination and odds. Use <kbd>Up</kbd> or <kbd>Down</kbd> to choose among available ways back to visited rooms. A wounded group stays wounded and can meet you again. Failure costs a turn. Success ends this exchange, exhausts the active party and leaves you on the expedition. Check your [route to the entrance](/termyra/playing/exploration/#read-the-map) before deciding whether to press on.

A member at zero HP can be rescued while an ally stands. Only a wiped company rolls death saves. **Hardcore death is permanent.**

[Combat screen](/termyra/interface/combat/) · [Recovery and death saves](/termyra/playing/recovery/)
