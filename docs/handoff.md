# Termyra · P5 implementation

**Complete and owner accepted at 72f5f5b**

Started on clean main at 29855d8 on 2026-12-19 UTC. Keep the [private campaign](playing.md#company) and [backlog](../TODO.md) together for acceptance. The owner approved provisioning, shared Rust clients, TERM-01, checkpoint 2 at c77aa1b, A6, A7 and remembered login at 927463b and A8 at 85fb450. The owner accepted A9 inventory, equipment and loot, recruitment, management, formation, manual company combat, trade, storage and allocation, level 20 and all 27 paths, generation and objective alternatives, death, recovery, outcomes and settlement, final corrections and shared native and Ratzilla gameplay. Balance remains provisional. The independent 6/10 predates corrections. P5 is authorized. P6–P8 remain pending.

## Corrective release

Client (native and Ratzilla) and realm 0.4.1 are compatible corrections. Accounts remains 0.2.1. No schema, wire or save-format change. Play content 6 isolates the new draws, patrols, relief and accord rules. Existing boards and active runs keep their historical book through settlement. Use a refreshed board for the new routes. Preserve the stored releases.

From artifacts/review/index.html inspect explore-complete (wheel, DC and command), items and fight-05/06 (resource and healing), fight-16 and Company 25–28 (victory to settlement), 29–31 (training and wearer), 34 (journal) and 45 (249/249). Each rendered title has a platform and scene anchor such as #native-company-45. Captures use arranged production projections. Compare with the independent 15-start report and three images in artifacts/playtest. Check Custom focus, Tab, unknown nouns and key collection. Try a solo crypt survey, a Hard or Deadly company and an accord using witnesses or a fallback writ. Watch fatigue, control and the value of protecting a threatened member.

### Bounded comparison with release 5

Each row pairs 12 contacts per release across recommended Human Warrior, Bard and Mage founders and seeds 1–4. Use rested parties with similarly leveled hires and the first eligible contract at the tier. Put the first family inhabitant or keeper at the first open neighbor, then target the weakest foe with the highest maximum affordable single-target hit. No tactical healing, Defend or tonics. Rounds are the upper middle observation including defeats. Other columns total enemy intent executions (including support), direct enemy hit damage and player resource cost. Excludes travel attrition and indirect damage.

| Level, party, tier and contact | Wins | Rounds | Actions | Damage | Points |
| --- | --- | --- | --- | --- | --- |
| 1 solo Standard patrol | 11 → 12 | 2 → 2 | 25 → 16 | 42 → 36 | 26 → 24 |
| 1 solo Standard keeper | 9 → 9 | 5 → 5 | 49 → 49 | 86 → 86 | 41 → 41 |
| 5 pair Hard patrol | 12 → 12 | 2 → 2 | 20 → 17 | 32 → 39 | 21 → 22 |
| 5 pair Hard keeper | 12 → 12 | 4 → 4 | 64 → 61 | 94 → 83 | 71 → 71 |
| 9 four Deadly patrol | 12 → 12 | 1 → 1 | 12 → 15 | 15 → 49 | 39 → 53 |
| 9 four Deadly keeper | 12 → 12 | 2 → 4 | 32 → 49 | 95 → 170 | 139 → 204 |
| 20 four Mythic patrol | 12 → 12 | 1 → 1 | 9 → 10 | 27 → 96 | 48 → 42 |
| 20 four Mythic keeper | 12 → 12 | 3 → 3 | 38 → 38 | 196 → 235 | 174 → 178 |

Four early actions and cheap burst often erase ordinary foes before their patterns matter. Keep recruitment valuable. One armored threat and a telegraphed heavy strike give a reason to defend, while the earlier keeper wave pressures sustained resources. Companies still swept these samples and ordinary fights remain fast. This small comparison cannot establish long-run difficulty, mixed-level attrition or optimal play.

Hard Shroud Moth previously took Clay Sentinel first. Across ten seeded contacts the escort varied between the Sentinel (Brace, Crush, vulnerable to bludgeoning) and Grave Acolyte (interrupt Mend or finish an injured target before healing). A separate manual defense test recorded a block against the warned heavy strike. Replay and reduced pools with one or zero escorts passed. Repeats remain possible when the available group is fixed.

Of 96 seeded first offers, 34 were accords. Relief moved away from entry in 26 and the writ and altar were more than one step apart in 32, both previously impossible. Both families exercised testimony and failed aid followed by the writ, with non-keeper guards removed to isolate navigation. Repeated parley was rejected and serialized outcomes matched.

### Focused evidence

On the pre-bump corrective tree, 34 expedition tests, roster, content sources, engine, server scene budgets, shared preview tests, affected Clippy and WASM passed. The native vault rotation case needed a separate run outside sandbox file permissions. Eight disposable PostgreSQL expedition cases passed. The managed Python environment supplied pyte for the connected gameplay journey. Chromium and a native PTY exercised unknown-target focus, equipment handoff, settlement, training, two hires, merchant wearer cycling, realm restart, authenticated resume, manual combat, rescue, victory, withdrawal, sale, recovery and higher threat departure. The separate connected character journey passed on both clients, including returning to the selected Custom row. Final label and arranged preview changes received focused checks. The survey projection test distinguishes a last-room warning, walking back to E and settlement at E. Workspace hygiene passed in the real checkout. Only disposable copies exercised destructive cleanup. No full campaign or deployment rerun.

## Deployment maintenance

The owner upgraded and validated gameplay in both clients through https://termyra.voidmoose.net with Ashenfall, Blackmarsh and Testlandia configured. Deployment corrections are accepted. This source update did not touch that installation. Follow the [operator workflow](../README.md#operating-the-installation) in a vacant maintenance window. Keep prior images, backups, private state, certificates and historical definitions together. Reload the browser and check /version in each client.

Public release still needs Windows Credential Manager and developer tooling, unlocked Linux Secret Service, external SMTP delivery, public certificate renewal, exposure and real forwarded address verification, backup restoration and rollback rehearsal. Investigate combined WSS intermittency if reproduced. See OPS-01, OPS-02 and DX-02.

### Inherited deployment evidence

Accounts 0.2.1 checks the private connection peer before using Caddy’s resolved client address. No forwarding secret is required. Keep earlier certificate exports for saved connections. `just ca` exports the same bundled root to `.runtime/caddy-root.crt`.

On 2026-12-19 UTC the pre-bump maintenance tree passed focused configuration, tooling, gateway, formatting, Clippy and documentation checks. Disposable Docker projects exercised setup, repeated startup, individual rebuilds, restart, invalid pending settings, Caddy export transition and an upgrade from local 0.1.0 Accounts and 0.3.0 web and realm images. Synthetic Normal, Hardcore and Testlandia kept their bindings, credentials and trust roots. Checks included Mailpit and STARTTLS startup, HTTP and database publication disabled, direct TLS, WSS provisioning and rejection of a forged private forwarding header. Isolated Caddy resolved trusted IPv4 and IPv6 addresses and discarded untrusted forwarding. External delivery, public proxy routing, Windows, restoration and gameplay were outside this maintenance run.

## Earlier P4 review

P4 baseline 102603e. The 8a83388 baseline includes A9 corrections (2abad94, 4572b28), package consolidation (d2d0fd0), versioning (b3a865f) and runtime metadata (05003ff). Inherited checks covered pinned catalogues, instance identity, cache input, boss drops, variable pages, authenticated restart and deployment. The local Company ZIP remains outside these commits.

Starting checkout 13e643b included the owner's prior bump. The P4 coordinated minor versions were client and browser 0.4.0, realm 0.4.0 and Accounts 0.2.0. The client and realm add gameplay and change contracts. Accounts tightened the public write contract. Base 1, entry 2, character 3, social 1, creation 1 and save 2 stay fixed. Roster 7 → 8, play 18 → 19, inspection 12 → 13, inventory 16 → 17 and play release 4 → 5 advance separately. Preserve historical definitions. A legacy courier letter now has an inert item definition. Existing active adventures retain their books.

Use the [coordinated update and rollback](development.md#coordinated-update-and-rollback) and [gateway instructions](deployment.md#one-upstream-behind-a-public-proxy). No installation changes, deployment, publication or tags. Keep pre-update images, database backups, Caddy data, .env, .runtime and matching historical content together. Never roll older writers over newer saves.

Open artifacts/review/index.html#company locally. The supplied Company ZIP and earlier Git references remain the comparison sources. Native 80×24 and Ratzilla 112×30 use production renderers with arranged states. The 40 scenario pairs and six extra pairs were inspected in groups with selected closer comparisons. The reference prototype was exercised offline. Review 03 and 11 for details, 07–10 for inline formation, 25–30 for settlement and training, 34–37 for history, escape and loss, and 41–46 for score 20, capstone, batch training, gear, Mythic and abandonment. The gallery uses G and M to preserve existing bindings. Six sheet tabs, actual combat choices and ten slots remain. Review compact and zoomed layouts separately. Scene 35 shows the Flee decision, not a scripted success.

## Inherited release 5 rules and campaign evidence

See [all nine schedules and 27 paths](product/mechanics.md#release-5-techniques). Readiness, promotion previews and sheets use server data. Choose level 4 attributes and the permanent path at 5 before batching missed levels. The recommendation prioritizes the class primary. Temporary forms, hound attacks and defeated-enemy bonuses use existing conditions and manual actions. There is no persistent animal, undead turn or separate form bar. Guardian grants guard and group wards without redirecting another actor’s hit. Some levels only improve HP. Path actions were executed in tests, but every conditional interaction and build has not been playtested.

The seed 37 human Warrior keeper campaign used recommended starting gear, manual party actions, shortest open routes, rest, surplus sales and successive promotions. It reached level 20 on departure 25 with three allies, 4,342 XP on return and 564 gold. The first hire was free and two cost eight each. Including the 16-gold helm and four specialty purchases, spending was 1,272 gold against 1,836 gross including resale. With no sales the pack clogged by run two. With sales the first pricing allowed all five purchases by run five. After repricing and moving advanced drops to threat 3+, purchases landed on runs 2, 3, 7, 13 and 20. The two back items compete for a slot. No tonic was needed. Free rest and surplus income remain generous. One campaign cannot establish class-wide economy or recovery balance.

Keeper samples used six seeds per class with full HP, strongest available single-target attacks and no tactical healing. Each column covers 54 fights. Medians count wins only.

| Tier, level and party | Full resources | Depleted |
| --- | --- | --- |
| Low, 1, solo | 52 wins in 3 rounds | 50 in 4 |
| Low, 1, pair | 54 in 4 | 54 in 4 |
| Low, 1, four | 54 in 3 | 54 in 3 |
| Hard, 5, pair | 54 in 5 | 54 in 5 |
| Deadly, 13, solo | 54 in 7 | 54 in 8 |
| Mythic, 20, solo | 51 in 11 | 51 in 11 |
| Mythic, 20, four | 54 in 3 | 54 in 4 |

The late wave added one median round for full companies. Solo Mythic reached 18 rounds. Review solo caster attrition, company dominance and longer-term gold use before accepting tuning.

## Inherited P4 verification

- On 2026-12-19 UTC the integrated pre-bump working tree passed the disposable gameplay journey. Chromium and a native PTY shared equipment and solo play. Completion, storage, purchase, advancement, hiring, gear loans, a realm restart, authenticated resume, healing, manual party turns, rescue, victory, withdrawal, resale, recovery and higher threat departure passed. The scenario arranges a mine offer and injuries. Later caster support, delay and skill DC display edits received focused Rust coverage.
- Eight isolated expedition SQLx cases passed, including level-20 founder and companion sheets, repeated requests and roster comparison. The historical pin case passed separately after the letter fix. The engine and protocol suites, 32 expedition tests, content validations and server library passed. Scores 18–20 are accepted and 21 rejected. All paths fit the tested sheet and four-foe envelopes within 4,096 bytes. Full-company projection is sampled separately. Affected Clippy and WASM passed. Native tests passed across runs. The vault rotation case returned PermissionDenied once and passed alone without code changes. Cause unresolved.
- Configuration tests covered migration, read-only validation, repeated setup, credentials, trust and invalid ports. Local Caddy 2.11.9 with an isolated certificate and verified TLS receiver distinguished IPv4 and IPv6 clients, ignored an untrusted chain and overwrote spoofed identity. The Accounts test checked normalized rate-limit buckets. Synthetic Compose models verified direct 8443, standalone 443 and 8443 → 443 without HTTP. These were separate checks. No live Docker NAT source attribution, public ACME renewal, Windows rehearsal, full deployment suite or external proxy verification was performed. Verify the actual peer and both certificate chains on site.
