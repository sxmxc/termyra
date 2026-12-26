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
| P8 | [Content Expansion, Hardening and Release Preparation](#p8--content-expansion-hardening-and-release-preparation) | P8-01–03 closed, [P8-04](#p8-04--alpha-beta-and-stable-release) open |

See [deferred work](../TODO.md#deferred-work) for community features and challenges.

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

P8 is the final planned development milestone before 1.0. Build on the accepted game so that a company can grow into its strongest abilities, reach a satisfying conclusion and still find reasons to take another job. Starting again with a different class or making different commitments should change the experience. The four deliverables below define the full scope. [P8-04](../TODO.md#p8--content-expansion-hardening-and-release-preparation) remains open. Stable publication requires verified prerequisites and owner approval.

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

### P8-04 — Alpha, beta and stable release

P8-04 remains open through stable release. Major feature scope is frozen. Preserve the accepted, setting-independent v36 engine and [Dungeon Master architecture](decisions/002-content.md#current-construction-boundary) at `de3d774` and [existing player data](#player-data-throughout-p8). Local preparation grants no publication or deployment authority.

#### 1.0.0-alpha.1 — Complete

The owner accepted the integrated baseline and comprehensive independent evaluation of `f74382e27ed0`. Preserve the original reports, journals, diagnostics and captures under `artifacts/playtest/termyra-playtest-alpha-1/`. P7 and earlier acceptances stand. The findings guide the remaining alpha work. Acceptance leaves the defects and quality concerns open for correction.

Two independent AI playtesters reached level 20 naturally on Normal, finished the main campaign and continued after homecoming. One also completed the Rogue campaign. Both chose the same main ending. A separate newcomer chose private hearings after remembering a worker who wanted to stay. The campaign sustained decisions across chapters, from protecting names to deciding who could refuse a shift. Against the surviving P7 summaries, the writing and path to completion improved. Both playtesters rated narrative and worldbuilding 9/10, economy 5/10 and willingness to continue 6/10. These are individual judgments from instances of the same model. Human reception remains unknown.

All three readers lost the active lead after The First Cart. Misleading instructions, hidden consequences and stale conversations weakened trust. The client assessment found strong atmosphere alongside broken shortcuts, ambiguous feedback and unreadable compact comparisons. Interrupted sessions sometimes left players unsure whether an action had succeeded. The original disconnects lack evidence of a single cause.

Generated jobs often repeated the same decisions. Returning past an avoided patrol or exploiting a rivalry stood out. Solo attrition mattered, yet developed companies could repeat cheap attacks with little risk. Hired companions proved useful but drew little emotional investment. Training could outpace use of new abilities. Despite buying upgrades, the two playtesters finished with 434 and 510 gold. See the separate [diagnostic baseline](#evaluation-baseline).

#### 1.0.0-alpha.2 — Correctness, continuity and player trust

Correct misleading actions, controls, displayed character levels, clipping and feedback on both clients. Keep campaign leads, visible changes and the costs of decisions clear across expeditions, conversations and returns to saved play. Check the principal and all nine personal campaigns. Respect what the character knows and leave choices and puzzles to the player.

Distinguish active play from idleness, expiry, revocation and network loss. Preserve authorization limits. Rejoin at the last committed state with enough context to check an interrupted command. Require focused regression checks, independent review and connected native and browser play. Reserve balance changes and the comprehensive visual pass for later alphas.

#### 1.0.0-alpha.3 — Gameplay refinement

Judge procedural variety by changes in available information, decisions, risk, consequences and viable strategies. Changing names, prose, layouts or enemy combinations alone is insufficient. Compare repeated negotiations, rescues, auctions and investigations across all five families. Make alternate resolutions discoverable. Examine how inhabitants, sound, pursuit and rivalries create opportunities on the way in and back. Include independent departures in diagnostics and check why players explore without a posting or return after the ending.

Compare solo and developed companies across consecutive encounters, especially at levels 14–20. Examine action economy, resource efficiency and dominant rotations. Preserve viable solo play and avoid blanket health increases. Check whether equipment, rewards and purchases give players competing uses for gold throughout progression. Keep costs meaningful. Give companions room to express personality through participation and contextual reactions. Assess whether advancement leaves time for new abilities and build choices to matter.

#### 1.0.0-alpha.4 — Professional client visual and UX refinement

The `client_developer` leads design, implementation and visual assessment. Preserve the terminal-first dark fantasy identity in both production clients. Review composition, alignment, hierarchy, spacing, density, empty space and stretched panels. Use grouping, borders, separators, terminal emphasis, restrained semantic color, contrast and ASCII art deliberately. Judge narrative readability, dialogue, focus, selection, input feedback, terminology, controls and navigation. Give important decisions and outcomes visual weight. Legibility and unclipped rendering are minimum requirements.

Review complete screens and transitions using actual before-and-after captures from both clients. Prioritize 120×40 and 160×48 terminals, the 80×24 minimum, 1366×768 and 1920×1080 desktop browsers and larger maximized windows. Exercise resizing, keyboard access, monochrome and accessibility settings. Narrow portrait views should degrade gracefully. Keep browser interactions representable in a native terminal. Require independent review and actual play by the `playtester`, including focused verification of the remaining alpha changes before recommending beta.

#### 1.0.0-beta.x — Stabilization

Freeze features and content. Verify security, authorization, social safety, performance, concurrency, reliability and recovery. Rehearse populated upgrades, backups, restoration and rollback. Demonstrate installation, packaging, independent service replacement, monitoring, operational tooling and deployment readiness. Use actual supported systems and controlled external infrastructure for platform and network checks, including OPS-01 and OPS-02.

#### 1.0.0 — Stable release

Meet the [remaining prerequisites](../TODO.md#release-prerequisites) and confirm supported compatibility and upgrade commitments. Record measured results, known limits and actual platform and hosted evidence. Obtain explicit owner approval for stable publication. External release work, tagging and production deployment each require separate authorization. The planned sequence goes directly from beta to stable.

#### Evaluation baseline

Compared with v36 at `de3d774`, the initial alpha kept all 2,000 sampled postings and room coordinates in `just analyze adventures 500`. In 341 layouts an unrelated quest had forced patrols into an otherwise quiet draw. After the correction, 576 of 636 simulated routes finished, up from 558. Both XP and gold matched on 524 routes. In `just analyze combat`, 570 cases no longer reached contact. All 20,551 fights played in both builds had the same win or loss result. The independent evaluation also found quiet routes in connected play.

In the pre-evaluation combat sample, level-20 solo follow-up wins were 47/126 focused, 79/128 area and 64/127 tactical. Controlled builds covered 135 path improvements and both advanced directions. These are headless comparisons. Connected testing covered one settlement and used arranged experience for late training. The play 26 upgrade included a personal expedition and pending advancement.

Traces across seven mandates and nine classes ended Chapter III at level 11 directly, 12–13 with spaced personal work and 13–14 with concentrated work. Buying the first affordable fitting consignment measures availability and remaining funds. The independent journals document what players actually chose to buy.

At `f74382e27ed0`, `just analyze adventures 10000` sampled 40,000 postings. All 3,832 negotiations linked two targets to a document and all 5,083 rescues used an obstacle. Even extended exploration started from a posting. The separate connected field run included free visits and posted work in all five families. In `just analyze combat`, level-20 solo victories against a guardian after a patrol were 46/118 focused, 71/118 area and 61/118 tactical. Duos and parties of four each won 118/118 under every policy. The earlier sample had different contact counts. Compare like populations before drawing conclusions about balance.

### Player data throughout P8

Preserve account identities, characters, progression, companions, inventory, decisions, completed campaigns and active adventures across gameplay and content changes. Routine realm resets are excluded. Prefer [compatible additions](decisions/002-content.md) and established version checks. When persistent structures must change, provide a migration or coordinated upgrade. Keep validation strict and avoid permanent adapters. Discuss any change that cannot reasonably preserve legitimate data with the owner and obtain approval before implementation.

Use representative populated copies of previous installations to verify upgrade, restart, resume, recovery and [rollback](src/content/docs/hosting/updates.md#independent-updates). Replay saved commands from compatible earlier releases. Check trust state, issued adventures, saved choices and rewards across transitions.

### Evidence and closure

Use existing automated checks, connected journeys and [deterministic diagnostics](src/content/docs/development/commands.md#just-analyze) throughout. Compare like samples before and after changes with `just analyze adventures` and `just analyze combat` where relevant. Record coverage and limitations. Simulated victories measure mechanical outcomes only.

Separate independent AI judgments, available human feedback and automated results. Agree measurable expectations with the owner before judging readiness, including balance bands, accessible journeys, supported platforms and versions, workloads, concurrency, response times, upgrade paths, recovery time, data integrity and rollback criteria.

Close against agreed behavior, demonstrated functionality and concrete release criteria. Correct confirmed defects and verify each fix directly. Scores, content quotas and optional refinements cannot move the acceptance threshold. No new test framework or recurring broad independent reviews are required.

### Scope boundary

The Tin Bell remains the only playable hub. Exclude other towns, open-world travel, multiplayer expeditions, guilds, expanded community features, daily challenges and public leaderboards. Keep [deferred work](../TODO.md#deferred-work) separate. No additional classes, levels above 20, prestige progression, full crafting, durability, mandatory upkeep, arbitrary fees, extra currencies, companion relationship simulation, independent player summons or persistent alternate forms. Endless content, progression and engagement are outside the 1.0 goal.

Retain versioned content, authoritative deterministic rules, shared client presentation and transactional persistence. Exclude another procedural Dungeon Master replacement, general documentation overhaul and unrelated redesigns. Avoid hardcoded story, character, equipment or encounter cases and speculative frameworks. Leave new creative ideas outside P8.
