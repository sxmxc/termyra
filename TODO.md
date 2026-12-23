# Backlog

See the [roadmap](docs/roadmap.md) for dependencies and acceptance gates.

## Deferred work

- [ ] P10-01 Review and extend [community features](docs/roadmap.md#deferred-community-and-challenges) with visibility, retention, isolation and delivery checks. Guilds need separate approval.
- [ ] P12-01 Daily challenges and public rankings await scoring, window and privacy decisions. Verify replay, eligibility, timing boundaries, personal history separation and duplicate submissions.

Independent player summons, persistent alternate forms and deeper companion relationships remain future design options.

## P8 — Content expansion, hardening and release preparation

- [ ] P13-01 Expand content and record playtests. Verify accessibility, native packaging, supported platforms, keyboard access, balance, security, performance, deployment, backup restore and release rollback in rehearsal. Close OPS-01 and OPS-02 before release. Track developer portability separately in DX-02.
  - Compare campaign pacing with levels 1–20 and test levels 14–20 in connected play. Review repetitive post-campaign contracts, depth and repeated structures in personal campaigns, late-game reasons to spend gold and friction in inventory, advancement and conversations.

## Release prerequisites

- [ ] Before wider release, provide [abuse reporting and enforceable moderation](docs/product/gameplay.md#optional-social-play) for current social features. Verify visibility, blocking, sanctions, escalation, retention, deletion and safe handling of reports independently of community expansion.
- [ ] OPS-01 Before public release, exercise the installed termyra client and saved preferences on a separate Windows workstation with Credential Manager available and locked. Verify private CA rejection and trusted restoration on restart. Linux PTYs cannot establish Windows behavior.
- [ ] Investigate combined WSS intermittency if reproduced. Verify unlocked Linux Secret Service and Windows Credential Manager under OPS-01 before release.
- [ ] OPS-02 Before public release, verify external DNS, ACME renewal, any upstream proxy and actual STARTTLS relay delivery and redemption in a controlled deployment. Requires a domain, ingress and operator-managed mail credentials. Check rate limits with actual forwarded client addresses and audit service exposure from a separate network.
- [ ] DX-02 Exercise just recipes under Windows PowerShell and verify watcher interruption. Check help, parameter quoting, Docker named pipe and cleanup with disposable resources. Linux evidence cannot close this.
- [ ] External release work requires owner approval. Confirm licensing and GitHub permissions, verify macOS and Linux ARM64 native builds and both image platforms, compare cold and warm hosted build times and verify cache reuse, publish independently and check the [coordinated archive](docs/development.md#application-versions) using anonymous pulls.
