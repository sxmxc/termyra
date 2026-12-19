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

The [play policy](../../content/play/progression.json) pins cumulative thresholds, class features and specialization benefits with each release. Encounters pay 12 XP on victory. Significant discoveries and successful techniques pay 6 once per object. Completion pays 50, 80, 115 or 155 XP by tier on extraction. Rescued companies retain earned encounter and discovery XP. Active members receive the total and each reserve gets half rounded down once per settlement. New prospects inherit the founder’s settled XP at generation and advance automatically through level three if eligible. Subsequent choices belong to the player.

At safety, advance one level at a time. Class training improves weapon, ability, defense or health at levels 2, 7, 13 and 19. At 4, 8, 12, 16 and 19 increase one attribute by two up to 20. Constitution adjustments apply across earned levels. Choose one of three class paths at level five. The path grants its initial combat feature and +2 to a skill. It grants its secondary feature at 10, a further +2 to the skill at 15 and the initial feature again at 20. Existing creation traits remain unchanged.

## Recovery

The initial [recovery rules](../playing.md#recovery) make party stabilization, retreat and trap damage carry consequences. The fatal companion threshold is pinned with the play policy. Apply it only to Hardcore at settlement. Permanent founder death archives the company intact. A Normal rescue revives incapacitated members before another departure.

### Keeper contracts

The board compares each fixed threat against one tier per four founder levels beyond first plus one per two deployed companions, capped at three. The suggested tier changes advice only. Threat adds 0/1/3/6 to enemy attacks, 0/1/2/4 to damage and 0/8/20/28 HP to the keeper. Each companion adds six keeper HP. These values are fixed at contact and survive escape.

In Glass Garden and Drowned Archive the optional writ is above a stair to the lower altar. Read it and parley there to resolve the objective for encounter XP and eligibility for the completion payment. The keeper departs with its loot. Killing the keeper instead preserves the rare drop. Cleared rooms retain the fallen enemy identity. See [controls](../playing.md#keeper-contracts).

Helping the Gardeners or Boatmen requires the family's entry clue technique. The attempt is shared by the party. Success neutralizes the corresponding hazard. Only completing the contract and extracting awards the additional 10 XP and records one favor with that community. The board and subsequent greetings reflect past help. Favors belong to the founder.
