# Termyra · P5 owner review

P0–P4 are complete. P4 was accepted at 72f5f5b. Independent P5 evaluation at fcdaa63 (0.5.0, play 20, content 7) scored 6/10 over 15 starts. Five further outings covered specific questions. Across five families there were two handoffs and one keeper. Preserve the P4 baseline and sibling termyra-playtest-p5 report and screenshots. Neither campaign was repeated. [P5](../TODO.md#p5--dynamic-adventures-and-itemization) awaits owner acceptance. P6 is unstarted.

## Local preparation

Started on clean main at 0b809a6. Preserve the intervening 0.5.1 vault and SHA-2 compatibility, distribution and GitHub work. Gameplay implementation 97251ec prepares client and realm 0.6.0 together for [play release 8](product/mechanics.md#release-8-contracts), gameplay v21 and inventory v19. Accounts stays 0.2.1. Creation 1, inspection v13, social v1, save 2 and migrations stay unchanged. Retain old definitions through settlement. See [Director settings and examples](product/dungeon-master.md).

No working installation changes. During a planned interruption back up with `just db-backup`, run `just rebuild realms`, `just rebuild web` and `just status`, then use `just cli` and reload the browser. After new writes use a compatible reader or coordinate restoration of code and data together.

## Focused replay · 2026-12-19 UTC

Use the expedition tests in `just test content`. Across 128 initial boards the same generator covered five families. Twice Buried examples use crypt offers with zero-based IDs. Inspect the job and witness prompts before committing.

- Seed 5, offer 0, Broken supports. No witness. Forcing the danger cost HP and fever. The safety cordon then resolved without a final check.
- Seed 7, offer 0, Tampered seals. Help could earn sworn proof. The test lead rolled 3 + 5 against 11 and failed, then succeeded at History DC 14 without it.
- Seed 13, offer 3, Broken supports. Physical proof let the lead file the audit without a final roll.
- Seed 45, offer 2, Broken supports. Talk before investigating the contradiction. Force remains available after a failed check.

Tests isolate routes and actions by arranging positions, health, traits and some enemy states. Both Force previews at 1 HP matched execution after serialization. A repeated attempt was rejected. Survey and patrol settlements paid once and named the undone job. A negative investigation trait cost two. An ally referral survived restore and gave proof on Talk. The temporary content test toggled danger at seed 5. Legacy release 7 replay retains the three sites and equipment custody.

Native preview tests check cancellation and one confirmation at 80×24, 112×30 and 48×26, name aliases and reserving Nell before Gear. Review artifacts/review/index.html#field, especially company-53 and company-54. Largest sampled combat and discovered exploration envelopes were 3,962 and 3,405 bytes. These are observations, not exhaustive bounds.

## Verification and remaining review

Pre-bump evidence from the working tree based on 0b809a6 includes 39 expedition tests, engine, source validation, protocol and scene budget checks, affected Clippy targets, formatting, WASM and `just check`. All 41 serial native tests passed. In a later run the unchanged vault test alone reported PermissionDenied. A separate host rerun passed with root-owned sticky /tmp. The sandbox presents UID 65534 and a checkout marker there. No vault changes. `just hygiene` flags existing target/dist and target/distrib. Leave these distribution directories untouched. A clean archive of 97251ec passed the same recipe.

Eight isolated PostgreSQL expedition cases passed. `just verify gameplay` passed with the project virtual environment on PATH. It covered a real browser to terminal handoff, purchase review, exact helmet custody, a failed investigation followed by a successful job and referral, private journal, restart, mitigation, rescue, victory, withdrawal and another departure. The journey arranges seeds, injury and the referred layout. Later wording, combat grouping and settlement log changes have focused coverage only. No live installation or full campaign was used.

The paired field gallery uses 80×24 native and 112×30 browser. Fight compact adds 100×30 native and 48×26 browser. Fight zoom checks 150%. No new multi-user chat journey, other OS testing or owner visual acceptance. Judge the live pace, repeated situations, equipment value and supply demand before accepting P5. P6 remains unstarted.

## Opening decisions and treasure

Temporary diagnostic using recommended human builds, first three hires, first eligible promotions and rested companies. For each class and tier use the same 100 offer seeds, arrange first open contact with a Shroud Moth and mixed escorts and compare alarm with safety. Count immediate defeats across founder openings only. No simulated journey or victory estimates.

| Founder / hires | First action | Openings | 7 alarm | 8 alarm | 8 safe |
| --- | --- | --- | --- | --- | --- |
| 11 / 5 Hard | Starfall | 28 | 51 | 43 | 51 |
| 11 / 5 Hard | Rain of Arrows | 38 | 34 | 24 | 35 |
| 12 / 11 Dire | Starfall | 27 | 71 | 56 | 72 |
| 12 / 11 Dire | Rain of Arrows | 41 | 59 | 41 | 59 |

Against the alerted leader, the strongest single attack by maximum roll scored 24/16 immediate defeats for Mage and 19/20 for Ranger (Hard/Dire). The first free single scored 10/8 and 30/28 respectively. Both area skills cost two points and interrupt. Crush can be blocked and safety avoids extra opening guards. No universal health changes. In a separate depleted, feverish contact, taking Ember restored points and left Defend available in the same round. Conserving it also allowed Defend. Fever persisted and a second quick drink was refused. The sample does not establish sustained supply demand.

For 256 boards per tier, move a human Mage to the job and attempt Resolve once per offer. Across 502 rolled prizes at each tier, Common/Uncommon/Rare/Epic/Legendary/Unique counts were 126/243/105/0/0/28 at Low, 38/260/115/44/0/45 at Deadly and 17/250/117/62/7/49 at Dire. This isolates job equipment. Keep existing source bonuses, thresholds and price trade-offs provisionally.

## Inherited release 7 evidence

Development builds before the application version increment passed focused engine, protocol, content and scene checks. The 128-seed test visits all 12 cases, excludes the keeper from tested paths and removes ordinary guards to isolate actions. It checks rejection, save replay, forced completion, referral, secured and lost instances, sale, buyback, storage, loans and dismissal. A wounded sentry honored its forecast and changed one later attack. Sampled maxima were 3,962 bytes for combat, 3,131 for exploration and 2,980 for inspection. Eight isolated PostgreSQL expedition cases passed across the initial run and focused upgrade rerun. The legacy case now checks release 7 and job assignment after a failed commit and concurrent retry.

The isolated gameplay journey used arranged offers, injuries and public controls. It checked the Steel Pit Helmet across native handoff, comparison, exact sale and buyback, storage and a companion loan. The Borrowed Seal used witness help, a failed investigation, a successful resolution, a prize and a referral. The next mine kept the earned referral with an arranged collapse seed and tier. Restart retained the active company, lead and gear. Securing the cut slowed the patrol, followed by prayer, three manual actors, rescue, victory, withdrawal and a higher tier. This predates the final receipt wording and unrelated Debt Collector bane correction. Focused checks cover those edits. No independent P5 campaign was run.

Clippy, WASM, static and hygiene checks passed. All 38 native tests passed serially. The vault test reported PermissionDenied in a concurrent run and passed alone. Its cause remains unconfirmed. Initial gallery capture was interrupted by a concurrent build replacing the preview binary. The remainder passed using a temporary copy. Run previews separately. Inspect artifacts/review/index.html#field, company-47 through company-52 on both platforms. The gallery uses pre-bump builds.

## Provisional balance

Six seeds per condition, Human Bard founder, recommended build, first hires, weakest target and maximum affordable damage. Compare single hits with choices weighted by target count. The diagnostic placed an inhabitant or keeper at first contact. No travel attrition or tonic use. Damage counts direct enemy hits after decisions, actions count executed intents after decisions, and points are total player costs. Median rounds use the upper middle win. Each row totals six wins.

| Levels and strategy | Median rounds | Decisions | Enemy actions | Damage | Points |
| --- | --- | --- | --- | --- | --- |
| 13 with three level 5 hires, tier 3, single | 4 | 81 | 20 | 58 | 101 |
| Same, area allowed | 3 | 68 | 15 | 55 | 87 |
| Four level 20, tier 5, single | 3 | 66 | 19 | 112 | 87 |
| Same, area allowed | 2 | 40 | 10 | 30 | 57 |
| Same, area allowed, empty starting pools | 3 | 72 | 26 | 112 | 26 |
| Same, rested, generated armor bonus, defend against any Crush through round five | 4 | 76 | 41 | 152 | 75 |

The generated +1 AC piece alone changed no aggregate result in these contacts. Blanket guarding cost attacks. A level 5 pair took 38 decisions with area options versus 47 without, but net HP loss rose from 32 to 41. Level 1 solo Bard patrols took a median one round, keeper fights three or five when depleted. Across all nine classes, tier 5 solo single-target wins varied from three to six per six seeds with a median eleven rounds among rested winners. Full companies won all 54, median three. Burst remains strong. No general health increase was applied. Check skilled defensive play, depleted travel, item upgrades and the value of recruitment independently.

## Inherited P4 closure

**Complete and owner accepted at 72f5f5b**

Started on clean main at 29855d8 on 2026-12-19 UTC. Keep the [private campaign](playing.md#company) and [backlog](../TODO.md) together for acceptance. The owner approved provisioning, shared Rust clients, TERM-01, checkpoint 2 at c77aa1b, A6, A7 and remembered login at 927463b and A8 at 85fb450. The owner accepted A9 inventory, equipment and loot, recruitment, management, formation, manual company combat, trade, storage and allocation, level 20 and all 27 paths, generation and objective alternatives, death, recovery, outcomes and settlement, final corrections and shared native and Ratzilla gameplay. Balance remains provisional. The independent 6/10 predates corrections. Authorization for P5 followed this acceptance. P6–P8 remain pending.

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
