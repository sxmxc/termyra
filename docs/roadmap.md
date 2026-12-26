# Roadmap

[Backlog](../TODO.md) owns status and stable IDs. [Product requirements](product/requirements.md) define approved behavior.

| Milestone | Player or engineering outcome | Stable tasks |
| --- | --- | --- |
| P0 | Repository, reproducible checks and PostgreSQL | P0-01–02 |
| P1 | Connectivity, protocol compatibility and resilient clients | P1-01–04 |
| P2 | Global accounts, protected authentication and authorized realm choice | P2-01–10 |
| P3 | Headless creation rules, content, persistent character, founder, starting equipment and both management clients | P3-01–13 including lettered increments |
| P4 | Complete playable RPG from private company recruitment through manual expeditions, trade, advancement, settlement and repeat departure on both clients | Accepted |
| P5 | [Dynamic adventures and itemization](product/requirements.md#dynamic-adventures-and-itemization) | Closed |
| DIST-01 | Distribution and Self-Hosting | Engineering complete |
| P6 | RPG Depth and Player Experience | Accepted under conditional authorization |
| P7 | Campaigns, Class Identity and Company Progression | P7-01–07 accepted and closed |
| P8 | [Content Expansion, Hardening and Release Preparation](#p8--content-expansion-hardening-and-release-preparation) | P8-01–04 |

Older task references map P10-01 to community, P12-01 to challenges and P13-01 to [release readiness](../TODO.md#release-prerequisites).

## Acceptance across milestones

For every player-facing increment the realm derives owner, realm, current lease and controlling epoch from trusted state. Persist authorized changes atomically with deduplication before acknowledgment. Recover after lost replies and restart. Reject stale, cross-owner and invalid commands without changing state or RNG. Keep the headless engine deterministic and independent of transport, accounts, storage, rendering and clocks.

Use bounded versioned semantic requests and events, stable errors and safe retries. Verify compatibility, account request generation and the shared decoder on both targets for wire changes. The CLI must expose actions and feedback by keyboard in narrow and normal terminals. The browser must provide semantic controls, focus, zoom and safe text rendering. Both restore context, distinguish unavailable actions and preserve unrelated drafts. Exercise success, interruption, rejection and retry at the affected boundary, including concurrent writes and restart where applicable. Maintain authoring instructions and verify current saves against their pinned content. Apply [impact tiers](src/content/docs/development/testing.md), security, observability, backup, portability and independent deployment throughout.

## Closed work

P0–P3 and the engineering consolidation are complete. The owner accepted the interface checkpoints through 927463b and the integrated RPG at 72f5f5b. Dynamic adventures and itemization closed under conditional authorization at b537d23. Distribution engineering is complete. The owner confirmed Windows and Linux operation without specifying architecture or install method. Publication still requires separate approval.

The independent P5 evaluation at fcdaa63 also scored 6/10 across 15 starts. Five extra outings probed specific issues. The seven-start corrective replay supported closure. It was shorter, used arranged progression and received no score. Preserve the comparison against the P4 baseline in artifacts/playtest/report.md (6/10 across 15 starts). Compare observed repetition, narrative coherence, discovery and willingness to replay through actual decisions and outcomes. Seed counts and catalogue size alone cannot establish improvement.

## P6 · RPG Depth and Player Experience

The owner accepted the opening mechanics at 38cab74 and conditionally authorized closure after focused verification of interactions, patrols, protection, narration, assignment exposure and presentation. Acceptance covers playback, settings, terminology, comparisons, companion management, advancement, native Quit and Remember Me, version visibility, editorial compatibility, rebuilds and timing hygiene.

The independent V20 evaluation of 5edf92514c80 recorded 16 completions and four withdrawals. Its HOLD cited opaque alternatives and repeated patrols. Entertainment scored 6/10, replayability and willingness to continue 5/10 each, economy and command discovery 4/10 each. The corrective checks carry no new score.

## P7 · Campaigns, Class Identity and Company Progression

The owner accepted the foundation, six permanent Tin Bell inhabitants (P7-01), the opening of The Roads Below and The Inheritance (P7-02), contract sources and procedural work (P7-03) and advancement through level twenty (P7-04 at 54dbc33). P7-05–07 completed equipment, five chapters, nine class campaigns and continued company play. See the [approved requirements](product/requirements.md#campaigns-and-company-progression) and [canon](design/narrative/README.md).

### Engineering acceptance

The [common guarantees](#acceptance-across-milestones) apply across P7. On both clients trace contrasting choices through settlement, interruption, restart and a later encounter. Verify that a different character at the same inn sees only their own results. Demonstrate a route through the main story for every founder, continued ordinary work at the cap and the correct Normal and Hardcore outcomes. Check each ending’s prerequisites and compatible combinations against saved facts. Keep versioned authoring examples and validation failures reproducible.

### Independent evaluation

An independent AI evaluator played revision `5e2a9abdb6c5` on native and browser clients, including cross-client continuation. Across all five dungeon families the evaluator started 26 expeditions, completed 25 and had one rescue. Two distinct main campaign conclusions both came at level nine. Three personal campaigns reached conclusions. The roster failure prevented connected evaluation beyond level thirteen.

Scores out of ten were entertainment 8, narrative 8, character identity 9, worldbuilding 9, player agency 8, combat 8, economy 5 and willingness to continue 6. These judgments describe that evaluator’s play. Automated [diagnostics](src/content/docs/development/testing.md) measure mechanical outcomes separately. Neither provides human playtest data. Preserve the original evidence under `artifacts/playtest/termyra-playtest-p7-final/`.

The owner closed P7 after the independent gameplay evaluation and V28 source review. The [P8 backlog](../TODO.md#p8--content-expansion-hardening-and-release-preparation) carries forward the findings on pacing, replay, spending and usability. No entertainment score gates closure.

## Deferred community and challenges

P10-01 and P12-01 retain their identities outside P8. Reporting and moderation for existing social play remain [release prerequisites](../TODO.md#release-prerequisites).

Tavern presence, realm chat, whispers and mute are implemented under [Social v1](src/content/docs/development/architecture.md). Before expansion, review visibility, channels, reporting, moderation and retention. Reassess delivery architecture. The realm authorizes location membership, bounds queues and rates, expires revoked presence and stores only approved records. Keep messages separate from gameplay commands. Use authorized home state for Tavern participation and validate displayed text. No engine or RNG changes.

In both clients opt into chat, identify participating players, hide it and continue private play. Test multiple owners, departure, return and independent realms, revocation, slow consumers, malicious text, outage and reconnect. No focus theft, creation interruption, cross-realm disclosure or lost gameplay turns. Guilds need separate approval.

Before implementing daily challenges, approve daily seed windows, eligibility, scoring, tie handling, disclosures and privacy. Pin challenge content and rule versions. Reuse engine replay. The server verifies outcomes, persists scoped history and deduplicates submissions. Expose private detail separately from public standings.

On both clients browse history and compare an eligible daily result. Test window boundaries, duplicate delivery, fairness across compatible seeds and privacy. Operational windows never simulate a player’s turns.

## P8 · Content Expansion, Hardening and Release Preparation

P8 is the final planned development milestone before 1.0. Build on the accepted game so that a company can grow into its strongest abilities, reach a satisfying conclusion and still find reasons to take another job. Starting again with a different class or making different commitments should change the experience. The [four deliverables](../TODO.md#p8--content-expansion-hardening-and-release-preparation) below define the full scope. Release remains subject to verified prerequisites and owner approval.

### What P7 showed

Compared with the P6 overhaul review, the [independent AI evaluation](#independent-evaluation) rated entertainment 6 → 8, narrative 5 → 8, character identity 7 → 9, agency 6 → 8 and combat 7 → 8 out of ten. Economy reached only 5 and willingness to continue 6. The evaluator valued tactical counterplay, companion rescues, equipment finds and decisions with lasting consequences, and wanted to try another class.

Both founders entered the level-17 finale at level 8 and reached different conclusions at 9. The evaluator reached level 13, leaving levels 14–20 untested in extended connected play. The three personal stories played gave the characters distinct identities but shared a short structure. Repeated jobs lost their appeal after the ending. The Warlock accumulated 428 gold without buying an equipment upgrade. Routine advancement confirmations, inventory handling, conversation navigation and unintended inputs interrupted play.

These observations guide priorities. The reviews involved different characters and conditions, and the scores cannot predict human enjoyment. All seven confirmed P7 defects were corrected. P7 remains closed.

### P8-01 — Campaign expansion and progression

The owner accepted and closed P8-01 after independent review of play 26, including its architecture, persistent field work, conditional routes, later consequences, playable crossing and homecoming.

The owner accepted and closed the Opening and Lastbridge narrative rewrite at v34.

[The Roads Below](design/narrative/roads-below.md) now has nineteen authored expeditions. Preserve the [canon](design/narrative/README.md), identities, existing decisions, five chapters, five resolutions and supported combinations. Use the following P8 pacing estimates in place of the earlier chapter ranges for planning. Neither expedition count nor level determines access or acceptance.

| Chapter | Approximate levels |
| --- | --- |
| I · An Empty Chair | 1–4 |
| II · The People Below | 4–8 |
| III · The Names of the Dead | 8–12 |
| IV · The Betrayal | 12–16 |
| V · The Price of Daylight | 16–20 |

Between existing events, let recurring characters and Tin Bell regulars respond to earlier promises, losses and discoveries. Change who helps, which routes open and what later decisions cost. Use existing dialogue, quests and adventures to reward exploration, skills, equipment, companion expertise and tactical combat.

The nine [personal campaigns](design/narrative/class-campaigns.md) have twenty-five dedicated expeditions. Carry its consequences through later levels, varying the rhythm and form of each story through existing class mechanics.

| Player class | Creative direction |
| --- | --- |
| Warrior | Whom to protect when command and military obligations conflict |
| Paladin | Sanctuary, oaths and competing duties |
| Ranger | Tracking migrations and interpreting changing terrain |
| Cleric | Healing, burial customs and spiritual obligations |
| Druid | Natural systems that sustain competing needs |
| Bard | Performance, reputation and who owns a story |
| Rogue | Infiltration, deception and whose interests access serves |
| Mage | Experimentation, magical knowledge and responsibility for the results |
| Warlock | Bargains for power, personal sacrifice and obligations that return |

Solo and company routes reach levels 16–20 without mandatory procedural work. All five resolutions and both compatible combinations allow continued play.

### P8-02 — Procedural variety, equipment, economy and balance

The owner accepted and closed P8-02 after independent review of play 27. Acceptance covers procedural assignment and employer selection, fewer repeated encounter compositions, campaign-dependent opportunities, five additional inhabitants, equipment generation and optional exploration, rotating forged stock, personal campaign XP and personal adventure improvements. The review includes save compatibility and verification.

Give players reasons to choose a particular employer, family or optional room during and after the campaign. Build on P8-01 decisions in later offers. Tune the existing Director, encounter generation and reusable content across all five families. New inhabitants and enemy combinations should change tactics. Renaming enemies or inflating health adds little variety.

Make desirable equipment easier to pursue while preserving surprise. Explain sources and properties accurately. Give gold competing uses through Orla’s equipment and supplies and existing services throughout progression. Keep rest free and the level cap at 20.

**Acceptance.** Compare complete boards and played expeditions with the baseline. Show more varied assignments and encounters, useful discoveries for different builds and real purchasing trade-offs. Demonstrate multiple viable tactics, resource choices and worthwhile high-threat play at levels 14–20, including advanced specializations, mastery, capstones and fully developed companies, without requiring a grind.

### P8-03 — Player experience, accessibility and social safety

The owner accepted and closed P8-03. See [remaining operational verification](../TODO.md#release-prerequisites).

Carry the visual style of the [Dusk menu](src/content/docs/development/client.md#signed-out-menu) into play with original terminal illustrations and a consistent visual language for rolls, combat and comparisons. Extend the [shared interface](design/interface.md) on both clients so players can follow P8-01 stories in a journal of what they know, judge P8-02 equipment and advance a company without repeated confirmations. Keep recruitment at the tavern, company management in the sheet and storage with the merchant.

The journal has Active, Completed, Discoveries, People and Bestiary tabs. Keep its contents scoped to established character knowledge. Support long, plain-text paragraphs and retain compact navigation. The separate narrative rewrite remains outside this milestone.

Help players find invitations and conversations, act on described objects and manage unwanted gear. Keep choices deliberate and tactical information readable from 80×24 through larger layouts, with or without artwork, motion or color.

Make [current social play](product/requirements.md#optional-social-play) safe to operate. Limit moderation to existing presence, chat and whispers. Accessibility and enforceable safeguards are release requirements independent of community expansion.

**Acceptance.** Compare routine steps before and after on both clients. Demonstrate accessible core journeys with clear focus through resizing and repeated input. Trace a roll to its consequence, a discovery through quest completion and a member’s level choices from preview to applied gains. Show that players can report and block abuse and operators can review, escalate and enforce restrictions without disclosing private information across accounts or realms.

### P8-04 — Production hardening and release readiness

Agree measurable expectations with the owner before judging readiness. Specify balance bands, workloads, concurrency and response times, accessible journeys, supported platform and version combinations, upgrade paths, recovery time, data integrity and rollback criteria. Apply the [release prerequisites](../TODO.md#release-prerequisites) to the integrated game. Use actual supported systems and controlled external infrastructure wherever platform or network behavior matters. Emulation cannot close those checks.

**Acceptance.** Demonstrate that operators can distribute, install, monitor, maintain, independently replace services, upgrade and recover the game with legitimate player data intact. Record measured results, unresolved limits and actual platform and hosted evidence. Keep unmet prerequisites open. External release work, 1.0, tagging, publication and production deployment each require explicit owner authorization.

Use the [expedition architecture](decisions/002-content.md#current-construction-boundary) for the integrated evaluation. Include consecutive visits without a quest, quest targets in the same environments, authored expeditions and pursuit across a save. Compare mechanical choices and perceived consequences across all five families. The engine transition does not reopen P7 or close P8-04.

#### Evaluation baseline

For the next comparison, all 3,832 sampled negotiations shared one structure. Level-20 solo follow-up wins were 47/126 focused, 79/128 area and 64/127 tactical. Controlled builds covered 135 path improvements and both advanced directions. These are headless comparisons. Connected testing covered one settlement and used arranged experience for late training. The play 26 upgrade included a personal expedition and pending advancement.

Traces across seven mandates and nine classes ended Chapter III at level 11 directly, 12–13 with spaced personal work and 13–14 with concentrated work. Buying the first affordable fitting consignment measures availability and remaining funds. Player demand needs independent evaluation.

### Player data throughout P8

Preserve account identities, characters, progression, companions, inventory, decisions, completed campaigns and active adventures across gameplay and content changes. Routine realm resets are excluded. Prefer [compatible additions](decisions/002-content.md) and established version checks. When persistent structures must change, provide a migration or coordinated upgrade. Keep validation strict and avoid permanent adapters. Discuss any change that cannot reasonably preserve legitimate data with the owner and obtain approval before implementation.

Use representative populated copies of previous installations to verify upgrade, restart, resume, recovery and [rollback](src/content/docs/hosting/updates.md#independent-updates). Replay saved commands from compatible earlier releases. Check trust state, issued adventures, saved choices and rewards across transitions.

### Evidence and closure

Use existing automated checks, connected journeys and [deterministic diagnostics](src/content/docs/development/commands.md#just-analyze) throughout. Compare like samples before and after changes with `just analyze adventures` and `just analyze combat` where relevant. Record coverage and limitations. Simulated victories measure mechanical outcomes only.

Once P8-01 through P8-03 are integrated, run one comprehensive independent release-candidate gameplay evaluation under P8-04. Follow natural main and personal progression, contrasting choices and outcomes, solo and company play and connected levels 14–20 through the cap. Assess equipment discovery, purchases, procedural variety and work after the ending. Exercise usability, accessibility and recovery on native and browser clients. Compare with P6 and P7, separating independent AI judgments, available human feedback and automated results.

Close against agreed behavior, demonstrated functionality and concrete release criteria. Correct confirmed defects and verify each fix directly. Scores, content quotas and optional refinements cannot move the acceptance threshold. No new test framework or recurring broad independent reviews are required.

### Scope boundary

The Tin Bell remains the only playable hub. Exclude other towns, open-world travel, multiplayer expeditions, guilds, expanded community features, daily challenges and public leaderboards. Keep [deferred work](../TODO.md#deferred-work) separate. No additional classes, levels above 20, prestige progression, full crafting, durability, mandatory upkeep, arbitrary fees, extra currencies, companion relationship simulation, independent player summons or persistent alternate forms. Endless content, progression and engagement are outside the 1.0 goal.

Retain versioned content, authoritative deterministic rules, shared client presentation and transactional persistence. Exclude another procedural Dungeon Master replacement, general documentation overhaul and unrelated redesigns. Consider a new gameplay capability only when an approved outcome demonstrably requires it and existing systems cannot reasonably deliver it. Avoid hardcoded story, character, equipment or encounter cases and speculative frameworks. Leave new creative ideas outside P8.
