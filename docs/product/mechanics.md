# Game mechanics

## Attributes and proficiency

Spend 27 points on six scores from 8 to 15. Add +2 and +1 to different scores. The modifier is the floor of (score − 10) / 2. Natural attributes and levels cap at 20. Proficiency starts at +2 and increases by one at levels 5, 9, 13 and 17. Training adds proficiency. Expert and Master are reserved ranks worth two and three times proficiency. Current creation and advancement grant neither.

## Checks and saving throws

An active check rolls d20 + attribute modifier + training + equipment + path + applicable origin and trait modifiers − exhaustion. Meet the difficulty to succeed. Margins of ten distinguish exceptional success and severe failure. Advantage keeps the higher of two dice. Disadvantage keeps the lower. They cancel each other. Only a conscious deployed ally with training in the skill grants assistance.

A saving throw reacts to danger. Add the attribute modifier and class save proficiency where applicable, then subtract up to two wounds. A triggered trap calls for a DC 10 save. Strength resists hooks or falling shale and Dexterity avoids needles, spikes or blades. Constitution resists Fever from gas. Intelligence resists grave fog and Charisma resists a curse, both of which drain class points. Wisdom resists exhaustion from whispering thorns. Death saves use a separate unmodified roll against 10.

## Character identity

Each check consumes one approach per site. The lead uses the named skill and attribute. A trained standing ally can give advantage. A matching racial or background specialty adds two once. Humans retain their extra training choice. Starting traits add their listed paired effects. Pack Mule adds six carrying weight and loses one on checks from the fifth distinct room. Restless and Deep Sleeper exchange initiative for medicine and survival. Iron Memory and Unburdened trade history and investigation against insight and intimidation. Unyielding trades agility for athletics. Active bonuses apply to objects, family techniques, witnesses, jobs and dangers. Halfling luck rerolls the first failed field check once per expedition across the party. These specialties grant no damage resistance, immunity or spells.

## Companions and resources

