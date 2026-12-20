# P4 mechanics

The owner authorized one integrated P4 milestone. The [roadmap](../roadmap.md) governs delivery.

Use bounded compound dice, floor attribute modifiers, natural score cap 20, level cap 20 and proficiency +2 through +6 every four levels. Training adds proficiency once and expertise twice. Meet the DC to succeed, with exceptional or severe results at margins of +10 or −10. Advantage and disadvantage cancel. A natural 1 misses an attack and a natural 20 doubles damage dice on a hit. No ordinary check can bypass eligibility.

Use maximum hit die plus Constitution at level one and rounded-up average plus Constitution thereafter, minimum one per level. Roll initiative once, breaking ties by Dexterity then stable actor order. Players manually control up to four adventurers in two rows. Solo defeat uses three death save successes or failures. Confirmed Hardcore death is permanent. Normal recovery and stabilization return the solo character at 1 HP without expedition spoils. Initial numbers and content are provisional.

Save format 2 preserves the board and SplitMix64 streams. The pinned gameplay release selects the generator. Rejected commands consume no time, rolls or resources. A failed check consumes its roll and approach. See [authoring](../../content/README.md) for active definitions.

## P4-A6 exploration tuning

Release 3 keeps the three size bands and independent threat tiers. A seeded path grows branches and optional loops. The most distant room by shortest route holds the keeper. Only optional leaves may be locked or hidden. A required key is reachable on the open graph. Resolving a retreat still replaces the board after travel. Leaving immediately is unavailable. Entry pays nothing and opening a secret never pays directly.

Guard count starts at one plus tier plus one per eight rooms beyond five, capped by available ordinary sites. Guarded drops provide 1–5 gold and a possible tonic. The boss also carries a tonic. Early unguarded caches involve a trap or a check. Family data sets cache bounds and trap damage. Extraction retains collected loot. Only completion pays the bounty.

Examination describes physical evidence. Passive Perception compares 10 plus Wisdom modifier and training with each trap's notice target. Search rolls Perception against 10 even on a safe mechanism. Investigation uses Intelligence against 15, reduced to 10 after examination. Disarming uses Sleight of Hand against the trap target. Picking and prayer use DC 10, physical force and moving obstacles use DC 15. The appropriate skill rank and attribute apply once. Failed approaches persist. An altar can heal 2 HP. Family techniques can expose a cache safely or neutralize one hazard type throughout the expedition. The owner accepted the A6 and A7 implementations at 927463b. Sustained balance remains under observation.

## P4-A7 tactical combat

