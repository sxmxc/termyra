# Roadmap

[Backlog](../TODO.md) owns status and stable IDs. [Requirements](product/requirements.md) and [gameplay](product/gameplay.md) define approved behavior. See [closed work](../TODO.md#closed-work) for approvals.

| Milestone | Player or engineering outcome | Stable tasks |
| --- | --- | --- |
| P0 | Repository, reproducible checks and PostgreSQL | P0-01–02 |
| P1 | Connectivity, protocol compatibility and resilient clients | P1-01–04 |
| P2 | Global accounts, protected authentication and authorized realm choice | P2-01–10 |
| P3 | Headless creation rules, content, persistent character, founder, starting equipment and both management clients | P3-01–13 including lettered increments |
| P4 | Complete playable RPG from private company recruitment through manual expeditions, trade, advancement, settlement and repeat departure on both clients | Accepted |
| P5 | [Dynamic adventures and itemization](product/gameplay.md#p5--dynamic-adventures-and-itemization) | Closed |
| DIST-01 | Distribution and Self-Hosting | Engineering complete |
| P6 | RPG Depth and Player Experience | Client and editorial review, then gameplay design |
| P7 | Community, challenges and history | P10-01, P12-01 |
| P8 | Content expansion, hardening and release preparation | P13-01, OPS-01, OPS-02 |

Older task references map P10-01 to community, P12-01 to challenges and P13-01 to [release readiness](../TODO.md#release-prerequisites).

## Acceptance across milestones

For every player-facing increment the realm derives owner, realm, current lease and controlling epoch from trusted state. Persist authorized changes atomically with deduplication before acknowledgment. Recover after lost replies and restart. Reject stale, cross-owner and invalid commands without changing state or RNG. Keep the headless engine deterministic and independent of transport, accounts, storage, rendering and clocks.

Use bounded versioned semantic requests and events, stable errors and safe retries. Verify compatibility, account request generation and the shared decoder on both targets for wire changes. The CLI must expose actions and feedback by keyboard in narrow and normal terminals. The browser must provide semantic controls, focus, zoom and safe text rendering. Both restore context, distinguish unavailable actions and preserve unrelated drafts. Exercise success, interruption, rejection and retry at the affected boundary, including concurrent writes and restart where applicable. Maintain authoring instructions and verify current saves against their pinned content. Apply [impact tiers](testing/checks.md), security, observability, backup, portability and independent deployment throughout.

## P6 · RPG Depth and Player Experience

The owner accepted the opening mechanics at 38cab74. The follow-up corrections and focused checks close mechanical completeness, conditions and recovery, character calculations and inspection, and pre-stable consolidation.

The current work makes events easier to follow in both clients. It covers sequential combat and exploration, local display and playback settings, editing and terminology, contextual guidance, companion and inventory management, and fewer navigation steps. Owner gameplay and visual review remain open.

Next, design stronger tactical incentives and combat progression, ability costs and recovery, encounter composition and variety, procedural choices, environmental discoveries and coherent objectives with consequences. Review equipment relevance, reward anticipation, economic incentives, continuity between expeditions and outstanding RPG mechanics together.

Campaign design follows improvements to the underlying game. The setting, story and structure remain undecided. Neither a five-act story nor a fully procedural narrative is approved. An overworld, multiple settlements and faction reputation are also open questions.

## P7 · Community, challenges and history

Tavern presence, realm chat, whispers and mute are implemented under [Social v1](architecture/system.md). After P6, review visibility, channels, reporting, moderation and retention. Reassess delivery architecture. The realm authorizes location membership, bounds queues and rates, expires revoked presence and stores only approved records. Keep messages separate from gameplay commands. Use validated location labels and safe text. No engine or RNG changes.

In both clients opt into chat, identify participating players, hide it and continue private play. Test multiple owners and locations, revocation, slow consumers, malicious text, outage and reconnect. No focus theft, creation interruption, cross-realm disclosure or lost gameplay turns. Guilds need separate approval. Plan high-level campaigns alongside daily challenges.

After P6, approve daily seed windows, eligibility, scoring, tie handling, disclosures and privacy. Pin challenge content and rule versions. Reuse engine replay. The server verifies outcomes, persists scoped history and deduplicates submissions. Expose private detail separately from public standings.

On both clients browse history and compare an eligible daily result. Test window boundaries, duplicate delivery, fairness across compatible seeds and privacy. Operational windows never simulate a player’s turns.

## P8 · Release readiness

After integrated P1–P7, agree content breadth, balance bands, accessibility and load targets, upgrade policy and rollback criteria. Verify native packaging and developer portability. Expand validated content, evaluate deterministic engine distributions and replay earlier releases. Harden server capacity, monitoring, migrations and backup restoration. Exercise compatible protocol upgrades and service replacement.

Complete representative playthroughs in native and browser clients including narrow displays, Windows, remote trust, recovery and independent outages. Record playtests and performance against targets. Rehearse upgrade, restore and rollback with preserved characters, CA and adventures. Verify external SMTP, DNS, TLS renewal and firewall exposure before public release. Keep unresolved gates open.
