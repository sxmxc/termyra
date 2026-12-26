# Backlog

See the [roadmap](docs/roadmap.md) for dependencies and acceptance gates.

## P8 — Content expansion, hardening and release preparation

### P8-04 — Production hardening and release readiness

#### Release prerequisites

- [ ] P13-01 Record agreed [release criteria](docs/roadmap.md#p8-04--production-hardening-and-release-readiness) and verify integrated P8-01–03 content, balance, keyboard access, accessibility and social safety. Record the [independent evaluation](docs/roadmap.md#evidence-and-closure) and focused defect checks. Close OPS-01 and OPS-02 before release.
- [ ] Verify account, authorization and persistence security. Measure concurrent capacity and performance during sustained sessions, independent outages, interrupted commands and reconnects. Investigate combined WSS intermittency if reproduced. Verify actionable monitoring and privacy-safe logs.
- [ ] Rehearse compatible content, protocol and service upgrades, independent replacement, restart, backup restore and rollback on disposable [populated installations](docs/roadmap.md#player-data-throughout-p8). Include the play 29 to 30 transition with active, escaped and authored encounters, preserved CA trust, player records and active adventure continuity.
- [ ] OPS-01 Exercise the installed native client and saved preferences on a separate Windows workstation with Credential Manager available and locked. Verify unlocked Linux Secret Service, credential recovery, private CA rejection and trusted restoration after restart on actual platforms.
- [ ] OPS-02 With an authorized domain, ingress and operator-managed mail credentials, test external DNS, TLS, ACME renewal, HTTPS, WSS and any upstream proxy. Verify forwarded client addresses and rate limits, firewall and service exposure from another network, actual STARTTLS relay delivery and redemption for account verification and recovery.
- [ ] Check supported native and browser platforms, architectures, release packages, installers and checksums. Reconcile player guides, game wiki and operator instructions with verified behavior.
- [ ] Obtain explicit owner authorization before external release work. Confirm licensing and GitHub permissions. Verify hosted CI, native macOS and Linux ARM64 builds and both image platforms. Compare cold and warm hosted build times and verify cache reuse. With publication approval, publish independently and verify the [coordinated archive](docs/src/content/docs/development/releases.md#application-versions) using anonymous pulls. Keep 1.0, tagging and production deployment separately authorized.

- [ ] Rehearse masked administrator setup, populated upgrade and explicit restart after scheduled shutdown in disposable Compose. Verify directory admission and resumption with another realm continuously available. Compare release fingerprints.
- [ ] Review both signed-out menus with the owner. Preserve the paired captures under `artifacts/review/p8-03/`, the connected People gallery, independent archives and owner reference packs. Verify the installation page when published.
- [ ] Compare independent exploration and optional quests across all five families, inhabitant reactions, negotiation variety, consecutive solo difficulty at level 20, developed companies, legendary frequency and late gold against the [diagnostic baseline](docs/roadmap.md#evaluation-baseline). Evaluate whether players discover advancement options, buy consignments and continue after each ending.

## Client verification

- [ ] Reconcile the staff panel row, preparation difficulty and combat miss label assertions in [the preview harness](tests/preview.py) with the centered browser panel, current opposition wording and native combat display. Check `just capture social-review 112 30`, `just capture prepare` and `just capture fight-08` on both clients.

## Developer portability

- [ ] DX-02 Exercise just recipes under Windows PowerShell and verify watcher interruption. Check help, parameter quoting, Docker named pipe and cleanup with disposable resources. Linux evidence cannot close this.

## Deferred work

- [ ] P10-01 Review and extend [community features](docs/roadmap.md#deferred-community-and-challenges) with visibility, retention, isolation and delivery checks. Guilds need separate approval.
- [ ] P12-01 Daily challenges and public rankings await scoring, window and privacy decisions. Verify replay, eligibility, timing boundaries, personal history separation and duplicate submissions.

Independent player summons, persistent alternate forms and deeper companion relationships remain future design options.
