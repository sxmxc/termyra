# Game mechanics

## Attributes and proficiency

Spend 27 points on six scores from 8 to 15. Add +2 and +1 to different scores. The modifier is the floor of (score − 10) / 2. Natural attributes and levels cap at 20. Proficiency starts at +2 and increases by one at levels 5, 9, 13 and 17. Training adds proficiency. Expert adds half again, rounded down. Master doubles proficiency. These replace the previous bonus. At +6 proficiency and neutral attributes, enumerating the twenty natural rolls equally for each of the 17 entity checks gives 73.8% Trained, 88.8% Expert and 99.7% Master. The ten feature DCs give 72.5%, 87.5% and 95%. The dialogue DC of 14 gives 65%, 80% and 95%. These estimates exclude assistance and all other modifiers.

## Checks and saving throws

An active check rolls d20 + attribute modifier + training + equipment + path + applicable origin and trait modifiers − exhaustion. Meet the difficulty to succeed. Margins of ten distinguish exceptional success and severe failure. Advantage keeps the higher of two dice. Disadvantage keeps the lower. They cancel each other. Only a conscious deployed ally with training in the skill grants assistance.

A saving throw reacts to danger. Add the attribute modifier and class save proficiency where applicable, then subtract up to two wounds. A triggered trap calls for a DC 10 save. Strength resists hooks or falling shale and Dexterity avoids needles, spikes or blades. Constitution resists Fever from gas. Intelligence resists grave fog and Charisma resists a curse, both of which drain class points. Wisdom resists exhaustion from whispering thorns. Death saves use a separate unmodified roll against 10.

## Character identity

Each check consumes one approach per site. The lead uses the named skill and attribute. A trained standing ally can give advantage. A matching racial or background specialty adds two once. Humans retain their extra training choice. Starting traits add their listed paired effects. Pack Mule adds six carrying weight and loses one on checks from the fifth distinct room. Restless and Deep Sleeper exchange initiative for medicine and survival. Iron Memory and Unburdened trade history and investigation against insight and intimidation. Unyielding trades agility for athletics. Active bonuses apply to objects, family techniques, actors, obstacles and dangers. Halfling luck rerolls the first failed field check once per expedition across the party. These specialties grant no damage resistance, immunity or spells.

## Companions and resources

