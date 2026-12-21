# Backlog

See the [roadmap](docs/roadmap.md) for dependencies and acceptance gates.

## Future design options

- [ ] Revisit campaign structure after gameplay improvements. Decide how the setting, recurring characters, companion involvement and lasting choices relate to procedural adventures.
- [ ] Consider ways to earn Expert and Master proficiency, retraining, companion relationships and personal development, deeper specializations, independent player summons, persistent alternate forms, and long-term balance in future design. The economy, reasons to seek late-game equipment, progression incentives and sustained replayability remain open.

## P7 — Community, challenges and history

- [ ] Assess existing presence, tavern and realm chat, whispers and mute before extending moderation, reporting, visibility and retention. Guilds need separate approval. Prove isolation, revocation, text safety, outage tolerance and uninterrupted input.
- [ ] Plan high-level campaigns and show scoped history and daily seed rankings. Test timing boundaries, privacy and duplicate submissions.

## P8 — Content expansion, hardening and release preparation

- [ ] Expand content and record playtests. Verify accessibility, native packaging, supported platforms, keyboard access, balance, security, performance, deployment, backup restore and release rollback in rehearsal. Close OPS-01 and OPS-02 before release. Track developer portability separately in DX-02.

## Release prerequisites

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
