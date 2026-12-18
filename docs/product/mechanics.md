# P4 mechanics

The owner authorized P4-A through P4-F. The [roadmap](../roadmap.md) governs delivery. The earlier discussion below is historical wherever it differs from this decision.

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

## Historical discussion

## Starting point

P3 already uses Strength, Dexterity, Constitution, Intelligence, Wisdom and Charisma. Retain the 27-point purchase, 8–15 base, distinct +2/+1, starting maximum 17, natural cap 20 and floor((score − 10) / 2). Preserve the approved skill mappings and rank bonuses +0/+2/+4/+6. Equipment training and abilities are distinct. Do not reinterpret descriptive grants as effects. One permanent class, level 1 start, specialization at 5 and initial cap 20 stand.

The direction is d20-inspired, with meaningful checks, structured classes, full party control, turn-based JRPG-style combat, manageable conditions and persistent consequences. No wholesale tabletop ruleset. All simulation must be deterministic, version-compatible, server-authoritative and independent of UI, social traffic and wall time.

## Recommended discussion order

1. **What should uncertainty feel like?** Decide which choices deserve a roll and how failure changes the available paths. Approve the dice and check vocabulary together.
2. **What must replay reproduce?** Walk an interrupted check and a rejected request. Approve the persistence and randomness guarantees and compatibility commitment.
3. **What defines an actor?** Walk two P3 builds with different training. Set boundaries for derived statistics, resources and temporary versus permanent changes.
4. **How do consequences persist?** Trace one condition from exploration to recovery and one failed encounter under each preset. Agree on effect scope and defer content-specific numbers.
5. **Will the foundations support the party?** Walk a peaceful route and a battle. Decide which capabilities P4 actually needs. Review the acceptance examples and explicitly authorize a bounded increment.

In the tables **Gate** means resolve before beginning P4. Later milestones indicate when a choice is needed. A later choice cannot be silently implemented as part of a foundation.

## 1. Dice and resolution

| Decision and reason | Constraints and options | Recommended direction | Dependency and timing |
| --- | --- | --- | --- |
| D1. When to roll and how to express a roll | Meaningful uncertainty only. Fixed die lists simplify validation. Bounded NdS with a signed modifier offers authoring flexibility. General expressions add complexity and unsafe arithmetic. | Compare a small bounded grammar against structured dice fields. Prefer parsing at the content boundary and returning individual results, modifier contributions and total. Agree count, side, sign, whitespace and overflow limits. | Gate. Sets input and rejection contract for all checks. |
| D2. Skill checks, difficulty classes and ties | Preserve d20 direction and existing modifiers and ranks. Fixed difficulty is explainable. Contextual targets adapt to conditions but complicate previews. | Trial a d20 plus approved contributions against an explicit target. Specify equality, prohibited actions, automatic outcomes and what players know before committing. Keep content difficulty bands for P8. | Gate after D1 and P3 baseline. |
| D3. Advantage, disadvantage and opposed checks | Extra dice and selection are visible but consume extra draws. Flat adjustments use fewer draws. Active opposition adds variance compared with a passive defense. | Compare best/worst of two against flat changes. Prefer a single source of advantage per side with explicit cancellation if adopted. Start with passive opposition unless two active rolls tell a better story. Decide ties and draw order. | Gate after D2 for inclusion or deferral. Detailed opposed uses before P9. |
| D4. Criticals, degrees and saves | Binary outcomes minimize branches. Critical failure, failure, partial, success and critical success require authored consequences. Natural faces and margins reward different builds. Saves may share checks or use separate defenses. | Start with meaningful binary results and explicit alternate routes. Compare natural faces and margins on high-skill characters. Reuse the check contract for saves where applicable. Specify whether criticals can override impossible actions. | Gate after D2–D3 for outcome vocabulary. Save categories and critical effects before P9–P10. |

Candidate examples from earlier proposals include 1d4, 1d6, 1d8, 1d10, 1d12, 1d20, 1d100, 2d6, 3d8+4 and 2d10-2. They are discussion inputs. Compare malformed syntax, zero quantities, excessive sides and overflow without consuming randomness.

## 2. Randomness, saving and replay

| Decision and reason | Constraints and options | Recommended direction | Dependency and timing |
| --- | --- | --- | --- |
| R1. Algorithm, seed and sampling | A seed alone cannot reproduce a changed algorithm or draw sequence. A pinned portable generator supports compact saves. Recording every draw improves diagnostics at storage cost. | Choose a specified versioned algorithm with unbiased bounded draws, defined seed encoding, stable ordering and known-answer sequences. Keep security tokens separate. | Gate after D1. Agree compatibility lifetime before selecting a dependency. |
| R2. Independent domains | Cosmetic choices cannot affect simulation. One gameplay stream is simpler but couples generation to combat. Multiple streams require stable identities and more saved state. | Separate presentation completely. Compare independent generation and action streams. Define derivation, ordering and saved continuation for each adopted domain. Keep public daily seeds separate from private security state. | Gate after R1. Confirm generator boundaries at P8. |
| R3. Resume, replay and releases | Replaying the entire transcript simplifies audit but slows restoration. Snapshots alone lose causality. Rejections, retries and disconnects must preserve authoritative state. | Retain initial state, seed, generator, engine, ruleset and content versions, ordered accepted commands, events where needed and resumable state including RNG. Compare checkpoint resume with uninterrupted play. Fail closed on missing releases. | Gate after R1–R2 for the engine contract. P8 for storage, migration and retention policy. |

## 3. Actors and derived statistics

