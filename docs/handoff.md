# P4-A visual checkpoint 2

**Awaiting owner visual approval of the tavern and board.** Read the [audit checklist](design/gameplay/README.md#audit-traceability). Checkpoints 9a0f0f4, a72586a, 962153b and 786dd45 cover approved references, the v5 contract and save adapter, both clients and the native Ratatui review. The portable comparison gallery is in the ignored local file target/tavern-review/index.html. Open it before continuing. Proceed to exploration only after approval.

The CLI and Chromium used the [same fixture](../tests/support/tavern.json) through production presentation code. Reviewed 80×24, 100×30, 120×40, 160×50, 42×18, ASCII, ANSI, monochrome, desktop, 390px and 150% CSS zoom. A native resize test retained the last of 24 contracts. Browser keyboard and pointer checks covered review, cancellation, departure, menu, inspection and rest. The CLI PTY capture test ran explicitly. CLI, protocol, generated declarations, expedition tests, three disposable PostgreSQL expedition cases, focused web tests, TypeScript, browser build, formatting and affected lint checks passed. Full login, deployment, Windows and end-to-end journeys were not run for this checkpoint.

The installed v4 game remains available. Use the [player guide](playing.md#first-expedition) for the appropriate controls. Keep P4-INFRA paused and never deploy the intermediate checkout to the playing installation. Preserve active play and notify the owner before disruption.

## Inherited solo evidence

a1ab632 and 542c372 implement save version 1 and authenticated play v4 after v3 selection. The P4 owner assignment supersedes the earlier approval gate. The [backlog](../TODO.md) and [roadmap](roadmap.md) sequence the rest.

Earlier P4 checks used the prior locked dependencies. Cargo formatting, targeted Clippy with warnings denied, generated contract check, engine, content, protocol, CLI, web build, web lint and Node tests passed. Server tests passed across serial disposable runs. Parallel database setup saw unexpected EOF. Fixed the new test expectation for a legacy Ranger with Constitution 13 and verified the prior snapshot stayed pinned.

Focused isolated HTTPS run used the existing system fixtures with fresh accounts, real verification mail, Chromium and an 80×24 PTY. Opened the first battle in the browser, resumed and attacked in the CLI, then returned to the browser. Observed rescue and a separate completion with 21 gold and 50 XP. Reviewed 360px and desktop combat captures and terminal output under target/p4.m9Tmim/target/review. A focused follow-up on d82ac35 used the same setup to finish a terminal expedition (+33 gold and 50 XP) and a browser expedition (+16 gold and 50 XP) with the same Bard. Restarted the isolated Normal process between leaving and rejoining a battle and compared the full rendered first round. The two victories and restart used additional steps in the isolated fixture copy. The tracked test covers the cross-client handoff and settlement. Windows, full CI and production deployment remain unverified.

Built local realm and web images from committed dependency versions. The development stack started with the existing volumes after just db-backup. Previous image tags are retained. The pinned local client for use during migration is ./target/sud-playable --server https://localhost:8443 --ca target/development-root.crt. Do not test against the working stack.

## First tactical increment

P4-B1 (d82ac35) adds hit chances and a quick tonic before the main action. Tests cover a save with no quick-action field, rejection after serialization, unchanged time and the next turn. Captured the boss after using a tonic with the main action still available. The new realm image is tagged locally for the next just up. Read-only image inspection during the audit confirmed that both running realms now match sud-realm:p4-b-quick (7eb99cf72733). This supersedes the earlier P4-A-only runtime note.

## Dependency and client verification

Locked reqwest 0.13.5, keyring 4.2.0, argon2 0.6.0, rand 0.10.5 and sha2 0.11.3. The service images include the pinned builder's distribution CA bundle for platform trust. Private service identities will require their own trust domain. Both release images built under separate security-update tags. Their probes reached the expected connection refusal without a listener. The active Compose stack remains on its original images.

A fresh isolated run with upgraded dependencies completed separate native and Chromium expeditions on the same Bard. Both awarded 30 gold and 50 XP. The terminal victory took seven attempts. Restarted Normal mid-battle and compared the rendered first round before continuing in Chromium. See target/security-update/review.

Linux format, workspace Clippy with warnings denied, 14 account and CLI unit tests, locked workspace build and isolated --e2e passed. Checked legacy password verification, failure and dummy comparisons, new salts, token format, email recovery, TLS rejection, both WSS routes and logout. A disposable D-Bus and GNOME Keyring session verified reading a v3 credential, replacing it through the CLI vault and deleting it. Windows remains unverified. Cargo audit reported no vulnerability and three unmaintained transitive crates in the Linux keyring path (RUSTSEC-2026-0370 through 0372). Recheck when upstream releases a replacement.

## Paused by owner

Hold at the first visual stop. Infrastructure expansion, cutover and gameplay beyond this correction remain paused. Preserve active play and notify the owner before any disruption.

## CLI diagnostic review

At d6bef9e the five reported account view errors did not reproduce on disk. The editor accepts the Hardcore flag, pane offsets use Cell, the roster handles Manage and the sheet maps Origin explicitly. Locked CLI checks for all targets, Clippy with warnings denied, formatting and all 10 CLI tests passed. The IDE buffer and diagnostic refresh remain unverified. No source or backlog change was needed.

## Inherited command reference and CLI follow-up

The [root guide](../README.md#launch-the-native-cli) links to [individual recipe entries](../scripts/README.md). The tooling test checks coverage against just and falls back to grouped recipes when just is unavailable. All 40 recipes passed dry runs. The coverage test passed with and without just. The fast check, CLI tests, rustfmt and CLI Clippy passed.

The training pane now budgets for the full “Background choice” label. The regression test failed before the fix. A disposable Linux PTY journey created a Tiefling Mage with Gravekeeper, inspected and selected the character, scrolled to the last item and recovered from an undersized terminal. Checked selection at 80×24, 106×26, 110×26 and 209×52. The isolated fixtures were removed. Windows Terminal was not exercised. No changes to realm state, protocol or browser rendering were required.

## Inherited pre-P4 assignment

Stage A b56f7e1 introduced [impact tiers](testing/checks.md) and disposable checks. Stage B 856bc17 added [commands](../scripts/README.md), [daily development](development.md), [configuration](configuration.md) and [operations](deployment.md). Stage C changed documentation only. Resume development with just doctor, just up and just status. Update web with just rebuild web. Test a focused decoder with just test-web Roster.

Linux evidence includes fast checks, pre-setup help and rejection with no executable search path, guarded command selection, generated declarations, targeted Clippy, Python syntax, filtered roster and real Mailpit delivery. Two concurrent isolated fixtures kept distinct SQL rows and inboxes. Forced failure removed one while the other stayed usable. No developer containers were started or stopped. The working realm tag and volumes remained in place.

Disposable setup twice, cluster backup with a synthetic row, readiness, status, CA copy, restart and down/up preserved the row, configuration bytes and public CA. A cached web build initially left the old container ID in use. Targeted recreation corrected it. Verified running image IDs for web and both realms. Native Caddy with Vite and a real account process returned HTTPS readiness and delivered a CSS update over verified WSS. The watcher, physical Windows console, PowerShell and external deployment remain unverified. See DX-02 and OPS-01/02. The combined CI path awaits CI. No full workspace, full deployment, gallery or P3 acceptance rerun. Documentation checks cover relative links, headings, stable IDs and sequencing.

## Inherited evidence and risks

The P3 handoff at 657ed7a records prior full workspace, PTY, Chromium, HTTPS, deployment and gallery results. The disappearance of working containers during P3 remains unexplained. Retained events confirm cleanup of a separate disposable project only. Never reproduce it against working data. Keep target/p3-before, target/review and target/p3-discussion.md. Preserve .env and matching database and CA state.

Deploy realms before character v3 clients. Admission remains v2. After interrupted confirmation inspect the roster before retrying. Larger catalogs must fit 4096-byte messages and maintain pinned releases. Legacy or oversized profiles retain basic inspection. Keep new effects explicitly unavailable until approved. For service changes use the smallest affected checks. Never repurpose a working stack as a fixture.

## Infrastructure migration

[ADR 007](decisions/007-realm-provisioning.md) records the approved target and static inventory. The running realms include P4-B1 as recorded above. Checkpoint 0b0109c is the dependency-compatible source baseline.

Operator PKI commands issue separate service credentials in protected generations. Isolated Linux tests verified idempotence, forced renewal, root preservation, missing issuer refusal, mismatched keys and a real TLS client and server with hostname, trust and peer rejection. Live deployment activation, scheduling and registry checks remain open. No working credentials generated or changed.

## Paused infrastructure checkpoint

The working installation has not been migrated. Do not run setup, up, rebuild or maintenance from this intermediate checkout against it. Keep using the pinned client above and the existing browser deployment. Source baseline 0b0109c remains available for play. Do not resume infrastructure during gameplay corrections.

Preserved incomplete edits to TLS listeners, account registry, discovery pages, clients, independent Compose files and operator tooling. Locked workspace build and browser build succeeded. A separate synthetic project ran two registered realms on TLS, PostgreSQL reported encrypted account connections and rejected cleartext. The pinned Caddy returned 101 on both WSS routes and rejected encoded paths and queries. This was before the final directory detail changes. Removed only that project, its two realm projects and owned volumes.

Open work includes legacy configuration migration, setup and stack command wiring, native development and CI fixtures, PKI activation and renewal recovery, registry fencing and admission review, endpoint restrictions, client runtime checks, third-realm live-battle scenario, populated rollback rehearsal, external proxy support and documentation. The interim source is not deployable as a verified upgrade. Do not resume until directed.
