# Roadmap

[Backlog](../TODO.md) owns status and stable IDs. [Requirements](product/requirements.md) and [gameplay](product/gameplay.md) define approved behavior.

| Milestone | Player or engineering outcome | Stable tasks |
| --- | --- | --- |
| P0 | Repository, reproducible checks and PostgreSQL | P0-01–02 |
| P1 | Connectivity, protocol compatibility and resilient clients | P1-01–04 |
| P2 | Global accounts, protected authentication and authorized realm choice | P2-01–10 |
| P3 | Headless creation rules, content, persistent character, founder, starting equipment and both management clients | P3-01–13 including lettered increments |
| P4 | Complete playable RPG from private company recruitment through manual expeditions, trade, advancement, settlement and repeat departure on both clients | Accepted |
| P5 | [Dynamic adventures and itemization](product/gameplay.md#p5--dynamic-adventures-and-itemization) | Closed |
| DIST-01 | Distribution and Self-Hosting | Engineering complete |
| P6 | RPG Depth and Player Experience | Accepted under conditional authorization |
| P7 | Campaigns, Class Identity and Company Progression | P7-01–07 accepted and closed |
| P8 | Content expansion, hardening and release preparation | P13-01, OPS-01, OPS-02 |

Older task references map P10-01 to community, P12-01 to challenges and P13-01 to [release readiness](../TODO.md#release-prerequisites).

## Acceptance across milestones

For every player-facing increment the realm derives owner, realm, current lease and controlling epoch from trusted state. Persist authorized changes atomically with deduplication before acknowledgment. Recover after lost replies and restart. Reject stale, cross-owner and invalid commands without changing state or RNG. Keep the headless engine deterministic and independent of transport, accounts, storage, rendering and clocks.

Use bounded versioned semantic requests and events, stable errors and safe retries. Verify compatibility, account request generation and the shared decoder on both targets for wire changes. The CLI must expose actions and feedback by keyboard in narrow and normal terminals. The browser must provide semantic controls, focus, zoom and safe text rendering. Both restore context, distinguish unavailable actions and preserve unrelated drafts. Exercise success, interruption, rejection and retry at the affected boundary, including concurrent writes and restart where applicable. Maintain authoring instructions and verify current saves against their pinned content. Apply [impact tiers](testing/checks.md), security, observability, backup, portability and independent deployment throughout.

## Closed work

P0–P3 and the engineering consolidation are complete. The owner accepted the interface checkpoints through 927463b and the integrated RPG at 72f5f5b. Dynamic adventures and itemization closed under conditional authorization at b537d23. Distribution engineering is complete. The owner confirmed Windows and Linux operation without specifying architecture or install method. Publication still requires separate approval.

## P6 · RPG Depth and Player Experience

The owner accepted the opening mechanics at 38cab74 and conditionally authorized closure after focused verification of interactions, patrols, protection, narration, assignment exposure and presentation. Acceptance covers playback, settings, terminology, comparisons, companion management, advancement, native Quit and Remember Me, version visibility, editorial compatibility, rebuilds and timing hygiene.

The independent V20 evaluation of 5edf92514c80 recorded 16 completions and four withdrawals. Its HOLD cited opaque alternatives and repeated patrols. Entertainment scored 6/10, replayability and willingness to continue 5/10 each, economy and command discovery 4/10 each. The corrective checks carry no new score.

## P7 · Campaigns, Class Identity and Company Progression

The owner accepted the foundation, six permanent Tin Bell inhabitants (P7-01), the opening of The Roads Below and The Inheritance (P7-02), contract sources and procedural work (P7-03) and advancement through level twenty (P7-04 at 54dbc33). P7-05–07 completed equipment, five chapters, nine class campaigns and continued company play. See the [approved requirements](product/requirements.md#p7--campaigns-class-identity-and-company-progression) and [canon](design/narrative/README.md).

### Engineering acceptance

The [common guarantees](#acceptance-across-milestones) apply across P7. On both clients trace contrasting choices through settlement, interruption, restart and a later encounter. Verify that a different character at the same inn sees only their own results. Demonstrate a route through the main story for every founder, continued ordinary work at the cap and the correct Normal and Hardcore outcomes. Check each ending’s prerequisites and compatible combinations against saved facts. Keep versioned authoring examples and validation failures reproducible.

### Independent evaluation

The owner closed P7 after the [independent gameplay evaluation](testing/checks.md#p7-independent-evaluation) and V28 source review. The [P8 backlog](../TODO.md#p8--content-expansion-hardening-and-release-preparation) carries forward the findings on pacing, replay, spending and usability. No entertainment score gates closure.

## Deferred community and challenges

P10-01 and P12-01 retain their identities outside P7. Reporting and moderation for existing social play remain [release prerequisites](../TODO.md#release-prerequisites).

Tavern presence, realm chat, whispers and mute are implemented under [Social v1](architecture/system.md). Before expansion, review visibility, channels, reporting, moderation and retention. Reassess delivery architecture. The realm authorizes location membership, bounds queues and rates, expires revoked presence and stores only approved records. Keep messages separate from gameplay commands. Use authorized home state for Tavern participation and validate displayed text. No engine or RNG changes.

In both clients opt into chat, identify participating players, hide it and continue private play. Test multiple owners, departure, return and independent realms, revocation, slow consumers, malicious text, outage and reconnect. No focus theft, creation interruption, cross-realm disclosure or lost gameplay turns. Guilds need separate approval.

Before implementing daily challenges, approve daily seed windows, eligibility, scoring, tie handling, disclosures and privacy. Pin challenge content and rule versions. Reuse engine replay. The server verifies outcomes, persists scoped history and deduplicates submissions. Expose private detail separately from public standings.

On both clients browse history and compare an eligible daily result. Test window boundaries, duplicate delivery, fairness across compatible seeds and privacy. Operational windows never simulate a player’s turns.

## P8 · Release readiness

After integrated P1–P7, agree content breadth, balance bands, accessibility and load targets, upgrade policy and rollback criteria. Verify native packaging and developer portability. Expand validated content, evaluate deterministic engine distributions and replay earlier releases. Harden server capacity, monitoring, migrations and backup restoration. Exercise compatible protocol upgrades and service replacement.

Complete representative playthroughs in native and browser clients including narrow displays, Windows, remote trust, recovery and independent outages. Record playtests and performance against targets. Rehearse upgrade, restore and rollback with preserved characters, CA and adventures. Verify external SMTP, DNS, TLS renewal and firewall exposure before public release. Keep unresolved gates open.
