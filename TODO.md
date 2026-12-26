# Backlog

See the [roadmap](docs/roadmap.md) for dependencies and acceptance gates.

## P8 — Content expansion, hardening and release preparation

### P8-04 — Alpha, beta and stable release

[1.0.0-alpha.1](docs/roadmap.md#p8-04--alpha-beta-and-stable-release) establishes the integrated baseline with major feature scope frozen. P8-04 stays open through stable release.

#### 1.0.0-alpha.x — Gameplay and experience

- [ ] Run the [independent evaluation](docs/roadmap.md#evidence-and-closure) next. Compare with P6 and P7 across main and personal campaigns, contrasting decisions, solo and company play, natural progression through level 20 and continued play after each ending. Check advancement discoverability, high-level combat, consecutive solo difficulty, developed companies, equipment, consignment purchases, legendary frequency and late gold against the [diagnostic baseline](docs/roadmap.md#evaluation-baseline).
- [ ] Compare independent exploration and optional quests across all five families. Assess entrance and interaction repetition, predictable environmental purposes, circumstances beyond posted quests, negotiation variety, inhabitant reactions and rivalries throughout progression. Check how emergent choices differentiate repeated expeditions and sustain replay.
- [ ] Have `client_developer` review layout, information hierarchy, artwork, readability, controls, keyboard access, accessibility and resizing on both clients.
- [ ] Review both signed-out menus with the owner. Preserve the paired captures under `artifacts/review/p8-03/`, the connected People gallery, independent archives and owner reference packs.
- [ ] Reconcile the staff panel row, preparation difficulty and combat miss label assertions in [the preview harness](tests/preview.py) with the centered browser panel, current opposition wording and native combat display. Check `just capture social-review 112 30`, `just capture prepare` and `just capture fight-08` on both clients.
- [ ] Correct demonstrated gameplay, usability and content deficiencies. Record focused checks of each fix.

#### 1.0.0-beta.x — Stabilization and distribution

- [ ] Freeze features and content. Agree [measurable release criteria](docs/roadmap.md#evidence-and-closure) with the owner. Verify social safety and privacy across accounts and realms.
- [ ] Verify account, authorization and persistence security. Measure concurrent capacity and performance during sustained sessions, independent outages, interrupted commands and reconnects. Investigate combined WSS intermittency if reproduced. Verify actionable monitoring and privacy-safe logs.
- [ ] Rehearse compatible content, protocol and service upgrades, independent replacement, restart, backup restore and rollback on disposable [populated installations](docs/roadmap.md#player-data-throughout-p8). Include both play 29/save 14 and play 30/save 15 upgrades to play 30/save 16 with active, escaped and authored encounters, preserved CA trust, player records and active adventure continuity.
- [ ] Rehearse masked administrator setup, populated upgrade and explicit restart after scheduled shutdown in disposable Compose. Verify directory admission and resumption with another realm continuously available. Compare release fingerprints.
- [ ] OPS-01 Exercise the installed native client and saved preferences on a separate Windows workstation with Credential Manager available and locked. Verify unlocked Linux Secret Service, credential recovery, private CA rejection and trusted restoration after restart on actual platforms.
- [ ] OPS-02 With an authorized domain, ingress and operator-managed mail credentials, test external DNS, TLS, ACME renewal, HTTPS, WSS and any upstream proxy. Verify forwarded client addresses and rate limits, firewall and service exposure from another network, actual STARTTLS relay delivery and redemption for account verification and recovery.
- [ ] Check supported native and browser platforms, architectures, release packages, installers and checksums. Reconcile player guides, game wiki and operator instructions with verified behavior.
- [ ] Obtain explicit owner authorization before external release work. Confirm licensing and GitHub permissions. Verify hosted CI, native macOS and Linux ARM64 builds and both image platforms. Compare cold and warm hosted build times and verify cache reuse.

#### Release prerequisites

- [ ] Before stable 1.0.0, satisfy remaining alpha and beta obligations including OPS-01 and OPS-02. Confirm supported compatibility and upgrade commitments. Obtain explicit owner authorization for stable publication. Keep tagging and production deployment separately authorized.
- [ ] With publication approval, publish independently and verify the [coordinated archive](docs/src/content/docs/development/releases.md#application-versions) using anonymous pulls. Verify the installation page when published.

## Developer portability

- [ ] DX-02 Exercise just recipes under Windows PowerShell and verify watcher interruption. Check help, parameter quoting, Docker named pipe and cleanup with disposable resources. Linux evidence cannot close this.

## Deferred work

- [ ] P10-01 Review and extend [community features](docs/roadmap.md#deferred-community-and-challenges) with visibility, retention, isolation and delivery checks. Guilds need separate approval.
- [ ] P12-01 Daily challenges and public rankings await scoring, window and privacy decisions. Verify replay, eligibility, timing boundaries, personal history separation and duplicate submissions.

Independent player summons, persistent alternate forms and deeper companion relationships remain future design options.