Players control up to four adventurers in two ranks. A living front rank screens the rear against ordinary melee attackers. Slingers and casters with ranged reach may attack either rank. An announced support target stays fixed. If that ally falls, the action fails. Rear melee attacks lose two points of accuracy and damage. Back-row ranged attacks have no such penalty. Temperament is descriptive. The [class table](../playing.md#tactical-combat) covers starting resources and their recovery.

Save format 4 preserves the board and SplitMix64 streams. The pinned gameplay release selects the generator. Rejected commands consume no time, rolls or resources. A failed check consumes its roll and approach. See [authoring](../../content/README.md) for active definitions.

## Exploration

Maps use the three size bands and independent threat tiers. A seeded path grows branches and optional loops. The most distant room by shortest route holds the keeper. Only optional leaves may be locked or hidden. A required key is reachable on the open graph. Resolving a retreat still replaces the board after travel. Leaving immediately is unavailable. Entry pays nothing and opening a secret never pays directly.

Guard count starts at one plus tier plus one per eight rooms beyond five, capped by available ordinary sites. Guarded drops provide 1–5 gold and a possible tonic. The boss also carries a tonic. Early unguarded caches involve a trap or a check. Family data sets cache bounds and trap damage. Extraction retains collected loot. Only completion pays the bounty.

Examination describes physical evidence. Passive Perception compares 10 plus the scout’s complete Perception modifier before active bonuses with each trap's notice target. Search rolls Perception against 10 even on a safe mechanism. Investigation uses Intelligence against 15, reduced to 10 after examination. Disarming uses Sleight of Hand against the trap target. Picking and altar prayer use DC 10, physical force and moving obstacles use DC 15. The appropriate skill rank and attribute apply once. Failed approaches persist. An altar can heal 2 HP. Family techniques can expose a cache safely or neutralize one hazard type throughout the expedition.

## Combat

Each class starts with [four actions](../playing.md#tactical-combat) alongside weapons, items, Defend and escape. Encounters allow four foes. Ordinary groups below level 4 through Hard start with at most two. Initiative is d20 plus Dexterity, +1 for Restless or −1 for Deep Sleeper. Enemies add encounter pressure. Dexterity then stable actor order breaks ties. A summon joins next round. Dead actors lose pending turns. A disclosed heal fizzles if its target falls. Committed actions spend their costs even on a miss. Flat healing riders resolve independently. A successful damaging attack starts at 1 or more. Weakness adds half rounded down, resistance halves with a floor of 1, immunity cancels damage and wards absorb last.

Attack rolls use d20 plus proficiency and the weapon or class modifier, including equipment and training. Apply Fever and any rear melee penalty. A natural 1 misses and a natural 20 hits and doubles the damage dice. Otherwise meet or exceed AC. Unarmored defense starts at 10 plus Dexterity. Light armor replaces the base, medium armor caps the Dexterity bonus at two and heavy armor ignores Dexterity. Add shield, gear and training bonuses.

### Effects and timing

Reapplying an effect refreshes it. A smaller ward or shorter regeneration cannot replace stronger protection. Unrelated party actions consume no duration. Temporary effects end with the encounter.

| Effect | Trigger and outcome |
| --- | --- |
| Root | Cancels the next Crush or Surface. Ordinary attacks still land. |
| Mark / Expose | Mark adds 2 damage on the next hit. Expose reduces AC by 2 for the next attack, including a miss. |
| Weaken / Veil | Disadvantage on the affected actor’s next attack or the next attack against the veiled actor respectively. Weaken covers all targets of one attack. |
| Curse | +1 damage per hit until the target takes two turns. Brand replaces the prior curse. |
| Slow / Armor | Slow moves the foe to the end of the next round. Armor adds the shown AC until the foe acts. |
| Guard | Incoming attacks have disadvantage. Blocks heavy blows until the defender’s next turn. |
| Ward / Counter | Absorb the remaining ward before HP. Counter returns 2 on the first hit survived. Both expire at the recipient’s next turn. |
| Burn / Regrowth | Burn costs 1 HP at the end of each affected main action. Cleanse removes it. Regrowth heals 2 at each affected turn start. |

Hallow and Beacon can protect a healthy recipient. Rescue targets a fallen ally. Interrupt cancels a channel.

Moths distract, sentinels brace before crushing and acolytes heal. An Echo sings to inflict Burn. Scouts can call reinforcements and cooks rally allies. Rats apply pressure while beetles brace. The [combat controls](../playing.md#tactical-combat) support interruption, targeting and guarding. Flee checks d20 plus Dexterity modifier against 10 plus the highest living foe Dexterity modifier. Success suspends this encounter and spends the main action. Extraction remains a separate exploration decision.

## Advancement

The [play policy](../../content/play/progression.json) pins cumulative thresholds, class features and specialization benefits with each release. Encounters pay 12 XP on victory. Significant discoveries and successful techniques pay 6 once per object. Completion pays 50, 80, 115, 155, 205 or 275 XP by tier on extraction. Rescued companies retain earned encounter and discovery XP. Active members receive the total and each reserve gets half rounded down once per settlement. New prospects inherit the player’s settled XP at generation and advance automatically through level three if eligible. Subsequent choices belong to the player.

At safety, advance manually or, after path selection, review a recommended batch of at least two earned levels. It spends attribute increases on the class primary first, then Constitution, Dexterity, Strength, Wisdom, Intelligence and Charisma, skipping capped scores. Class training improves weapon, ability, defense or health at levels 2, 7, 13 and 19. At 4, 8, 12, 16 and 19 increase one attribute by two up to 20. Constitution adjustments apply across earned levels. Choose one of three class paths at level five. The path grants its initial combat feature and +2 to a skill. It grants its secondary feature at 10, a further +2 to the skill at 15 and the initial feature again at 20. Existing creation traits remain unchanged.

## Recovery

Fever subtracts one from weapon and ability attack rolls. Pearl brine heals up to 3 HP and cures the drinker’s Fever, even at full HP. Outside combat you can treat a conscious deployed companion. Forcing a gas or spore hazard clears the air but causes or preserves Fever. Securing it successfully cures Fever. Escape exhausts the active party (−1 on skill checks). Anyone still down at victory or escape recovers with 1 HP and another wound. Each wound costs one on saves, capped at two. Rest clears all three conditions across the roster.

Three death save successes stabilize a wiped company. Three failures mean defeat. Normal recovery costs expedition spoils. Permanent Hardcore death archives the company. On Hardcore a companion with at least three untreated wounds dies at settlement and returns loaned items. See [recovery](../playing.md#recovery).

## Class techniques

Level one retains the signature and three starting skills. Starting HP equals the maximum class hit die plus the Constitution modifier. Each promotion adds the rounded-up average roll plus the modifier, with a minimum gain of one HP. Class training at 2, 7, 13 and 19 uses the feature below. Guard adds armor, Strike raises weapon power, Spell raises ability power and Vitality adds four maximum HP. Level 3 techniques cost one less at 7 and two less at 14. Level 5 techniques cost one less at 10. Level 11 adds the second advanced class action. Levels 6 and 18 have no dedicated unlock. Level 9 and 17 raise proficiency alongside 5 and 13.

Entries show base cost in the class resource, targets, damage or healing and primary effect. Review the current cost in Abilities. Named actions with a pair target require two living foes.

| Class | Resource | Training | Level 3 | Level 11 |
| --- | --- | --- | --- | --- |
| Warrior | Rage | Guard | Rim Sweep · 2 · pair · d6 Slashing · Weaken | Gate Break · 2 · all · 2d6 Bludgeoning · Interrupt |
| Paladin | Conviction | Vitality | Dawn Chain · 2 · one · 2d6 Radiant · Root | Bell of Oaths · 2 · all · 2d6 Radiant · Expose |
| Ranger | Focus | Strike | Pinning Volley · 2 · pair · d6 Piercing · Root | Rain of Arrows · 2 · all · 2d6 Piercing · Interrupt |
| Cleric | Mana | Spell | Hallow · 2 · ally or self · heal 3 · Ward | Censure · 2 · all · 2d6 Radiant · Interrupt |
| Druid | Mana | Vitality | Briar Net · 2 · pair · d6 Nature · Root | Overgrowth · 2 · all · 2d6 Nature · Slow |
| Bard | Inspiration | Spell | Cutting Verse · 2 · pair · d6 Sonic · Weaken | Broken Chord · 2 · all · 2d6 Sonic · Interrupt |
| Rogue | Energy | Strike | Sand Toss · 2 · pair · d6 Bludgeoning · Weaken | Wire Snare · 2 · pair · 2d8 Piercing · Entangle |
| Warlock | PactCharges | Spell | Fetter · 2 · one · 2d8 Void · Root | Black Tide · 2 · all · 2d6 Void · Weaken |
| Mage | Mana | Spell | Ice Stitch · 2 · pair · d6 Cold · Root | Starfall · 2 · all · 2d6 Arcane · Interrupt |

### Specialization choices

The skill gains +2 at level 5 and a further +2 at 15. The first feature applies at 5 and again at 20. The second applies at 10. Additional effects apply to the path actions in that row. Hound commands, forms and necromancy currently resolve through attacks and conditions. They create no new initiative slots.

| Class and path | Skill and features | Level 5 | Level 20 | Additional effect |
| --- | --- | --- | --- | --- |
| Warrior · Guardian | athletics · Guard / Vitality | Hold Fast · 2 · self · Ward | Shield Wall · 2 · all · 3d6 Bludgeoning · Weaken | Guard yourself. Ward all for 3, or 6 with Shield Wall. |
| Warrior · Berserker | intimidation · Strike / Vitality | Blood Howl · 2 · one · 2d8 Slashing · Leech | Last Fury · 2 · all · 3d8 Slashing · Leech | +6 damage at half HP or lower. |
| Warrior · Duelist | acrobatics · Strike / Guard | Riposte · 2 · self · Iron | Final Measure · 2 · one · 5d10 Piercing · Interrupt | Counter the next hit for 2. |
| Paladin · Devotion | religion · Guard / Vitality | Beacon · 2 · ally or self · heal 5 · Sanctuary | Dawn Vigil · 2 · self · heal 24 · Ward | Ward all allies for 3, rising to 6 at level 20. |
| Paladin · Vengeance | insight · Strike / Spell | Pursuit · 1 · one · Mark | Reckoning · 2 · one · 5d8 Radiant · Leech | +5 against marks. Mark surviving targets on hit. |
| Paladin · Conquest | intimidation · Vitality / Strike | Dread Banner · 2 · pair · d8 Radiant · Weaken | Kneel · 2 · all · 3d6 Radiant · Entangle | Slow surviving targets on hit. |
| Ranger · Hunter | survival · Strike / Vitality | Quarry Trap · 2 · one · 2d8 Piercing · Entangle | Run to Ground · 2 · one · 5d10 Nature · Entangle | +5 against marks. Mark surviving targets on hit. |
| Ranger · Marksman | perception · Strike / Strike | Split Seam · 2 · one · 2d10 Piercing · Expose | Needle Eye · 2 · one · 6d8 Piercing · Interrupt | +4 damage from behind a living front rank. |
| Ranger · Beastmaster | animal_handling · Guard / Strike | Hound Rush · 2 · pair · d8 Nature · Weaken | Pack Hunt · 2 · all · 4d6 Nature · Root | Command the hound to mark survivors on hit. |
| Cleric · Life | medicine · Vitality / Spell | First Light · 2 · self · heal 10 · Cleanse | Second Spring · 2 · self · heal 30 · Regrowth | Ward all allies for 3, rising to 6 at level 20. |
| Cleric · Judgment | religion · Spell / Strike | Indict · 2 · pair · d8 Radiant · Expose | Last Court · 2 · all · 4d6 Radiant · Expose | Mark surviving targets on hit. |
| Cleric · Death | investigation · Spell / Vitality | Grave Tithe · 2 · one · 2d6 Void · Leech | Harvest · 2 · all · 3d8 Void · Leech | +4 damage against foes at half HP or lower. |
| Druid · Shapeshifter | nature · Strike / Vitality | Bear Stance · 2 · self · Iron | Wolf Maw · 2 · one · 5d10 Piercing · Leech | Bear guards until your turn. Wolf counters the next hit. |
| Druid · Stormcaller | survival · Spell / Spell | Thunderhead · 2 · pair · d8 Sonic · Slow | Tempest · 2 · all · 4d8 Cold · Interrupt | +4 damage against slowed foes. |
| Druid · Warden | perception · Guard / Vitality | Green Shelter · 2 · self · heal 6 · Regrowth | Living Prison · 2 · all · 3d8 Nature · Entangle | Grant two turns of regrowth to the party. |
| Bard · Lorekeeper | history · Spell / Guard | Name the Flaw · 2 · pair · d8 Sonic · Expose | True Names · 2 · all · 3d8 Sonic · Expose | Reveal the target’s elemental weakness before rolling. |
| Bard · Troubadour | performance · Vitality / Spell | Refrain · 2 · self · heal 5 · Regrowth | Encore · 2 · self · heal 28 · Cleanse | Grant two turns of regrowth to the party. |
| Bard · Bladesinger | acrobatics · Spell / Strike | Steel Cadence · 2 · pair · d8 Slashing · Interrupt | Final Dance · 2 · all · 4d6 Slashing · Leech | Add positive weapon power to damage or guard on parry. |
| Rogue · Assassin | stealth · Strike / Strike | Open Vein · 2 · one · 2d8 Piercing · Leech | Coup de Grace · 2 · one · 6d10 Piercing · Expose | +5 damage in round one or against half-health targets. |
| Rogue · Thief | sleight_of_hand · Guard / Strike | Palm Blade · 2 · pair · d8 Piercing · Interrupt | Filch Breath · 2 · pair · 4d8 Piercing · Leech | Recover a point on interrupt against a surviving foe. |
| Rogue · Trickster | deception · Spell / Strike | Smoke Image · 2 · self · Veil | Mislead · 2 · all · 4d6 Arcane · Weaken | Hinder the next attack against you. |
| Warlock · Infernal | intimidation · Spell / Strike | Ash Pact · 2 · one · 3d8 Radiant · Expose | Cinder Rain · 2 · all · 4d6 Radiant · Interrupt | Spend up to 3 HP, leaving at least 1. |
| Warlock · Eldritch | arcana · Spell / Guard | Fold Space · 2 · pair · d8 Void · Slow | Event Horizon · 2 · all · 3d8 Void · Entangle | Curse surviving targets on hit. |
| Warlock · Necromancer | religion · Vitality / Spell | Bone Choir · 2 · pair · d6 Void · Leech | Dead March · 2 · all · 4d6 Void · Leech | +5 damage after a foe falls in this encounter. |
| Mage · Elementalist | arcana · Spell / Spell | Hail · 2 · all · d6 Cold · Slow | Whiteout · 2 · all · 4d6 Cold · Entangle | +4 damage before elemental weakness. |
| Mage · Illusionist | deception · Guard / Spell | False Twin · 2 · self · Veil | Mirror Maze · 2 · all · 3d8 Arcane · Slow | Veil each ally against the next attack. |
| Mage · Battlemage | engineering · Strike / Spell | Rune Parry · 2 · self · Iron | Spell Edge · 2 · one · 6d8 Slashing · Expose | Add positive weapon power to damage or guard on parry. |

## Equipment and item generation

Base equipment contributes while worn. A carried tool adds one to its listed skill, once per skill regardless of copies. Dropping or storing it removes the bonus. Personal keepsakes have no implicit effect. [Goods](../../content/play/goods/) specify the slot, proficiency and effect.

A family table chooses a base. Material adjusts weight (minimum one) and resale. A separate source draw adds five per threat, six for a patrol, twelve for cache or job and forty for keeper. Scores below 35, 85, 112 and 130 give zero through three affixes respectively. Legendary has four and grants the family keeper bane if missing. A matching authored unique takes priority on keeper, cache or job scores of 90 or more. A rare base pool does not guarantee a rare roll.

The strongest generated skill bonus per skill applies (+1 or +2). Generated weapon, magic and armor bonuses each cap at +1 over the base gear. Repeated banes add damage only once per foe. Cursed armor and magic penalties add together. Natural attributes stay unchanged. Only one affix appears in the short name. Inspection shows the remaining effects. Equipment persists as a keyed unit through extraction, loan, storage, sale and buyback. Ordinary stackable goods keep their existing rules. All thresholds and prices remain provisional.

## Contracts and settlement

The board chooses a compatible case by seeded rotation, preferring IDs outside the last four departures recorded on return, then goals absent from earlier offers. Placement follows open links from the entrance without passing the keeper. The placement window varies by map size and mission. Negotiations place the counterpart beyond the entrance. Three separate sites support 12 stories, six job types and ten dangers. Keeper encounters and optional accords remain independent of new case bounties. A referral replaces one offer with a job in the same family without the keeper or the older objectives.

Help needs 11, persuasion 13 (8 on referrals), investigation 10 and securing danger 12. Job DC starts at 14, less two for proof, less three for support or referral, plus one for alarm. Successful rescue grants support, containment slows foes, prevention clears alarm and investigation proves the case. Proof or recovery pays six extra gold instead of two. A successful job check produces one equipment prize. Negotiated terms and forced solutions skip the prize. A failed job alerts enemies. Force takes one HP and inflicts fever under the current recovery rules.

| Family | Effects when secured |
| --- | --- |
| Crypt | Silence linked traps or recover one class point |
| Warren | Remove an unseen patrol and its loot or disable linked traps |
| Mine | Clear prior fever or salvage four gold |
| Archive | Salvage four gold or drive off an unseen patrol |
| Glasshouse | Clear prior fever or stop linked traps |

An alarm or a fourth distinct room outside the crypt gives new foes +1 initiative. A secured site overrides this with −1. New summons share contact pressure. Once per enemy, a plain attack can become a known heal for a hurt ally, a brace below one-third health or an alarm against superior numbers. Existing intent, capacity and target rules still apply. Escape preserves the encounter. The job record, recent cases, community favor and special-stock discount are private. Eight receipts retain narrative detail. The discount survives receipt rotation.

### Keeper contracts

New boards offer levels relative to the founder (−3, even, +1, +2, bounded to 1–20). These stay fixed. Standard is the suggested threat until the deployed company reaches 160%, when Hard becomes the suggestion. Each deployed companion adds 40 percentage points scaled by their level divided by the founder’s, capped at 40 and rounded down. Departure fixes the total. Wounds, equipment and reserves have no effect on it.

A patrol lead matches the contract. Escorts can lag by a level or reach the end of their natural range up to two levels earlier. For each level above first, add 0.5/1.2/2.3/3 HP for minions, standard enemies, elites and Keepers respectively, rounding down after multiplication. Every two levels add one attack and damage, every four add one armor class. Keepers add their resulting HP times the extra company percentage points divided by 90, rounded down. From level 5 an eligible foe has a 30% chance of its authored variant. Armored adds two armor class. Frenzied adds three strike damage at half HP or below. Cover gives another foe three armor class until it acts. A healer can Mend twice. Split Shot spends three Focus for 2d8 against a pair. Pinning Volley trades damage for control.

Glass Garden and Drowned Archive place the writ and altar independently on reachable upper and lower routes. Signs give the next open direction. Successful local aid can substitute for reading the writ on current boards. Failed aid leaves the writ accessible. Parley at the altar for encounter XP. Only a contract listing the accord as an alternative pays for it. The keeper departs with its loot. Killing the keeper instead preserves the rare drop. Cleared rooms retain the fallen enemy identity. See [controls](../playing.md#keeper-contracts).

Helping the Gardeners or Boatmen requires the family's clue technique on the upper floor. The attempt is shared by the party. Success neutralizes the corresponding hazard. Only completing the contract and extracting awards the additional 10 XP and records one favor with that community. The board and subsequent greetings reflect past help. Favors belong to the player.

The two highest offers on new boards shift one tier at level 10 and another at 15. Dire and Mythic contracts offer 56 and 80 gold respectively. From Deadly a company at 160% or above can trigger one wave of up to two reinforcements when the keeper survives at half HP or below and slots are available. They act from the next round. The cap remains four. On previously issued offers the crypt survey requires visiting all but one room and returning to the entrance. The warren patrol requires winning a fight and leaving only the keeper. Either family also accepts a keeper kill.

On Dire and Mythic, eligible patrols can spend spare points on an elite escort. Only Mythic allows a second elite beside an elite lead. The Director then favors new escorts and distinct roles. Summons must qualify at the contract level. The Bell Widow starts calling Silk Echo at level three. From Hard at 160% or higher, a multi-foe patrol lead or keeper escort gains four armor and queues a heavy strike through the existing rally forecast. Defend blocks it.

At threat 3 and above, half of rare rolls in families with advanced loot use that pool. Orla stocks one of each per player. Wirewalker Grips cost 140, Derrick Harness 260, Apothecary Mantle 360 and Cantor Mask 480 gold. Each sells for 25. The ordinary resale rule remains half price rounded down.

### Resolution and rewards

Direct negotiations always have a witness. Audits name the subject of the report. A cordon secures a perimeter without implying rescue or recovery. The job can now appear deeper along an open route. [Placement and authoring](dungeon-master.md) describe the weights.

The server filters attempted actions before projecting eligible interactions. A successful Help or Persuade closes rival approaches except for an outstanding direct negotiation. Threats close cooperation. A failed Secure leaves Force as the remaining intervention. Proof for an audit or safety for a cordon reopens a failed Resolve without a roll. Other bonuses cannot restore a spent attempt. Forced completion forfeits the prize and bonus and has its own receipt.

The [Director](dungeon-master.md) combines a case with a cause, objective, proof route and optional sites. A lead with a matching background can obtain proof by talking. The lead's inclusive check modifier combines attribute, training, gear and path effects with applicable specialty, trait and exhaustion adjustments. Overlapping specialties count once. Rerolls and assistance remain separate dice.

For new offers the named assignment alone earns the bounty. A successful audit establishes evidence, a cordon secures the perimeter and a direct mission completes its stated outcome. A negotiated agreement can also come through persuasion. Previously issued offers retain their listed alternatives in order after the assignment itself (Keeper, accord, survey, patrol). The receipt records unfinished work. Force on the job raises alarm and forfeits its bonus gold and prize. Force on a danger applies that site's effect. Both cost one HP and inflict fever. A standing ally can stabilize the lead.

Unsecured dangers now include the crypt. At four distinct rooms or on alarm, mixed ordinary formations from threat 2 can open with up to two armored foes preparing interruptible heavy attacks. Safety gives new enemies −1 initiative and avoids this extra defense. Standing friendly witnesses may earn a keeper-free referral. The next guide offers proof on Talk and opens optional routes. The private record stays bounded. Older boards keep their release rules.
