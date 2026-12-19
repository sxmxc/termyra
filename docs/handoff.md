# Termyra · P4-A9 inventory review

The owner approved A6, A7 and remembered login at 927463b and the six-tab A8 character sheet through 85fb450. The approval is recorded in c9c99ed. A9 awaits gameplay and visual review. A10 remains pending. Local checkpoints 981004a and 04bfcd6 cover inventory, persistence and loot. Checkpoint 9eef9b6 covers both clients and capture tooling. The owner's status display edits are separate at 2c8965b and d48fde4. Nothing was pushed or deployed.

## Update and play

Follow the [development update steps](development.md#inventory-review). Keep archived play releases. Upgrade realms first for inventory v13, then both clients. Ordinary play remains v11 and inspection v12. No schema migration is needed. Existing saves derive missing inventory on read and persist it on the next accepted change. Avoid older writers after that point.

Try the [pack and loot controls](playing.md#inventory-and-loot). Check a two-handed trade, compare a room item before taking it, try a tonic during combat and review a receipt with I then R at the inn. The owner archive remains unchanged and untracked. Open artifacts/review/index.html#inventory for 24 paired comparisons per client plus size, zoom and monochrome samples. Native images reconstruct PTY cells. Browser images use Chromium and Ratzilla Canvas. The shared renderer keeps the actual class resource, six-tab sheet, room terminology and compact layout. The fixtures arrange loot, injuries and outcomes.

## Evidence on 2026-12-19

- The content and protocol suites passed. Final focused checks covered 16 expedition tests, 3 server projections and 26 shared client tests. The 18 starting kits across nine classes fit the minimum load allowance on the tested builds. The inventory exporter exercised 54 separate rings and measured 2,891 bytes per largest sampled page, rising to 3,529 of 4,096 bytes with extended labels. Clippy and WASM checks passed.
- Disposable PostgreSQL expedition tests covered competing inventory changes, stale control, replay, settlement, discovery and resumption. The legacy upgrade test exposed premature attribute restoration. After deferring the fallback it passed on retry.
- Isolated authenticated gameplay passed after an interrupted attempt. A browser acquired, dropped, recovered and equipped the seeded mine helmet. The sheet matched the armor comparison. Native handoff, combat tonic use, completion and reopening the character retained the expected state. The final take-all feedback was checked separately through engine and projection tests.
- The focused gallery used the existing capture and review index functions. No uninterrupted full gallery, full CI, live upgrade, cross-browser matrix, dedicated inventory process restart or extended balance simulation was run. Earlier isolated restart and authentication checks predate A9.

## Review limits

Only healing tonics are authored. Starting implements occupy Back without additional spell bonuses. The Cinder Staff changes ability power. Training determines equipment eligibility. Quest keys use the existing run lifetime. A pre-inventory pinned release retains its combat and dungeon definitions and borrows absent inventory definitions from the installed catalogue. Preserve those IDs and effects across future changes. The sheet summarizes unusually large holdings and the pack provides the details. Review the strength formula, thematic drops and mixed-stock loss rules before approving A9.