Players control up to four adventurers in two ranks. A living front rank screens the rear against ordinary melee attackers. Slingers and casters with ranged reach may attack either rank. An announced support target stays fixed. If that ally falls, the action fails. Rear melee attacks lose two points of accuracy and damage. Back-row ranged attacks have no such penalty. Temperament is descriptive. The [class table](https://sxmxc.github.io/termyra/reference/classes/#starting-techniques) compares starting resources and technique costs.

Settlement names the deployed companions, records the assignment and actual outcome, and includes new discoveries and decisions made in the field. The latest receipt and eight previous receipts keep a short history. The Journal continues to show persistent discoveries and campaign outcomes after a receipt expires.

Save format 13 preserves the board and SplitMix64 streams. The pinned gameplay release selects the generator. Rejected commands consume no time, rolls or resources. A failed check consumes its roll and approach. See [authoring](../../content/README.md) for active definitions.

## Exploration

Maps use the three size bands and independent threat tiers. A seeded path grows branches and optional loops. The most distant room by shortest route holds the keeper. Only optional leaves may be locked or hidden. A required key is reachable on the open graph. Resolving a retreat still replaces the board after travel. Leaving immediately is unavailable. Entry pays nothing and opening a secret never pays directly.

Guard count starts at one plus tier plus one per eight rooms beyond five, capped by available ordinary sites. Guarded drops provide 1–5 gold and a possible tonic. The boss also carries a tonic. Early unguarded caches involve a trap or a check. Family data sets cache bounds and trap damage. Extraction retains collected loot. Only completion pays the bounty.

Examination describes physical evidence. Passive Perception compares 10 plus the scout’s complete Perception modifier before active bonuses with each trap's notice target. Search rolls Perception against 10 even on a safe mechanism. Investigation uses Intelligence against 15, reduced to 10 after examination. Disarming uses Sleight of Hand against the trap target. Picking and altar prayer use DC 10, forcing locks and moving ordinary rubble use DC 15. The appropriate skill rank and attribute apply once. Failed approaches persist. An altar can heal 2 HP. Family techniques can expose a cache safely or neutralize one hazard type throughout the expedition.

## Combat

Each class starts with [four actions](https://sxmxc.github.io/termyra/playing/combat/) alongside weapons, items, Defend and escape. Encounters allow four foes. Ordinary groups below level 4 through Hard start with at most two. Initiative is d20 plus Dexterity, +1 for Restless or −1 for Deep Sleeper. Enemies add encounter pressure. Dexterity then stable actor order breaks ties. A summon joins next round. Dead actors lose pending turns. A disclosed heal fizzles if its target falls. Committed actions spend their costs even on a miss. Flat healing riders resolve independently. A successful damaging attack starts at 1 or more. Weakness adds half rounded down, resistance halves with a floor of 1, immunity cancels damage and wards absorb last.

Attack rolls use d20 plus proficiency and the weapon or class modifier, including equipment and training. Apply Fever and any rear melee penalty. A natural 1 misses and a natural 20 hits and doubles the damage dice. Otherwise meet or exceed AC. Unarmored defense starts at 10 plus Dexterity. Light armor replaces the base, medium armor caps the Dexterity bonus at two and heavy armor ignores Dexterity. Add shield, gear and training bonuses.

### Effects and timing

Guard, Ward and Counter expire at the recipient’s next turn after a foe acts. If no foe has acted, they survive one turn start and expire at the following one. Only a stronger grant renews this window. Combat effects clear after the encounter. A shorter regeneration cannot replace a longer one.

| Effect | Trigger and outcome |
| --- | --- |
| Root | Cancels the next Crush or Surface. Ordinary attacks still land. |
| Mark / Expose | Mark adds 2 damage on the next hit. Expose reduces AC by 2 for the next attack, including a miss. |
| Weaken / Veil | Disadvantage on the affected actor’s next attack or the next attack against the veiled actor respectively. Weaken covers all targets of one attack. |
| Curse | +1 damage per hit until the target takes two turns. Brand replaces the prior curse. |
| Slow / Armor | Slow moves the foe to the end of the next round. Armor adds the shown AC until the foe acts. |
| Guard | Incoming attacks have disadvantage. Blocks heavy blows while active. |
| Ward / Counter | Damage spends Ward before HP. Counter returns 2 on the first hit survived. |
| Burn / Regrowth | Burn costs 1 HP at the end of each affected main action. Cleanse removes it. Regrowth heals 2 at each affected turn start. |

Hallow and Beacon can protect a healthy recipient. Rescue targets a fallen ally. Interrupt cancels a channel.

Moths distract, sentinels brace before crushing and acolytes heal. An Echo sings to inflict Burn. Scouts can call reinforcements and cooks rally allies. Rats apply pressure while beetles brace. The [combat controls](https://sxmxc.github.io/termyra/playing/combat/) support interruption, targeting and guarding. Flee checks d20 plus Dexterity modifier against 10 plus the highest living foe Dexterity modifier. Success suspends this encounter and spends the main action. Extraction remains a separate exploration decision.

## Advancement

The [play policy](../../content/play/progression.json) pins cumulative thresholds, class features and specialization benefits with each release. Encounters pay 12 XP on victory. Significant discoveries and successful techniques pay 6 once per object. Completion pays 50, 80, 115, 155, 205 or 275 XP by tier on extraction. Rescued companies retain earned encounter and discovery XP. Active members receive the total and each reserve gets half rounded down once per settlement. At settlement each retained member has at least the threshold two earned levels behind the player. Newly generated prospects start at this same floor and take automatic levels only up to the first decision. For example, at 3,885 player XP the floor is 3,220 XP (level 18). Switching a reserve into the lineup keeps its build.

Review one member’s full plan at safety. Defaults favor the primary attribute, then Constitution, Dexterity, Strength, Wisdom, Intelligence and Charisma, skipping capped scores. Training favors the strongest governing attribute. Other decisions follow author order. Later choices carry forward where eligible. Review any replacements. Plans without choices apply with one press of Enter. Confirm once or leave without spending XP or applying any benefit.

| Levels | Development |
| --- | --- |
| 1 | Creation, signature and three starting techniques |
| 2, 7, 13, 19 | Class feature |
| 3, 11 | New class technique |
| 4, 8, 12, 16, 19 | +2 to one attribute up to 20. Constitution applies retroactively |
| 5, 10 | Choose a path at 5. Gain its first and second techniques and features respectively |
| 6, 9, 14, 18 | Choose one improvement to an earlier technique without mastery |
| 7, 13, 17 | Promote two different Trained skills to Expert, then one Expert to Master |
| 15, 20 | Choose a path direction at 15. Receive both capstone grants at 20 |

Through Ysra Dain at the Tin Bell each member may rebuild from creation at the current applied level. The first confirmation is free, then pay three gold per level (15 at 5, 30 at 10, 60 at 20). Equipment is reapplied. Current HP and resources cannot rise. Identity, experience and story history remain intact.

## Recovery

Fever subtracts one from weapon and ability attack rolls. Pearl brine heals up to 3 HP and cures the drinker’s Fever, even at full HP. Outside combat you can treat a conscious deployed companion. Forcing a spore vent clears the air but causes or preserves Fever. Securing it successfully cures Fever. Escape exhausts the active party (−1 on skill checks). Anyone still down at victory or escape recovers with 1 HP and another wound. Each wound costs one on saves, capped at two. Rest clears all three conditions across the roster.

Three death save successes stabilize a wiped company. Three failures mean defeat. Normal recovery costs expedition spoils. Permanent Hardcore death archives the company. On Hardcore a companion with at least three untreated wounds dies at settlement and returns loaned items. See [recovery](https://sxmxc.github.io/termyra/playing/recovery/).

## Class techniques

Level one retains the signature and three starting skills. Starting HP equals the maximum class hit die plus the Constitution modifier. Each promotion adds the rounded-up average roll plus the modifier, with a minimum gain of one HP. Class training at 2, 7, 13 and 19 uses the feature below. Guard adds armor, Strike raises weapon power, Spell raises ability power and Vitality adds four maximum HP. Capacity increases do not refill a reserve. Rest at the Tin Bell is free. Current ability cost and targeting include the selected mastery. Pair attacks require two living foes.

| Class | Capacity and increases | Training | Level 3 | Level 11 |
| --- | --- | --- | --- | --- |
| Warrior | Rage 3, +1 at 7 | Guard | Rim Sweep · 2 · pair · d6 Slashing · Weaken | Shield Breach · 2 · pair · 2d6 Bludgeoning · Expose |
| Paladin | Conviction 3, +1 at 7, +1 at 19 | Vitality | Dawn Chain · 2 · one · 2d6 Radiant · Root | Bell of Oaths · 2 · all · 2d6 Radiant · Expose |
| Ranger | Focus 4, +1 at 7, +1 at 13 | Strike | Pinning Volley · 2 · pair · d6 Piercing · Root | Silencing Shot · 2 · one · 3d8 Piercing · Interrupt |
| Cleric | Mana 6, +1 at 7, +1 at 13, +1 at 19 | Spell | Hallow · 2 · ally or self · heal 3 · Ward | Last Rites · 2 · ally or self · heal 12 · Cleanse |
| Druid | Mana 6, +1 at 7, +1 at 13, +1 at 19 | Vitality | Briar Net · 2 · pair · d6 Nature · Root | Overgrowth · 2 · all · 2d6 Nature · Slow |
| Bard | Inspiration 3, +1 at 7, +1 at 19 | Spell | Cutting Verse · 2 · pair · d6 Sonic · Weaken | Broken Chord · 2 · pair · 2d6 Sonic · Interrupt |
| Rogue | Energy 5, +1 at 13 | Strike | Sand Toss · 2 · pair · d6 Bludgeoning · Weaken | Garrotte · 3 · one · 3d6 Piercing · Interrupt |
| Warlock | Pact Charges 2, +1 at 10, +1 at 19 | Spell | Fetter · 2 · one · 2d8 Void · Root | Black Tide · 2 · pair · 3d6 Void · Weaken |
| Mage | Mana 8, +1 at 7, +1 at 13, +1 at 19 | Spell | Ice Stitch · 2 · pair · d6 Cold · Root | Starfall · 2 · all · 2d8 Arcane |

### Specialization choices

Add +2 to the indicated skill at both 5 and 15. Apply features in order at 5 and 10. Choose either direction at 15. At 20 both grants stack. Hounds, forms and necromancy resolve on the character’s turn.

| Class and path | Skill and features | Level 5 | Level 10 | Choose at 15 | Capstone | Additional effect |
| --- | --- | --- | --- | --- | --- | --- |
| Warrior · Guardian | athletics · Guard / Vitality | Hold Fast · 2 · ally or self · Ward | Shield Wall · 2 · all · 2d6 Bludgeoning · Weaken | Guard or Vitality | Guard + Guard | Guard yourself. Ward all for 3, or 6 with Shield Wall. |
| Warrior · Berserker | intimidation · Strike / Vitality | Blood Howl · 2 · one · 2d8 Slashing · Leech | Last Fury · 2 · all · 2d6 Slashing · Leech | Strike or Vitality | Strike + Strike | +6 damage at half HP or lower. |
| Warrior · Duelist | acrobatics · Strike / Guard | Riposte · 2 · self · Iron | Final Measure · 2 · one · 3d10 Piercing · Interrupt | Strike or Guard | Strike + Guard | Counter the next hit for 2. |
| Paladin · Devotion | religion · Guard / Vitality | Beacon · 2 · ally or self · heal 5 · Sanctuary | Dawn Vigil · 2 · ally or self · heal 14 · Ward | Guard or Vitality | Guard + Vitality | Ward all allies for 3, rising to 6 at level 20. |
| Paladin · Vengeance | insight · Strike / Spell | Pursuit · 1 · one · Mark | Reckoning · 2 · one · 3d10 Radiant · Leech | Strike or Spell | Strike + Spell | +5 against marks. Mark surviving targets on hit. |
| Paladin · Conquest | intimidation · Vitality / Strike | Dread Banner · 2 · pair · d8 Radiant · Weaken | Kneel · 2 · all · 2d6 Radiant · Entangle | Strike or Guard | Vitality + Guard | Slow surviving targets on hit. |
| Ranger · Hunter | survival · Strike / Vitality | Quarry Trap · 2 · one · 2d8 Piercing · Entangle | Run to Ground · 2 · one · 3d10 Nature · Entangle | Strike or Vitality | Strike + Vitality | +5 against marks. Mark surviving targets on hit. |
| Ranger · Marksman | perception · Strike / Strike | Split Seam · 2 · one · 2d10 Piercing · Expose | Needle Eye · 2 · one · 3d10 Piercing · Interrupt | Strike or Spell | Strike + Strike | +4 damage from behind a living front rank. |
| Ranger · Beastmaster | animal handling · Guard / Strike | Hound Rush · 2 · pair · d8 Nature · Weaken | Pack Hunt · 2 · all · 2d6 Nature · Root | Guard or Strike | Guard + Strike | Command the hound to mark survivors on hit. |
| Cleric · Life | medicine · Vitality / Spell | First Light · 2 · ally or self · heal 10 · Cleanse | Second Spring · 2 · ally or self · heal 14 · Regrowth | Vitality or Spell | Vitality + Vitality | Ward all allies for 3, rising to 6 at level 20. |
| Cleric · Judgment | religion · Spell / Strike | Indict · 2 · pair · d8 Radiant · Expose | Last Court · 2 · all · 2d6 Radiant · Expose | Spell or Strike | Spell + Spell | Mark surviving targets on hit. |
| Cleric · Death | investigation · Spell / Vitality | Grave Tithe · 2 · one · 2d6 Void · Leech | Harvest · 2 · all · 2d6 Void · Leech | Spell or Vitality | Spell + Vitality | +4 damage against foes at half HP or lower. |
| Druid · Shapeshifter | nature · Strike / Vitality | Bear Stance · 2 · self · Iron | Wolf Maw · 2 · one · 3d10 Piercing · Leech | Strike or Vitality | Strike + Vitality | Bear guards until your turn. Wolf counters the next hit. |
| Druid · Stormcaller | survival · Spell / Spell | Thunderhead · 2 · pair · d8 Sonic · Slow | Tempest · 2 · all · 2d6 Cold · Interrupt | Spell or Guard | Spell + Spell | +4 damage against slowed foes. |
| Druid · Warden | perception · Guard / Vitality | Green Shelter · 2 · ally or self · heal 6 · Regrowth | Living Prison · 2 · all · 2d6 Nature · Entangle | Guard or Vitality | Guard + Vitality | Grant two turns of regrowth to the party. |
| Bard · Lorekeeper | history · Spell / Guard | Name the Flaw · 2 · pair · d8 Sonic · Expose | True Names · 2 · all · 2d6 Sonic · Expose | Spell or Guard | Spell + Spell | Reveal the target’s elemental weakness before rolling. |
| Bard · Troubadour | performance · Vitality / Spell | Refrain · 2 · ally or self · heal 5 · Regrowth | Encore · 2 · ally or self · heal 14 · Cleanse | Vitality or Guard | Vitality + Vitality | Grant two turns of regrowth to the party. |
| Bard · Bladesinger | acrobatics · Spell / Strike | Steel Cadence · 2 · pair · d8 Slashing · Interrupt | Final Dance · 2 · all · 2d6 Slashing · Leech | Strike or Spell | Strike + Spell | Add positive weapon power to damage or guard on parry. |
| Rogue · Assassin | stealth · Strike / Strike | Open Vein · 2 · one · 2d8 Piercing · Leech | Coup de Grace · 2 · one · 3d10 Piercing · Expose | Strike or Spell | Strike + Strike | +5 damage in round one or against half-health targets. |
| Rogue · Thief | sleight of hand · Guard / Strike | Palm Blade · 2 · pair · d8 Piercing · Interrupt | Filch Breath · 2 · pair · 2d8 Piercing · Leech | Guard or Strike | Guard + Strike | Recover a point on interrupt against a surviving foe. |
| Rogue · Trickster | deception · Spell / Strike | Smoke Image · 2 · self · Veil | Mislead · 2 · all · 2d6 Arcane · Weaken | Spell or Guard | Spell + Guard | Hinder the next attack against you. |
| Warlock · Infernal | intimidation · Spell / Strike | Ash Pact · 2 · one · 3d8 Radiant · Expose | Cinder Rain · 2 · all · 2d6 Radiant · Interrupt | Spell or Vitality | Spell + Spell | Spend up to 3 HP, leaving at least 1. |
| Warlock · Eldritch | arcana · Spell / Guard | Fold Space · 2 · pair · d8 Void · Slow | Event Horizon · 2 · all · 2d6 Void · Entangle | Spell or Guard | Guard + Spell | Curse surviving targets on hit. |
| Warlock · Necromancer | religion · Vitality / Spell | Bone Choir · 2 · pair · d6 Void · Leech | Dead March · 2 · all · 2d6 Void · Leech | Vitality or Spell | Vitality + Vitality | +5 damage after a foe falls in this encounter. |
| Mage · Elementalist | arcana · Spell / Spell | Hail · 3 · all · d6 Cold · Slow | Whiteout · 4 · all · 2d6 Cold · Entangle | Spell or Guard | Spell + Spell | +4 damage before elemental weakness. |
| Mage · Illusionist | deception · Guard / Spell | False Twin · 2 · self · Veil | Mirror Maze · 2 · all · 2d6 Arcane · Slow | Guard or Spell | Guard + Guard | Veil each ally against the next attack. |
| Mage · Battlemage | engineering · Strike / Spell | Rune Parry · 2 · self · Iron | Spell Edge · 2 · one · 3d10 Slashing · Expose | Strike or Spell | Strike + Spell | Add positive weapon power to damage or guard on parry. |

## Equipment and item generation

Base equipment contributes while worn. A carried tool adds one to its listed skill, once per skill regardless of copies. Dropping or storing it removes the bonus. Personal keepsakes have no implicit effect. [Goods](../../content/play/goods/) specify the slot, proficiency and effect.

A single-target damaging hit against a foe preparing Crush, Surface, Mend, Alarm, Toll or Sing adds 2 before affinity. All-foe attacks halve positive flat ability power for damage, rounding down. Hit chance, dice, condition bonuses and elemental adjustments are unchanged. Each Warlock can recover one Pact Charge per encounter when anyone directly kills a foe bearing that Warlock’s curse. A full pool leaves that Warlock eligible. A Bard recovers one Inspiration per channel actually interrupted on hit.

Mythril reduces weight by two and adds nine to value on eligible mine, archive and crypt finds. Rare and better rolls can carry one conditional effect. A class or specialization condition governs that effect alone. Refit and retraining reevaluate eligibility, including whether the wearer knows a single-target interrupt. The strongest equipped value per trigger applies once per action. A single-target hit consuming Mark adds damage before affinity. Defend grants Ward to the wearer. Actual healing of another ally grants Ward to that ally. A single-target channel interruption restores one point to the wearer up to capacity. Ward keeps the higher value. Removing gear ends future activations.

A family table chooses a base. Elite leads and lower-floor or key-protected caches add twice the source increment to that draw. Keepers always use rare or eligible advanced pools. Material adjusts weight (minimum one) and resale. A separate source draw adds five per threat, six for a patrol, twelve for assignment, twenty-six for a cache and forty-eight for a Keeper. Scores below 35, 85, 112 and 130 give zero through three affixes respectively. Legendary has four and grants the family keeper bane if missing. A matching authored unique takes priority on keeper, cache or assignment scores of 90 or more. A rare base pool does not guarantee a rare roll.

The strongest generated skill bonus per skill applies (+1 or +2). Generated weapon, magic and armor bonuses each cap at +1 over the base gear. Repeated banes add damage only once per foe. Cursed armor and magic penalties add together. Natural attributes stay unchanged. Only one affix appears in the short name. Inspection shows the remaining effects. Equipment persists as a keyed unit through extraction, loan, storage, sale and buyback. Ordinary stackable goods keep their existing rules. All thresholds and prices remain provisional.

Red willow syrup restores up to 28 HP for 38 gold. Stillwater extract restores up to 8 HP and four resource points for 46. Both compete for pack capacity with cheap cordial, Fever treatment and tea. Special stock replenishes on completion. At the same time Orla takes up to two forged consignments from the last two routes on the new board. Each samples wearable uncommon and rare bases with a market price. Up to twelve patrol-quality draws per route skip plain pieces and properties inactive for the founder. Check proficiency separately. The price is the listed base plus 12 gold times the square of the number of effects, always at least one gold above resale. The item and price persist until purchase or another completion. Rest, withdrawal and defeat leave stock alone.

## Contracts and settlement

The four ordinary slots, including any referral, remain independent of conversations. Eligible employers can post additional contracts. Each uses a tier from this board and adds its listed premium to the base bounty. A posting can depend on a meeting, an outcome or a prior promise. The company sees the total before departure. The usual success conditions apply. A personal commission records its quest outcome only after successful extraction. Withdrawal, abandonment and defeat leave the promise open for a surviving company. The next board can offer a different site.

An explicit expedition checks its destination and additional requirements on return. Only settlement retires it. A completed expedition can award additional authored XP. Examine work before acting. A successful payment spends carried gold immediately. A failed field check can close that approach. Decisions, including completed work and marked victories, survive withdrawal. A company can keep knowledge after withdrawal while losing unsecured finds. The same journal lists active quests, outcomes, discoveries and expedition results. Conversation checks remember their result. An unavailable exchange consumes neither choice nor roll.

The [Director](dungeon-master.md) chooses a local population, applies a compatible event and checks what happened to the people and their property. It draws an applicable request from the affected groups. A departure leaves the other circumstances in place. Only the advertised objective or a listed Keeper alternative earns the bounty. A referral offers another assignment in the same family without the Keeper. A completed return with cooperation, corroborated evidence, a participant's agreement or an unforced rescue has an 85% seeded referral chance.

| Assignment | Required state |
| --- | --- |
| Recovery | The company has taken custody of the subject. It travels separately from equipment and trade goods. |
| Rescue | The obstruction restraining the actor is clear. Acting on the captive or the obstruction shares an attempt. |
| Investigation | Physical evidence establishes the conclusion. An applicable account allows a fresh, deterministic investigation. |
| Negotiation | Both participants agree to the proposed terms. Reading a document alone earns no signature. |
| Prevention or containment | The local hazard is disabled. |

An accessible handover or pickup needs no check. Entity checks use their defined skill and DC. Helping the handler’s subject in a generated incident reduces Move and Free difficulty by two on obstructions linked to the assignment. Only those failed attempts reopen. Agreements and referrals grant no general check bonus. A new leader alone cannot retry a spent approach. In a generated incident, intimidation alerts new contacts. An active danger does so from the fourth distinct room. Alert gives new foes +1 initiative. Once the danger is disabled new foes receive −1 instead. At threat 2 or higher an alerted mixed patrol can prepare up to two armored heavy attacks. Escape preserves existing encounters.

Non-Keeper completion grants six field gold for recovery, investigation or a heard witness account, otherwise two. A gear prize stays in the room cache. Forcing the required obstruction or danger costs the lead the listed exposure and forfeits the extra gold and prize. An unrelated intervention leaves the reward intact. Standing allies can stabilize a fallen lead. Extraction pays the bounty, field XP, completion XP and any earned local aid bonus once. Withdrawal keeps field XP and carried spoils. The private journal retains eight earlier receipts. Special-stock discounts survive receipt rotation.

### Keeper contracts

New boards offer levels relative to the player (−3, even, +1, +2, bounded to 1–20). These stay fixed. Standard is the suggested threat until the deployed company reaches 160%, when Hard becomes the suggestion. Each deployed companion adds 40 percentage points scaled by their level divided by the player’s, capped at 40 and rounded down. Departure fixes the total. Wounds, equipment and reserves have no effect on it.

A patrol lead matches the contract. Escorts can lag by a level or reach the end of their natural range up to two levels earlier. For each level above first, add 0.5/1.2/2.3/3 HP for minions, standard enemies, elites and Keepers respectively, rounding down after multiplication. Every two levels add one attack and damage, every four add one armor class. Keepers add their resulting HP times the extra company percentage points divided by 90, rounded down. From level 5 an eligible foe has a 30% chance of its authored variant. Armored adds two armor class. Frenzied adds three strike damage at half HP or below. Cover gives another foe three armor class until it acts. A healer can Mend twice. Split Shot spends three Focus for 2d8 against a pair. Pinning Volley trades damage for control.

Glass Garden and Drowned Archive place the writ and altar independently on reachable upper and lower routes. Signs give the next open direction. Successful local aid can substitute for reading the writ on current boards. Failed aid leaves the writ accessible. Parley at the altar for encounter XP. Only a contract listing the accord as an alternative pays for it. The keeper departs with its loot. Killing the keeper instead preserves the rare drop. Cleared rooms retain the fallen enemy identity. See [controls](https://sxmxc.github.io/termyra/playing/exploration/#keeper-contracts).

Helping the Gardeners or Boatmen requires the family's clue technique on the upper floor. The attempt is shared by the party. Success neutralizes the corresponding hazard. Only completing the contract and extracting awards the additional 10 XP and records one favor with that community. The board and subsequent greetings reflect past help. Favors belong to the player.

The two highest ordinary offers on new boards shift one tier at level 10 and another at 15. Dire and Mythic contracts offer base bounties of 56 and 80 gold respectively. From Deadly a company at 160% or above can trigger one wave of up to two reinforcements when the keeper survives at half HP or below and slots are available. They act from the next round. The cap remains four. On Keeper offers the crypt survey requires visiting all but one room and returning to the entrance. The warren patrol requires winning a fight and leaving only the keeper. Either family also accepts a keeper kill.

On Dire and Mythic, eligible patrols can spend spare points on an elite escort. Only Mythic allows a second elite beside an elite lead. The Director compares full patrols across the expedition and can leave up to six extra points unused at these tiers and three at lower threats to avoid repetition. Summons must qualify at the contract level. The Bell Widow starts calling Silk Echo at level three. From Hard at 160% or higher, a multi-foe patrol lead or keeper escort gains four armor and queues a heavy strike through the existing rally forecast. Defend blocks it.

At threat 3 and above, half of rare rolls in families with advanced loot use that pool. Orla stocks one of each per player. Wirewalker Grips cost 140, Derrick Harness 260, Apothecary Mantle 360 and Cantor Mask 480 gold. Orla also offers a Muffled Harness for 290 gold, a Field Surgeon’s Case for 350 and a Surveyor’s Visor for 420. They trade the same slots for different skill, magic and defense combinations. Each sells for 25. The ordinary resale rule remains half price rounded down.

The controlled Keeper route sells unworn surplus and prioritizes three hires and five upgrades. At the cap it can spend another 1,060 gold equipping the three companions. It holds the objective constant and rests freely. A company that keeps its finds or buys emergency supplies will have a different budget.
