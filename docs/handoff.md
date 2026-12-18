# Termyra · P4-A7 owner review

Release 4 tactical combat awaits owner gameplay and visual approval. A7 implementation was authorized directly. No new approval is recorded for A6 or A7. A8 remains unstarted. No push, deployment or changes to the running installation.

## Play and inspect

Open artifacts/review/index.html and jump to tactical combat. Compare 22 paired states per client, then try the [controls and catalogue](playing.md#tactical-combat). Native images reconstruct captured PTY cells. Browser images use Chromium. Fixtures arrange health, targets, history and overlays. Enemy actions resolve into history immediately. The outcome overlays retain the last battlefield. Narrow layouts shorten names. The zoom example captures the full scrollable page.

For the [development installation](development.md#container-workflow), activate the managed environment with `source .venv/bin/activate`. Run `just realm list` and wait for vacancy. Run `just db-backup`, `just rebuild realms`, `just rebuild web`, `just status` and `just cli` in order. Reload PUBLIC_ORIGIN. Use matching play v10 clients. No new SQL migration is required by A7. Retain all release definitions with their saves and history. Old boards and ongoing duels keep their rules through resolution. A compatible replacement board or new character uses release 4.

## Evidence and limits

- Local checkpoints 2934a89, 542e163 and 282670d cover the release, verification and shared clients. Engine and content tests passed including 11 expedition cases. CLI preview and protocol passed 23 and 9 tests. Native and WASM Clippy passed. The largest measured four-enemy Playing envelope was 4,004 of 4,096 bytes across nine classes, two tonics, effects, extended IDs and 48 source records. The realm trims old records to fit.
- Four disposable PostgreSQL expedition checks passed in 6.42 seconds. The extended rollback, concurrent quick retry and replacement-session check passed in 4.30 seconds. Legacy fixtures are reconstructed. Process restart evidence is inherited from d82ac35.
- One isolated authenticated gameplay journey passed from departure through typed exploration, cancellation, tonic use, native handoff and settlement. Later changes to focus, presentation and multi-target disadvantage received focused browser, capture or Rust checks. Chromium pointer selection, Tab, shrink and recovery, cancellation and history were exercised. A6 social and character results remain inherited. Full CI, a deployment rehearsal, Windows and a live upgrade were outside this verification.
- A temporary deterministic sample covered 2,880 fights with recommended human builds, rested and depleted, including three bosses. A further 1,152 high-threat openings tested escape. No sampled opening downed a fresh hero. Depleted casters struggled against the Widow, especially when spending void damage on immune Echoes. These samples do not establish balance across builds or a full dungeon. Review this matchup and sustained resource pressure before approving.
