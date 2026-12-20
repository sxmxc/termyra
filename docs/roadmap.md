# Roadmap

[Backlog](../TODO.md) owns status and stable IDs. [Requirements](product/requirements.md) and [gameplay](product/gameplay.md) define approved behavior. P0–P3 are complete. P4 status is **Complete and owner accepted at 72f5f5b**.

| Milestone | Player or engineering outcome | Stable tasks |
| --- | --- | --- |
| P0 | Repository, reproducible checks and PostgreSQL | P0-01–02 |
| P1 | Connectivity, protocol compatibility and resilient clients | P1-01–04 |
| P2 | Global accounts, protected authentication and authorized realm choice | P2-01–10 |
| P3 | Headless creation rules, content, persistent character, founder, starting equipment and both management clients | P3-01–13 including lettered increments |
| P4 | Complete playable RPG from private company recruitment through manual expeditions, trade, advancement, settlement and repeat departure on both clients | [P4 backlog](../TODO.md#p4--complete-playable-rpg) |
| P5 | [Dynamic adventures and itemization](product/gameplay.md#p5--dynamic-adventures-and-itemization) | [P5 work packages](../TODO.md#p5--dynamic-adventures-and-itemization) |
| DIST-01 | Distribution and Self-Hosting | Engineering complete |
| P6 | Living campaign and RPG depth | Unstarted |
| P7 | Community, challenges and history | P10-01, P12-01 |
| P8 | Content expansion, hardening and release preparation | P13-01, OPS-01, OPS-02 |

Former P5–P11 work remains in P4. Former P12 and P13 now share P7. Former P14 remains P8. The IDs in the last column retain their original meanings. P5 closed under owner authorization after the focused corrective replay. DIST-01 engineering is complete. Publication and external platform checks remain separate. P6 is next and unstarted. P7 and P8 are planned.

DEP-01 and UI-01–03 preceded P3 client delivery. TEST-01 and DX-01 cover subsequent verification and tooling. DX-02 tracks remaining developer portability separately. Preserve their evidence. Task numbers are historical. The milestone in each row controls sequence.

## Acceptance across milestones

For every player-facing increment the realm derives owner, realm, current lease and controlling epoch from trusted state. Persist authorized changes atomically with deduplication before acknowledgment. Recover after lost replies and restart. Reject stale, cross-owner and invalid commands without changing state or RNG. Keep the headless engine deterministic and independent of transport, accounts, storage, rendering and clocks.

Use bounded versioned semantic requests and events, stable errors and safe retries. Verify compatibility, account request generation and the shared decoder on both targets for wire changes. The CLI must expose actions and feedback by keyboard in narrow and normal terminals. The browser must provide semantic controls, focus, zoom and safe text rendering. Both restore context, distinguish unavailable actions and preserve unrelated drafts. Exercise success, interruption, rejection and retry at the affected boundary, including concurrent writes and restart where applicable. Maintain content authoring instructions and compatibility for pinned releases. Apply [impact tiers](testing/checks.md), security, observability, backup, portability and independent deployment throughout.

## P6 · Living campaign and RPG depth

P6 is unstarted. Existing field specialties, skill gear, death saves, paths, hiring, private referrals, tavern services and expensive gear provide partial foundations. Extend racial capabilities and background opportunities, tools and implements, expertise and saving throws, specialization choices and appropriate retraining. Develop companion identity, temperament and personal opportunities, competing faction interests, lasting local consequences, tavern interactions and sustainable spending. Add reusable situations and consequences through the existing Director. Defer deeper summons and forms for separate evaluation.

## P7 · Community, challenges and history

Tavern presence, realm chat, whispers and mute are implemented under [Social v1](architecture/system.md). After P6, review visibility, channels, reporting, moderation and retention. Reassess delivery architecture. The realm authorizes location membership, bounds queues and rates, expires revoked presence and stores only approved records. Keep messages separate from gameplay commands. Use validated location labels and safe text. No engine or RNG changes.

In both clients opt into chat, identify participating players, hide it and continue private play. Test multiple owners and locations, revocation, slow consumers, malicious text, outage and reconnect. No focus theft, creation interruption, cross-realm disclosure or lost gameplay turns. Guilds need separate approval. Plan high-level campaigns alongside daily challenges.

After P6, approve daily seed windows, eligibility, scoring, tie handling, disclosures and privacy. Pin challenge content and rule versions. Reuse engine replay. The server verifies outcomes, persists scoped history and deduplicates submissions. Expose private detail separately from public standings.

On both clients browse history and compare an eligible daily result. Test window boundaries, duplicate delivery, fairness across compatible seeds and privacy. Operational windows never simulate a player’s turns.

## P8 · Release readiness

After integrated P1–P7, agree content breadth, balance bands, accessibility and load targets, upgrade policy and rollback criteria. Verify native packaging and developer portability. Expand validated content, evaluate deterministic engine distributions and replay earlier releases. Harden server capacity, monitoring, migrations and backup restoration. Exercise compatible protocol upgrades and service replacement.

Complete representative playthroughs in native and browser clients including narrow displays, Windows, remote trust, recovery and independent outages. Record playtests and performance against targets. Rehearse upgrade, restore and rollback with preserved characters, CA and adventures. Verify external SMTP, DNS, TLS renewal and firewall exposure before public release. Keep unresolved gates open.
