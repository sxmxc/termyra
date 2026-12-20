# Backlog

See the [roadmap](docs/roadmap.md) for dependencies and acceptance gates.

## P6 — Living campaign and RPG depth

- [~] Review mechanical completeness on both clients. Check condition inspection, support at full health, trap saves, equipment comparisons, company checks and recovery on a pinned expedition and its replacement board.
- [ ] After review, agree on a first campaign consequence. Extend the Director with a recurring witness or faction response tied to a settled choice. Preserve private history and deterministic replay. Verify a different decision on the next offer, including across reconnects.
- [ ] Develop companion identity, temperament, personal opportunities, competing factions, lasting local changes, tavern interactions and sustainable spending.
- [ ] Review expertise, retraining and deeper specialization choices. Evaluate independent summons and persistent forms separately.

## P7 — Community, challenges and history

- [ ] Assess existing presence, tavern and realm chat, whispers and mute before extending moderation, reporting, visibility and retention. Guilds need separate approval. Prove isolation, revocation, text safety, outage tolerance and uninterrupted input.
- [ ] Plan high-level campaigns and show scoped history and daily seed rankings. Test timing boundaries, privacy and duplicate submissions.

## P8 — Content expansion, hardening and release preparation

- [ ] Expand content and record playtests. Verify accessibility, native packaging, supported platforms, keyboard access, balance, security, performance, deployment, backup restore and release rollback in rehearsal. Close OPS-01 and OPS-02 before release. Track developer portability separately in DX-02.

## Documentation publication

- [ ] Owner to enable [GitHub Pages](docs/src/content/docs/website.md#publication) and verify the first hosted build, search and deep links.

## Release prerequisites

- [ ] OPS-01 Before public release, exercise the installed termyra client and saved preferences on a separate Windows workstation with Credential Manager available and locked. Verify private CA rejection and trusted restoration on restart. Linux PTYs cannot establish Windows behavior.
- [ ] Investigate combined WSS intermittency if reproduced. Verify unlocked Linux Secret Service and Windows Credential Manager under OPS-01 before release.
- [ ] OPS-02 Before public release, verify external DNS, ACME renewal, any upstream proxy and actual STARTTLS relay delivery and redemption in a controlled deployment. Requires a domain, ingress and operator-managed mail credentials. Check rate limits with actual forwarded client addresses and audit service exposure from a separate network.
- [ ] DX-02 Exercise just recipes under Windows PowerShell and verify watcher interruption. Check help, parameter quoting, Docker named pipe and cleanup with disposable resources. Linux evidence cannot close this.
- [ ] External release work requires owner approval. Confirm licensing and GitHub permissions, verify macOS and Linux ARM64 native builds and both image platforms, publish independently and check the [coordinated archive](docs/development.md#application-versions) using anonymous pulls.

## Closed work

P0–P3 and the engineering consolidation are complete. The owner accepted the interface checkpoints through 927463b and the integrated RPG at 72f5f5b. Dynamic adventures and itemization closed under conditional authorization at b537d23. Distribution engineering is complete. The owner confirmed Windows and Linux operation without specifying architecture or install method. Publication still requires separate approval.
