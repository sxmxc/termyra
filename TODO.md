# Backlog

See the [roadmap](docs/roadmap.md) for dependencies and acceptance gates.

## P8 — Content expansion, hardening and release preparation

### P8-01 — Campaign expansion and progression

- [ ] Expand [The Roads Below](docs/roadmap.md#p8-01--campaign-expansion-and-progression) between existing events. Revisit Tin Bell relationships and vary routes, assistance and later outcomes with saved decisions. Verify all five resolutions and compatible combinations.
- [ ] Develop all nine [personal class campaigns](docs/design/narrative/class-campaigns.md) beyond their opening assignments. Vary structure and use class strengths. Check distinct consequences in subsequent chapters and continued work.
- [ ] Trace solo and company progression by chapter with and without optional work. Check underleveled access, natural advancement toward levels 16–20 and meaningful use of late abilities before settlement.

### P8-02 — Procedural variety, equipment, economy and balance

- [ ] Compare [Director and combat diagnostics](docs/roadmap.md#evidence-and-closure) with connected play. Investigate frequent recoveries and scarce negotiations. Measure eligibility, assignment mix and repeat offers on complete boards including additional employers, referrals and main and personal campaign outcomes.
- [ ] Vary inhabitants, encounter choices and repeated enemy groups within expeditions across all five families. Test tactical alternatives, high-threat resource balance, advanced paths, mastery and capstones with solo and full companies at levels 14–20.
- [ ] Give optional rooms and individual families worthwhile equipment finds for different builds. Verify source guidance, item properties and merchant information against actual availability.
- [ ] Tune Orla’s equipment, supplies and prices against wealth and competing services at early, middle and late levels. Evaluate limited rotating selections from existing equipment generation with the established completion refresh. Compare purchases and unspent gold.

### P8-03 — Player experience, accessibility and social safety

- [ ] Extend the [shared gameplay design](docs/design/gameplay/README.md#shared-language-and-input) with selective illustration in place of its blanket exclusion of artwork. Use the [Dusk menu](docs/engineering/interface.md#signed-out-menu) as the reference for original dark fantasy bestiary and novel illustrations. Aim for woodcut silhouettes, pen-and-ink shading and deliberate negative space on dark grounds. Favor muted steel blue, cyan, bone and parchment with restrained amber, crimson and violet accents.
- [ ] Author illustrations as separate client assets keyed by stable content identities. Replace the [inline emblems](apps/client/src/accounts/view/live.rs) selected by English ability menus. Keep art out of Rust source and lookup independent of display or translated text. Reuse shared Ratatui drawing and animation with ASCII, single-cell Unicode and foreground and background colors. Avoid new frameworks, unnecessary dependencies and separate renderers. Verify art revisions alone need no mechanical catalogue change, save migration or database reset.
- [ ] Give each dungeon family a recognizable landscape and creature style. Illustrate ordinary enemies, elites and all five Keepers across the existing catalogue, sharing bases for statistical variants where appropriate. On large layouts place the opponent illustration beside the enemy list and character or company above the log. Update it on target change. Keep statistics, intent, conditions, initiative, history, actions and targeting visible through playback. Consider larger inspection art and brief skippable Keeper entrances. A full battlefield is unnecessary.
- [ ] Give all nine classes substantial emblems. Reuse them where space permits in class selection, creation review, sheet overview, companion inspection, specialization and advancement.

  | Class | Suggested emblem |
  | --- | --- |
  | Warrior | Battered greatsword and shield |
  | Paladin | Crowned sword with radiant wings |
  | Ranger | Recurved bow, arrow and pine branches |
  | Cleric | Ceremonial censer trailing smoke |
  | Druid | Ancient tree with intertwined roots and antlers |
  | Bard | Lute, feather and ribbon |
  | Rogue | Crossed daggers beneath a hood |
  | Mage | Open grimoire with a suspended crystal |
  | Warlock | Eye within a fractured ritual circle |

- [ ] Match the Tin Bell interior to Dusk’s exterior. Try low beams, hearth, timber furniture, hanging pans, noticeboard, windows and the cracked bell with subtle firelight, smoke or rain. Preserve Services and People, shortcuts, character details, chat, presence and notices. Fit landscapes for Goblin Warrens, Crypt, Abandoned Mine, Glass Garden and Drowned Archive into preparation around contract terms, difficulty, readiness, equipment and departure controls.
- [ ] Base portraits of the six permanent residents and significant recurring characters on their [established descriptions](docs/design/narrative/README.md). Keep speech, actions, responses and scrollable conversation history usable with any portrait missing. Minor speakers can remain text-only.
- [ ] Coordinate occasional opening, chapter and location illustrations with [P8-01](docs/roadmap.md#p8-01--campaign-expansion-and-progression). Consider arrival at Lastbridge, Harrowden, discovering Avarren, the Last Service, the Evacuation Road or the final crossing. Rest, death, Hardcore retirement and exceptional equipment are optional opportunities. Keep settings, routine inventory, confirmations, chat and ordinary rooms free of decorative clutter.
- [ ] Apply [semantic colors](docs/engineering/interface.md#presentation) consistently. Pair green gains, red harm or losses, violet magic and existing resource colors with words or signed values. Align equipment and advancement comparisons. Keep objectives prominent, discoveries and explanations quieter but legible, familiar selection cues intact and consequential decisions distinct. Avoid dashboard panels, badge clutter and long strings of joined facts.
- [ ] Use compact contrasting inline labels for actual die faces in attacks, initiative, exploration and dialogue checks, saving throws, death saves, escape and history. Try subdued violet backgrounds, gold for natural 20 and crimson for natural 1. Use contrasting foregrounds and limit other background fills so rolls stand out. For advantage or disadvantage show both rolls and emphasize the retained face when supplied. Separate face, modifier, total, target AC or DC, outcome and resulting damage, healing or other effect. Preserve Detailed Rolls and existing mechanics. Never invent dice, infer criticals or parse prose for mechanics.
- [ ] Group each actor’s actions, rolls and consequences by turn under distinct round headings. Drop repeated round numbers and keep initiative compact. Distinguish intent, misses, damage, healing, resistance, conditions, interruptions and defeats. Compare concise playback with detailed scrollable history through the result overlay. Preserve attribution, timing, reading position and detail preferences using the existing authoritative events without duplicate event streams or client adjudication.
- [ ] Replace formatted [journal pairs](crates/protocol/src/play.rs) with structured player-visible facts and relationships from campaigns, quests, discoveries and expeditions. Reuse quest state and discovery records without a separate registry or progression system. Never reconstruct links from prose. Compare characters on different paths to rule out hidden choices, unknown facts, future outcomes and scripted solutions.
- [ ] Offer **Active**, **Completed** and **Discoveries** with a selectable list left and details right, switching panes on compact screens without losing position. Group active work by main campaign, personal class story, side quests and other assignments. Show chapter, title, objective, related discoveries, known contacts and places and relevant decisions. For completed work retain purpose, outcome, known consequences and available rewards. Keep discoveries browsable by campaign, quest or subject after completion. Preserve arrival narration and distinct access to expedition history and settlement receipts.
- [ ] Reduce routine company steps within the tabbed sheet. Preserve member switching and link directly to players and companions awaiting advancement, including reserves. Identify whose plan is open, XP progress and earned versus applied levels. Show class emblem, level change, aligned before-and-after statistics, gains and losses. Give new abilities headings and applicable costs, action type, targets, damage, healing, effects and requirements.
- [ ] Review one member’s [pending levels](docs/product/mechanics.md#advancement) together in order with cumulative effects. Separate automatic gains from decisions. Apply an automatic plan in one deliberate action without extra review or confirmation screens. After success give a brief skippable reveal of level, stat and ability gains with results available for review.
- [ ] Replace blind cycling with visible editable alternatives for specialization, mastery, training and other choices. Mark current selections and compare capabilities, costs, benefits and tradeoffs before one deliberate confirmation. Revalidate dependent choices after edits, retaining valid picks and explaining necessary replacements instead of resetting all later selections. Keep progression rules unchanged and all advancement in the shared sheet.
- [ ] Check [P7 usability findings](docs/testing/checks.md#p7-independent-evaluation) against connected play. Surface the supper invitation, visitors and conversations without steering decisions. Shorten returns, restore selection and prevent queued or repeated input from choosing a response. Test reasonable names and actions for described scenery, interactable objects and loot. Streamline selling and storing unwanted gear while keeping wearer, quantity and conditional property triggers clear.
- [ ] Compare routine steps before and after. Use [gallery captures](docs/testing/checks.md#termyra-reference-comparison) and connected native and browser journeys at 80×24 and larger sizes. Use extra space for comparisons and detail. Shrink or omit art first. Verify keyboard-only access, focus and scroll recovery, narrow resizing, browser zoom, readable announcements, contrast, ASCII, reduced color and monochrome. Support reduced motion and a separate artwork toggle. Check missing assets and ensure text alone conveys every essential fact and action.
- [ ] Agree display identity, visibility defaults, channel rules, sanctions, escalation, retention and deletion with the owner. Implement and verify [reporting and moderation](docs/product/gameplay.md#optional-social-play) before wider release. Exercise blocking, private report handling, operator review, communication restrictions and enforcement across isolated accounts and realms.

### P8-04 — Production hardening and release readiness

#### Release prerequisites

- [ ] P13-01 Record agreed [release criteria](docs/roadmap.md#p8-04--production-hardening-and-release-readiness) and verify integrated P8-01–03 content, balance, keyboard access, accessibility and social safety. Record the [independent evaluation](docs/roadmap.md#evidence-and-closure) and focused defect checks. Close OPS-01 and OPS-02 before release.
- [ ] Verify account, authorization and persistence security. Measure concurrent capacity and performance during sustained sessions, independent outages, interrupted commands and reconnects. Investigate combined WSS intermittency if reproduced. Verify actionable monitoring and privacy-safe logs.
- [ ] Rehearse compatible content, protocol and service upgrades, independent replacement, restart, backup restore and rollback on disposable [populated installations](docs/roadmap.md#player-data-throughout-p8). Verify migrations where needed, preserved CA trust, player records and active adventure continuity.
- [ ] OPS-01 Exercise the installed native client and saved preferences on a separate Windows workstation with Credential Manager available and locked. Verify unlocked Linux Secret Service, credential recovery, private CA rejection and trusted restoration after restart on actual platforms.
- [ ] OPS-02 With an authorized domain, ingress and operator-managed mail credentials, test external DNS, TLS, ACME renewal, HTTPS, WSS and any upstream proxy. Verify forwarded client addresses and rate limits, firewall and service exposure from another network, actual STARTTLS relay delivery and redemption for account verification and recovery.
- [ ] Check supported native and browser platforms, architectures, release packages, installers and checksums. Reconcile player guides, game wiki and operator instructions with verified behavior.
- [ ] Obtain explicit owner authorization before external release work. Confirm licensing and GitHub permissions. Verify hosted CI, native macOS and Linux ARM64 builds and both image platforms. Compare cold and warm hosted build times and verify cache reuse. With publication approval, publish independently and verify the [coordinated archive](docs/development.md#application-versions) using anonymous pulls. Keep 1.0, tagging and production deployment separately authorized.

## Developer portability

- [ ] DX-02 Exercise just recipes under Windows PowerShell and verify watcher interruption. Check help, parameter quoting, Docker named pipe and cleanup with disposable resources. Linux evidence cannot close this.

## Deferred work

- [ ] P10-01 Review and extend [community features](docs/roadmap.md#deferred-community-and-challenges) with visibility, retention, isolation and delivery checks. Guilds need separate approval.
- [ ] P12-01 Daily challenges and public rankings await scoring, window and privacy decisions. Verify replay, eligibility, timing boundaries, personal history separation and duplicate submissions.

Independent player summons, persistent alternate forms and deeper companion relationships remain future design options.
