# Backlog

See the [roadmap](docs/roadmap.md) for dependencies and acceptance gates.

## P7 — Campaigns, Class Identity and Company Progression

Review the implemented Company tab, Tavern layouts and [story authoring](content/README.md#stories) with disposable fixtures. No campaign content is installed. Use the [existing construction boundary](docs/decisions/002-content.md#current-construction-boundary) for the pilot. Follow the [requirements](docs/product/requirements.md#p7--campaigns-class-identity-and-company-progression) and [engineering acceptance](docs/roadmap.md#engineering-acceptance). Work in order. Prove P7-01 and P7-02 together before broad authoring.

- [ ] P7-01 **Tin Bell conversations.** Review People beside Services on both clients with approved writing. Verify a shared exchange, identity variation, companion reaction and changed return visit. Cancel without losing focus, drafts or progress.
- [ ] P7-02 **Campaign state and first playable sequence.** Validate authored constraints for the shared engine and founder selection for all nine classes. Play part of [The Roads Below](docs/design/narrative/roads-below.md) and one meaningful [founder arc](docs/design/narrative/class-campaigns.md). Follow both sides of a decision through a later change in available help or action. Verify failed checks, withdrawal, replay, stale choices, concurrent retries and restart without duplicated effects or leaked facts.
- [ ] P7-03 **Contract sources and procedural work.** Unlock a source through a decision, show changed information, stock or work and exercise a personal request. Generate compatible jobs across families, reject impossible combinations and keep ordinary offers available independently of the story.
- [ ] P7-04 **Founder and companion advancement.** Review the level 1–20 schedule, especially levels 11–20, resource recovery, Expert and Master access and retraining. Verify agreed development choices for each class and path, active and reserve members, costs and cancellation.
- [ ] P7-05 **Equipment and pursuit.** Extend the forge across all classes and specializations. Verify universal, mechanic-dependent and restricted properties, wearer previews and actual effects. Follow a lead to an eligible reward pool, retain unexpected drops and recover the same rolled item after restart.
- [ ] P7-06 **Campaign content.** Complete the five chapters and nine personal campaigns. Verify persistent named outcomes, alternative routes without required classes, companion contributions without extra founder arcs and reachable resolutions with different preparations.
- [ ] P7-07 **Economy, preparation and history.** Compare competing gold uses and consumable utility across progression. Trace participation, discoveries, accomplishments and personal goals through private journals and receipts. Demonstrate purposeful post-campaign and level 20 expeditions.

## Deferred work

- [ ] P10-01 Review and extend [community features](docs/roadmap.md#deferred-community-and-challenges) with visibility, retention, isolation and delivery checks. Guilds need separate approval.
- [ ] P12-01 Daily challenges and public rankings await scoring, window and privacy decisions. Verify replay, eligibility, timing boundaries, personal history separation and duplicate submissions.

Independent player summons, persistent alternate forms and deeper companion relationships remain future design options.

## P8 — Content expansion, hardening and release preparation

- [ ] P13-01 Expand content and record playtests. Verify accessibility, native packaging, supported platforms, keyboard access, balance, security, performance, deployment, backup restore and release rollback in rehearsal. Close OPS-01 and OPS-02 before release. Track developer portability separately in DX-02.

## Release prerequisites

- [ ] Before wider release, provide [abuse reporting and enforceable moderation](docs/product/gameplay.md#optional-social-play) for current social features. Verify visibility, blocking, sanctions, escalation, retention, deletion and safe handling of reports independently of community expansion.
- [ ] OPS-01 Before public release, exercise the installed termyra client and saved preferences on a separate Windows workstation with Credential Manager available and locked. Verify private CA rejection and trusted restoration on restart. Linux PTYs cannot establish Windows behavior.
- [ ] Investigate combined WSS intermittency if reproduced. Verify unlocked Linux Secret Service and Windows Credential Manager under OPS-01 before release.
- [ ] OPS-02 Before public release, verify external DNS, ACME renewal, any upstream proxy and actual STARTTLS relay delivery and redemption in a controlled deployment. Requires a domain, ingress and operator-managed mail credentials. Check rate limits with actual forwarded client addresses and audit service exposure from a separate network.
- [ ] DX-02 Exercise just recipes under Windows PowerShell and verify watcher interruption. Check help, parameter quoting, Docker named pipe and cleanup with disposable resources. Linux evidence cannot close this.
- [ ] External release work requires owner approval. Confirm licensing and GitHub permissions, verify macOS and Linux ARM64 native builds and both image platforms, compare cold and warm hosted build times and verify cache reuse, publish independently and check the [coordinated archive](docs/development.md#application-versions) using anonymous pulls.

## Closed work

P6 closed under conditional authorization after focused verification of interaction discovery, vocabulary, patrol diversity, protection timing, narration, assignment exposure and presentation. The independent V20 evaluation of 5edf92514c80 recorded 16 completions and four withdrawals. Its HOLD cited opaque alternatives and repeated patrols. Entertainment scored 6/10, replayability and willingness to continue 5/10 each, economy and command discovery 4/10 each. The corrective checks carry no new score.

The owner accepted the opening P6 mechanics at 38cab74. The corrections and focused checks satisfy the owner’s conditions for mechanical closure. GitHub Pages is published.

The owner’s conditional P6 player experience acceptance is satisfied. It covers sequential events, combat readability, persistent Settings, terminology, equipment comparisons and ownership, companion management, advancement, native Quit and Remember Me, version visibility, editorial compatibility, Cargo rebuilds and timing report hygiene.

P0–P3 and the engineering consolidation are complete. The owner accepted the interface checkpoints through 927463b and the integrated RPG at 72f5f5b. Dynamic adventures and itemization closed under conditional authorization at b537d23. Distribution engineering is complete. The owner confirmed Windows and Linux operation without specifying architecture or install method. Publication still requires separate approval.
