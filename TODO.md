# Backlog

See the [roadmap](docs/roadmap.md) for dependencies and acceptance gates.

## P8 — Content expansion, hardening and release preparation

### P8-04 — Alpha, beta and stable release

**1.0.0-alpha.1 is complete.** The owner accepted the [integrated baseline and independent evaluation](docs/roadmap.md#p8-04--alpha-beta-and-stable-release). P7 and P8-01–03 remain closed. P8-04 stays open through stable release. Major feature scope remains frozen.

The owner accepted Alpha.2 as the baseline for correctness, continuity and recovery. The [release handoff](docs/src/content/docs/development/releases.md) covers coordinated updates. Preserve the saved-character and independent reading evidence under `artifacts/playtest/termyra-playtest-alpha-2/`. The original interruption reports have no single confirmed cause. Retain the sustained-session checks below.

#### 1.0.0-alpha.3 — RPG engine and Dungeon Master

- [ ] Review the Alpha.3 builds, public Rust reuse, procedural comparisons, connected evaluation and current-format recovery with the owner.

#### 1.0.0-alpha.4 — Combat, economy and sustained play

- [ ] Compare consecutive encounters solo and in a company, resource use and repeated tactics. Check equipment progression, legendary finds, consignment purchases, spending pressure, companion participation and the impact of training through level 20 and after settlement.

#### 1.0.0-alpha.5 — Professional desktop-first visual and interaction design

- [ ] Have `client_developer` lead the [visual review](docs/roadmap.md#p8-04--alpha-beta-and-stable-release) and implementation. Compare both production clients from startup, authentication and realm choice through roster management, creation, opening, tavern, conversations, services, recruitment, company, board and preparation.
- [ ] Review exploration, navigation, maps, combat, targets, abilities, history, Journal, People, Bestiary, equipment, inventory, storage, trade, advancement, rewards, settlement and homecoming. Include social features, settings, connection recovery, moderator and administrator screens.
- [ ] Review both signed-out menus with the owner. Preserve the paired captures under `artifacts/review/p8-03/`, the connected People gallery, independent archives and owner reference packs.
- [ ] Reconcile the staff panel row, preparation difficulty and combat miss label assertions in [the preview harness](tests/preview.py) with the centered browser panel, current opposition wording and native combat display. Check `just capture social-review 112 30`, `just capture prepare` and `just capture fight-08` on both clients.
- [ ] Review before-and-after captures independently and have the `playtester` play both clients. Verify the remaining alpha changes in focused connected journeys before recommending beta.

#### 1.0.0-beta.x — Stabilization

- [ ] Freeze features and content. Agree [measurable release criteria](docs/roadmap.md#evidence-and-closure) with the owner. Verify social safety and privacy across accounts and realms.
- [ ] Verify account, authorization and persistence security. Measure concurrent capacity and performance during sustained sessions, independent outages, interrupted commands and reconnects. Investigate combined WSS intermittency if reproduced. Verify actionable monitoring and privacy-safe logs.
- [ ] Track upstream [client](apps/client/Cargo.toml) upgrades for Beamterm’s LRU cache (RUSTSEC-2026-0253) and the Secret Service backend’s unmaintained D-Bus dependencies (RUSTSEC-2026-0370 through 0372). Recheck the lockfile with cargo-audit and exercise browser text rendering and native credential recovery after updating.
- [ ] Rehearse compatible content, protocol and service upgrades, independent replacement, restart, backup restore and rollback on disposable [populated installations](docs/roadmap.md#player-data-throughout-p8). Verify fresh initialization, explicit reset and rejection of incompatible development data. Check active, escaped and authored encounters, CA trust, player records and adventure continuity on a supported build.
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
