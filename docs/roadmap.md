# Roadmap

[Backlog](../TODO.md) owns status and stable IDs. [Requirements](product/requirements.md) and [gameplay](product/gameplay.md) define approved behavior. P3 is complete. The approved P4 assignment brings the first solo loop forward. Earlier P5–P11 labels below preserve references to detailed acceptance criteria.

| Milestone | Player or engineering outcome | Stable tasks |
| --- | --- | --- |
| P0 | Repository, reproducible checks and PostgreSQL | P0-01–02 |
| P1 | Connectivity, protocol compatibility and resilient clients | P1-01–04 |
| P2 | Global accounts, protected authentication and authorized realm choice | P2-01–10 |
| P3 | Headless creation rules, content, persistent character, founder, starting equipment and both management clients | P3-01–13 including lettered increments |
| P4-A | Select, resume, tavern, private board, small procedural dungeon, combat, boss, loot and settlement on both clients | P4-01, LOC-01, BOARD-01, solo parts of P5-01/02, P8-01, P6-01, P9-01, P7-01, P11-01a |
| P4-A corrective review | [Dedicated gameplay scenes and owner visual acceptance](design/gameplay/README.md) through checkpoint 2 approved at c77aa1b | P4-A0, P4-A4–5 |
| P4-INFRA | Independent realm deployments, registered instances, separate internal PKI and populated migration before cutover | INFRA-01–06 |
| Unified client | Use one shared Ratatui implementation on the native and Ratzilla targets. | EVAL-01, CLIENT-01 |
| Termyra | Engineering consolidation and shared interface foundations accepted | TERM-01 |
| Approved | **P4-A6 — Dungeon Generation, Exploration and Discovery** adds release 3 family graphs, typed interactions, skill checks, map inspection, resumption and compatible board upgrades | P4-A6 |
| Approved | **P4-A7** adds release 4 tactical encounters, class actions, intent, escape and shared presentation | P4-A7 |
| Approved at 85fb450 | Live character sheet and read-only inspection | P4-A8 |
| Owner review | Inventory, equipment and loot | P4-A9 |
| Remaining P4-A | Encounter resolution, expedition completion, defeat and recovery, settlement, integrated journey and remaining gaps | P4-A10–14 |
| P4-B | Recruit and manually control companions, rows, tactical actions, conditions and rescue | PARTY-01, P7-01 |
| P4-C | Equipment, merchants, storage, rest, supplies and journal | FUNDS-01, P8-02, TRADE-01 |
| P4-D | Additional families, multi-floor layouts, advanced dependencies and objective chains | P5-02, P8-01, P6-01, P9-01 |
| P4-E | Advancement, history, lasting conditions and realm consequences | P11-01 |
| P4-F | Expand content, measure balance and verify complete journeys | P4-F |
| P12 | Optional tavern presence and realm community | P10-01 |
| P13 | Challenges, rankings and history | P12-01 |
| P14 | Content expansion, balance, hardening and release rehearsal | P13-01, OPS-01, OPS-02 |

DEP-01 and UI-01–03 preceded P3 client delivery. TEST-01 and DX-01 cover subsequent verification and tooling. DX-02 tracks remaining developer portability separately. Preserve their evidence. Task numbers are historical. The milestone in each row controls sequence.

## Acceptance across milestones

For every player-facing increment the realm derives owner, realm, current lease and controlling epoch from trusted state. Persist authorized changes atomically with deduplication before acknowledgment. Recover after lost replies and restart. Reject stale, cross-owner and invalid commands without changing state or RNG. Keep the headless engine deterministic and independent of transport, accounts, storage, rendering and clocks.

Use bounded versioned semantic requests and events, stable errors and safe retries. Verify compatibility, account request generation and the shared decoder on both targets for wire changes. The CLI must expose actions and feedback by keyboard in narrow and normal terminals. The browser must provide semantic controls, focus, zoom and safe text rendering. Both restore context, distinguish unavailable actions and preserve unrelated drafts. Exercise success, interruption, rejection and retry at the affected boundary, including concurrent writes and restart where applicable. Maintain content authoring instructions and compatibility for pinned releases. Apply [impact tiers](testing/checks.md), security, observability, backup, portability and independent deployment throughout.

## P4 · Playable increments