Release 4 offers [four actions per class](../playing.md#tactical-combat) alongside weapons, items, Defend and escape. Ordinary encounters allow up to three foes and bosses up to four. Each actor rolls d20 plus Dexterity modifier. A summon joins next round. Dead actors lose pending turns. A disclosed heal fizzles if its target falls. Committed actions spend their costs even on a miss. Flat healing riders resolve independently. A successful damaging attack starts at 1 or more. Weakness adds half rounded down, resistance halves with a floor of 1, immunity cancels damage and wards absorb last.

Effects refresh. Weaken imposes disadvantage on the next attack, including each independent target roll. Expose lowers AC by 2 for one attack. Mark adds 2 on the next hit, Curse adds 1 and Root cancels a heavy strike. Slow moves the target last next round. Interrupt stops a channel. Guard imposes disadvantage and blocks heavy attacks until the next hero turn. Wards expire then too. Iron Stance counters the first surviving hit for 2. Smoke Veil hinders the next incoming attack. Burn costs 1 HP at two turn ends. Regrowth restores 2 at three turn starts.

Moths distract, sentinels brace before crushing and acolytes heal. An Echo sings to inflict Burn. Scouts can call reinforcements and cooks rally allies. Rats apply pressure while beetles brace. The [boss counters](../playing.md#tactical-combat) reward interrupting, choosing targets and guarding. Flee checks d20 plus Dexterity modifier against 10 plus the highest living foe Dexterity modifier. Success suspends this encounter and spends the main action. Extraction remains a separate exploration decision.

## Advancement

The [play policy](../../content/play/progression.json) pins cumulative thresholds, class features and specialization benefits with each release. Encounters pay 12 XP on victory. Significant discoveries and successful techniques pay 6 once per object. Completion pays 50, 80, 115, 155, 205 or 275 XP by tier on extraction. Rescued companies retain earned encounter and discovery XP. Active members receive the total and each reserve gets half rounded down once per settlement. New prospects inherit the founder’s settled XP at generation and advance automatically through level three if eligible. Subsequent choices belong to the player.

At safety, advance manually or, after path selection, review a recommended batch of at least two earned levels. It spends attribute increases on the class primary first, then Constitution, Dexterity, Strength, Wisdom, Intelligence and Charisma, skipping capped scores. Class training improves weapon, ability, defense or health at levels 2, 7, 13 and 19. At 4, 8, 12, 16 and 19 increase one attribute by two up to 20. Constitution adjustments apply across earned levels. Choose one of three class paths at level five. The path grants its initial combat feature and +2 to a skill. It grants its secondary feature at 10, a further +2 to the skill at 15 and the initial feature again at 20. Existing creation traits remain unchanged.

## Recovery

The initial [recovery rules](../playing.md#recovery) make party stabilization, retreat and trap damage carry consequences. The fatal companion threshold is pinned with the play policy. Apply it only to Hardcore at settlement. Permanent founder death archives the company intact. A Normal rescue revives incapacitated members before another departure.

### Keeper contracts

The board compares each fixed threat against one tier per four founder levels beyond first plus one per two deployed companions, capped at five. The suggested tier changes advice only. Threat adds 0/1/3/6/8/10 to enemy attacks, 0/1/2/4/6/8 to damage and 0/8/20/28/46/68 HP to the keeper. Each companion adds six keeper HP. These values are fixed at contact and survive escape.

In Glass Garden and Drowned Archive the optional writ and altar straddle a stair on release 5. Release 6 places them independently on reachable upper and lower routes. Signs give the next open direction. Successful local aid can substitute for reading the writ on release 6. Failed aid leaves the writ accessible. Parley at the altar to resolve the objective for encounter XP and eligibility for the completion payment. The keeper departs with its loot. Killing the keeper instead preserves the rare drop. Cleared rooms retain the fallen enemy identity. See [controls](../playing.md#keeper-contracts).

Helping the Gardeners or Boatmen requires the family's clue technique on the upper floor. The attempt is shared by the party. Success neutralizes the corresponding hazard. Only completing the contract and extracting awards the additional 10 XP and records one favor with that community. The board and subsequent greetings reflect past help. Favors belong to the founder.

On release 5, newly issued boards shift one tier at level 10 and another at 15. Dire and Mythic contracts offer 56 and 80 gold respectively. At threat 4 or 5 a company with at least two companions can trigger one wave of up to two reinforcements when the keeper survives at half HP or below and slots are available. They act from the next round. The cap remains four. The crypt survey requires visiting all but one room and returning to the entrance. The warren patrol requires winning a fight and leaving only the keeper. Either family also accepts a keeper kill.

Release 6 rotates eligible escorts by seed and avoids repeating the last ordinary composition where another rotation changes it. With at least two active companions from Hard upward, a multi-foe patrol lead or keeper escort gains four armor and queues a heavy strike through the existing rally forecast. Defend blocks it. The one keeper wave becomes eligible from Deadly for those companies. Solo characters and pairs retain the prior pressure rules.

At threat 3 and above, half of rare rolls in families with advanced loot use that pool. Orla stocks one of each per founder. Wirewalker Grips cost 140, Derrick Harness 260, Apothecary Mantle 360 and Cantor Mask 480 gold. Each sells for 25. The ordinary resale rule remains half price rounded down.

## Release 5 techniques

Level one retains the signature and three starting skills. Every promotion raises HP. Class training at 2, 7, 13 and 19 uses the feature below. Guard adds armor, Strike raises weapon power, Spell raises ability power and Vitality adds four maximum HP. Level 3 techniques cost one less at 7 and two less at 14. Level 5 techniques cost one less at 10. Level 11 adds the second advanced class action. Levels 6 and 18 have no dedicated unlock. Level 9 and 17 raise proficiency alongside 5 and 13.

Entries show base cost in the class resource, targets, damage or healing and primary effect. Review the current cost in Abilities. Named actions with a pair target require two living foes.

| Class | Resource | Training | Level 3 | Level 11 |
| --- | --- | --- | --- | --- |
| Warrior | Rage | Guard | Rim Sweep · 2 · pair · d6 Slashing · Weaken | Gate Break · 2 · all · 2d6 Bludgeoning · Interrupt |
| Paladin | Conviction | Vitality | Dawn Chain · 2 · one · 2d6 Radiant · Root | Bell of Oaths · 2 · all · 2d6 Radiant · Expose |
| Ranger | Focus | Strike | Pinning Volley · 2 · pair · d6 Piercing · Root | Rain of Arrows · 2 · all · 2d6 Piercing · Interrupt |
| Cleric | Mana | Spell | Hallow · 2 · self · heal 3 · Ward | Censure · 2 · all · 2d6 Radiant · Interrupt |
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
| Paladin · Devotion | religion · Guard / Vitality | Beacon · 2 · self · heal 5 · Sanctuary | Dawn Vigil · 2 · self · heal 24 · Ward | Ward all allies for 3, rising to 6 at level 20. |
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
| Rogue · Trickster | deception · Spell / Strike | Smoke Image · 2 · self · Veil | Mislead · 2 · all · 4d6 Arcane · Weaken | Veil yourself for two turns. |
| Warlock · Infernal | intimidation · Spell / Strike | Ash Pact · 2 · one · 3d8 Radiant · Expose | Cinder Rain · 2 · all · 4d6 Radiant · Interrupt | Spend up to 3 HP, leaving at least 1. |
| Warlock · Eldritch | arcana · Spell / Guard | Fold Space · 2 · pair · d8 Void · Slow | Event Horizon · 2 · all · 3d8 Void · Entangle | Curse surviving targets on hit. |
| Warlock · Necromancer | religion · Vitality / Spell | Bone Choir · 2 · pair · d6 Void · Leech | Dead March · 2 · all · 4d6 Void · Leech | +5 damage after a foe falls in this encounter. |
| Mage · Elementalist | arcana · Spell / Spell | Hail · 2 · all · d6 Cold · Slow | Whiteout · 2 · all · 4d6 Cold · Entangle | +4 damage before elemental weakness. |
| Mage · Illusionist | deception · Guard / Spell | False Twin · 2 · self · Veil | Mirror Maze · 2 · all · 3d8 Arcane · Slow | Shield the party with a one-turn veil. |
| Mage · Battlemage | engineering · Strike / Spell | Rune Parry · 2 · self · Iron | Spell Edge · 2 · one · 6d8 Slashing · Expose | Add positive weapon power to damage or guard on parry. |

### Release 7 field jobs

The board chooses a compatible case by seeded rotation, preferring IDs outside the last four departures recorded on return, then goals absent from earlier offers. Placement follows open links from the entrance without passing the keeper. Investigations start close by, recoveries use the last reachable site and negotiations put the witness beyond the entrance. Three separate sites support 12 stories, six job types and ten dangers. Normal keeper, survey, patrol and accord routes remain available where applicable. A referral replaces one offer with a job in the same family without the keeper or the older objectives.

Each check consumes one approach per site. The lead uses the named skill and attribute. A trained standing ally can give advantage. A matching racial or background specialty adds two once. Halflings reroll their first failed field check once. Humans retain their extra training choice. Starting traits add their listed paired effects. Pack Mule adds six carrying weight and loses one on checks from the fifth distinct room. Restless and Deep Sleeper exchange initiative for medicine and survival. Iron Memory and Unburdened trade history and investigation against insight and intimidation. Unyielding trades agility for athletics. Field bonuses apply to the three new sites. They confer no general damage resistance, immunity or spellcasting.

Help needs 11, persuasion 13 (8 on referrals), investigation 10 and securing danger 12. Job DC starts at 14, less two for proof, less three for support or referral, plus one for alarm. Successful rescue grants support, containment slows foes, prevention clears alarm and investigation proves the case. Proof or recovery pays six extra gold instead of two. A successful job check produces one equipment prize. Negotiated terms and forced solutions skip the prize. A failed job alerts enemies. Force takes one HP and inflicts fever under the current recovery rules.

| Family | Effects when secured |
| --- | --- |
| Crypt | Silence linked traps or recover one class point |
| Warren | Remove an unseen patrol and its loot or disable linked traps |
| Mine | Clear prior fever or salvage four gold |
| Archive | Salvage four gold or drive off an unseen patrol |
| Glasshouse | Clear prior fever or stop linked traps |

An alarm or a fourth distinct room outside the crypt gives new foes +1 initiative. A secured site overrides this with −1. New summons share contact pressure. Once per enemy, a plain attack can become a known heal for a hurt ally, a brace below one-third health or an alarm against superior numbers. Existing intent, capacity and target rules still apply. Escape preserves the encounter. The job record, recent cases, community favor and special-stock discount are private. Eight receipts retain narrative detail. The discount survives receipt rotation.

### Generated equipment

A family table chooses a base. Material adjusts weight (minimum one) and resale. A separate source draw adds five per threat, six for a patrol, twelve for cache or job and forty for keeper. Scores below 35, 85, 112 and 130 give zero through three affixes respectively. Legendary has four and grants the family keeper bane if missing. A matching authored unique takes priority on keeper, cache or job scores of 90 or more. A rare base pool does not guarantee a rare roll.

The strongest generated skill bonus per skill applies (+1 or +2). Generated weapon, magic and armor bonuses each cap at +1 over the base gear. Repeated banes add damage only once per foe. Cursed armor and magic penalties add together. Natural attributes stay unchanged. Only one affix appears in the short name. Inspection shows the remaining effects. Equipment persists as a keyed unit through extraction, loan, storage, sale and buyback. Ordinary stackable goods keep their existing rules. All thresholds and prices remain provisional.

### Release 9 contracts

Release 9 keeps the [release 8 rules](#release-8-contracts) below. Direct negotiations always have a witness. Audits name the subject of the report. A cordon secures a perimeter without implying rescue or recovery. The job can now appear deeper along an open route. [Placement and authoring](dungeon-master.md) describe the weights.

The server filters attempted actions before offering advice. A successful Help or Persuade closes rival approaches except for an outstanding direct negotiation. Threats close cooperation. A failed Secure leaves Force as the remaining intervention. Proof for an audit or safety for a cordon reopens a failed Resolve without a roll. Other bonuses cannot restore a spent attempt. Forced completion forfeits the prize and bonus and has its own receipt.

### Release 8 contracts

The [Director](dungeon-master.md) combines a case with a cause, objective, proof route and optional sites. A lead with a matching background can obtain proof by talking. The lead's inclusive check modifier combines attribute, training, gear and path effects with applicable specialty, trait and exhaustion adjustments. Overlapping specialties count once. Rerolls and assistance remain separate dice.

The first satisfied condition in priority order determines the current settlement route — solved job, keeper defeat, agreement, survey back at entry or cleared patrols. Only advertised routes apply. A substitute pays the bounty once and leaves the named job optional until departure. The receipt records unfinished work. Force on the job raises alarm and forfeits its bonus gold and prize. Force on a danger applies that site's effect. Both cost one HP and inflict fever. A standing ally can stabilize the lead.

Unsecured dangers now include the crypt. At four distinct rooms or on alarm, mixed ordinary formations from threat 2 can open with up to two armored foes preparing interruptible heavy attacks. Safety gives new enemies −1 initiative and avoids this extra defense. Standing friendly witnesses may earn a keeper-free referral. The next guide offers proof on Talk and opens optional routes. The private record stays bounded. Older boards keep their release rules.