| Decision and reason | Constraints and options | Recommended direction | Dependency and timing |
| --- | --- | --- | --- |
| A1. Modifier order, limits and recalculation | P3 purchase, caps, floor formula and ranks remain binding. Recompute from sources for clarity or cache derived values with invalidation risk. Equipment and effects may interact with caps. | Recompute from identified base, permanent, equipment and temporary sources at defined boundaries. Decide cap exceptions, rounding, removal order and current-versus-maximum changes. Preserve provenance. | Gate after D2. Specific item exceptions at P7. |
| A2. Health, defense and initiative | Health, mana and stamina are intended. Fixed class profiles ease prediction. Attribute scaling increases build impact and risks runaway combinations. Avoid conflating avoidance, mitigation and saves. | Decide which derived values exist in P4. Compare class baselines plus attributes with purely derived values. Test resource bounds and initiative ties independently of UI. | Gate on scope after A1. Recovery values by P7, combat formulas by P10. |
| A3. Class resources, progression and specialization | Permanent class and unlock levels are approved. A shared resource model simplifies display. Class-specific pools enable distinct decisions but increase content and balance work. | Review play style, primary and secondary guidance, resource identity and ability costs by class. Reuse common resources where suitable. Keep future grants inactive until effects are approved. | DESIGN-01 after A2. Gate on resource representation only. P10 abilities and P11 advancement, respec and specialization effects. |
| A4. Skills, proficiency and knowledge | Preserve rank contributions and grant sources. Training may permit an action or improve a check. Treating every restriction as a numeric bonus erases equipment rules. | Distinguish permission from roll contribution. Review skill descriptions, item categories, background knowledge and pending racial and trait capabilities before activation. | Gate on distinction after D2. P7 equipment, P9 environment and knowledge. |

## 4. Effects and recovery

| Decision and reason | Constraints and options | Recommended direction | Dependency and timing |
| --- | --- | --- | --- |
| E1. Temporary buffs, debuffs and persistent conditions | Action-driven time excludes offline expiry. Single-use flags are simple. Event-based duration supports turns, encounters and deliberate rest but needs precise ordering. | Define source, target, scope and expiry event. Agree whether repeated applications replace, refresh, stack or conflict, with deterministic tie breaking and explicit caps. | Gate after A1 and R3 for lifecycle scope. P9–P10 for duration numbers and combat timing. |
| E2. Damage, resistance, immunity and healing | P3 includes descriptive resistances. Typed damage supports equipment and class choices. Flat mitigation and proportional mitigation behave differently on small hits. | Decide operation order, immunity precedence, minimum damage, rounding and overheal behavior through examples. Prefer a small typed vocabulary and source-visible results. | After A2 and E1. Before first damaging or healing action in P7, P9 or P10. |
| E3. Injury, disease, exhaustion and recovery | Persistent consequences should be legible without excessive maintenance. Individual tracks add variety and bookkeeping. Simple conditions can share removal rules. | Start with a limited set of meaningful conditions. Compare explicit room recovery with item or action recovery. Decide rest costs, amounts, calendars and durations only when needed. | After E1–E2. P7 recovery and P9 environmental effects. |
| E4. Failure, death and companion consequences | Named presets govern Normal recovery and permanent Hardcore character archival. Immediate defeat and staged incapacitation create different rescue opportunities. Companion mortality is open. | Separate incapacity, end of encounter and final settlement. Compare withdrawal, partial completion, loss and safe destination examples under both presets. Never revive a permanently dead Hardcore character. | After E2–E3. Decide before lethal routes, no later than P10–P11. |

## 5. Party and future systems

| Decision and reason | Constraints and options | Recommended direction | Dependency and timing |
| --- | --- | --- | --- |
| F1. Company and equipment | Private persistent companions share actor mechanics. Fixed limits ease presentation. Flexible limits require overflow and reserve handling. Individual gear creates custody questions. | Reconcile the [P3 baseline](gameplay.md#companions) with recruitment, costs, refresh, reserve management, upkeep, loyalty, XP and mortality. Preserve solo play and founder ownership. | After A1–A4. P6 membership, P7 equipment, P11 consequences. |
| F2. Game master, environments and content | Authored and generated layouts share a validated engine. Unrestricted branching increases variety and solvability risk. Curated modular objectives bound testing. | Discuss composable objectives, conditional encounters, narrative alternatives and reproducible environmental checks. Specify release compatibility and failed-generation behavior before choosing algorithms. | After D4, R3 and F1. Major P8 owner review, P9 actions. |
| F3. Turn order, movement and targeting | Party control and compact terminal presentation are binding. Rounds or individual initiative change predictability. Abstract rows, ranges or a grid change targeting and movement cost. | Compare readable turn queues and ordered rounds with stable ties. Start comparisons with abstract targets and add positioning only for a meaningful choice. Explore implications for hazards and equipment. | Gate only if P4 commits spatial or initiative assumptions. Otherwise P9–P10 after A2 and F2. |
| F4. Action economy, enemy decisions and battle display | The player controls the whole party. One action is readable. Multiple actions, reactions or optional tactics add depth and latency. Scripted priorities and weighted enemy choices need different replay evidence. | Compare concise JRPG turn menus, explicit targets, costs and feedback. Favor explainable legal enemy choices. Compare fixed-seed fights against roughly two to four ordinary rounds without a forced end. | P10 after F3, A3, E1–E4. Review equipment and ability interactions together. |
| F5. Simulation and balance | Identical inputs must replay. A handful of transcripts explain edge cases. Seed corpora reveal outliers but need agreed target ranges. | Keep readable examples plus headless distribution checks. Compare training, party compositions, peaceful routes, duration, resource use and failure rates by version. Record outliers for owner review. | Gate on deterministic examples after R3. P8–P14 for scenario coverage and balance targets. |

## Approval checkpoint

The owner authorized implementation. See the approved scope at the top of this register.