The original solo checkpoint establishes functional evidence only. Checkpoint 2 is approved. Infrastructure migration is complete. The owner selected the [unified Rust client](decisions/008-unified-client.md). The owner approved A6, A7 and native credential storage at 927463b and A8 at 85fb450. A9 direction is accepted. Corrections await final owner review. The [backlog](../TODO.md) tracks future itemization depth separately. Follow the [corrective sequence and approval gates](design/gameplay/README.md#corrective-sequence-and-acceptance). Keep both clients playable across A–F. Verify A through authenticated selection, real manual combat, disconnect, resume, boss settlement, reward replay and a second run. Preserve independent RNG streams, unchanged rejection and pinned releases. Later increments extend that loop. The historical sections below describe expanded coverage within B–F. Their original milestone dependencies are superseded by the table above.

## P5 · Persistent locations

After P4, approve starting definitions, first placement of existing characters and service eligibility. Load validated location content and realm references. The engine evaluates applicable service rules. The server resolves context on selection, persists placement once and returns structured location and service data. Keep social membership separate.

In both clients select a new character directly into a described tavern, inspect the existing sheet and return to the roster. Reconnect and restart without relocation. Test two realms on one preset with different starting places, renamed labels, stale selection and missing definitions. No placeholder board, chat or travel.

## P6 · Companions

After P5 decide generation, recruitment, eligibility, capacity and reserve policy against the P3 company baseline. Validate NPC definitions. The engine checks membership and composition. The realm persists private candidates, individual identities, recruitment receipts and selected lineup. Expose comparable candidate and active/reserve views with reasons for rejection.

Recruit and rearrange companions or stay solo in both clients. Reconnect to the same roster. Race duplicate recruitment and reject foreign, duplicate and over-limit selections. Prove another player’s choices cannot consume candidates. Defer equipment operations, combat and advancement. If hiring needs payment, bring forward only the approved currency debit from P7 before enabling paid recruitment.

## P7 · Preparation and recovery

After P5–P6 settle item categories, carrying and slot rules, currency sources, prices, merchant stock, room costs and recoverable conditions. Extend item and service definitions. The engine validates proficiency, loadouts, transfers, costs and deliberate recovery. The realm atomically persists item custody, balances and condition changes. Send item comparisons, costs and authoritative results.

On both clients equip an eligible item, store and retrieve possessions, buy and sell with approved funds and deliberately recover eligible state. Verify insufficient funds, incompatible equipment, simultaneous transfers and retry without duplicated goods or benefits. If funds or injuries arise only in adventures, test those boundaries with neutral fixtures and defer affected public actions until P11 supplies real inputs. No player trading. Loot acquisition follows resolution.

## P8 · Board, construction and game master

After preparation, hold a dedicated owner discussion on story structure, generator constraints, difficulty and risk previews, refresh events, acceptance, cancellation and departure. Implement [ADR 002](decisions/002-content.md) across modular definitions, authored placements and seeded composition. Validate references, bounded retries, reachability and alternative objective paths. The engine and game master use one representation. Persist private offers, acceptance, preparation, versioned initial state and one active run. Send distinct previews and resumable context.

Compare multiple meaningful offers, accept and inspect preparation in both clients. Show real barkeep information and journal state as available. Verify stable reconnect, no passive refresh, competing starts, construction failure rollback and exact replay across a seed corpus and authored layouts. Demonstrate entry and resume through integration tests. Keep departure unavailable until a playable route can conclude safely.

## P9 · Exploration

After P8 decide navigation grammar, check consequences, encounter triggers, peaceful alternatives and journal disclosure. Add validated environments, interactions, encounters and objective conditions. The engine resolves explicit actions and checks. The server validates targets and commits position, party state, RNG, commands and journal entries. Return available actions, structured consequences and updated objectives.

Both clients support movement, inspection, contextual help, completion, aliases, targets, history and interrupted drafts. Verify authored and generated routes, failed checks with alternatives, invalid targets, replay and resume. Exercise a noncombat objective end to end once durable settlement exists. No simulated progress during disconnection.

## P10 · Combat

After P9 settle action economy, targeting, positioning, order, resources, effects, class abilities, enemy policy and incapacity. Author creatures and abilities. Resolve battles headlessly with full player party control. The realm saves turn state and encounter outcomes, fencing duplicate turns. Send acting member, legal targets, resources and results.

Choose actions for every active member from both clients. Resume at the exact decision after restart. Replay identical encounters, reject illegal targets without consuming turns and measure ordinary encounter lengths against the two-to-four-round objective. No hard cutoff, automatic offline turns or final reward issuance here.

## P11 · Outcomes and progression

After exploration and combat settle completion categories, return destinations, penalties, recovery, companion consequences, rewards, specialization effects, respec access and progression curves. Author objective rewards, advancement and consequence data. The engine derives outcomes under pinned presets. Commit settlement, history, loot, progression, location or archive, slot release and event-driven board changes together. Return one replayable summary and journal.

Complete, partially complete, withdraw and fail on both clients. Revisit safe locations when permitted. Verify peaceful and combat opportunities, progression and specialization gates, persistent consequences and new offers. Exercise Normal recovery, permanent Hardcore memorials, duplicate receipts, crash before reply and mid-transaction rollback. Rehearse the entire loop from selection to the next opportunity.

**Release dependency.** Bring forward the smallest real terminal transaction from P11 for the first releasable P9 route, including history, legal return and all consequences that route can trigger. Do the same for lethal combat before exposing it. Otherwise hold departure until P11. Do not invent temporary outcomes or grant rewards twice. P11 owns complete coverage.

## P12 · Realm community

After P5 location authority and the private loop, approve visibility, channels, reporting, moderation and retention. Reassess delivery architecture. The realm authorizes location membership, bounds queues and rates, expires revoked presence and stores only approved records. Keep messages separate from gameplay commands. Use validated location labels and safe text. No engine or RNG changes.

In both clients opt into chat, identify participating players, hide it and continue private play. Test multiple owners and locations, revocation, slow consumers, malicious text, outage and reconnect. No focus theft, creation interruption, cross-realm disclosure or lost gameplay turns. Guild communication remains subject to channel policy.

## P13 · Challenges and history

After P8 and P11, approve daily seed windows, eligibility, scoring, tie handling, disclosures and privacy. Pin challenge content and rule versions. Reuse engine replay. The server verifies outcomes, persists scoped history and deduplicates submissions. Expose private detail separately from public standings.

On both clients browse history and compare an eligible daily result. Test window boundaries, duplicate delivery, fairness across compatible seeds and privacy. Operational windows never simulate a player’s turns.

## P14 · Release readiness

After integrated P1–P13, agree content breadth, balance bands, accessibility and load targets, upgrade policy and rollback criteria. Expand validated content, evaluate deterministic engine distributions and replay earlier releases. Harden server capacity, monitoring, migrations and backup restoration. Exercise compatible protocol upgrades and service replacement.

Complete representative playthroughs in native and browser clients including narrow displays, Windows, remote trust, recovery and independent outages. Record playtests and performance against targets. Rehearse upgrade, restore and rollback with preserved characters, CA and adventures. Verify external SMTP, DNS, TLS renewal and firewall exposure before public release. Keep unresolved gates open.
