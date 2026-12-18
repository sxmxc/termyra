# Termyra · P4-A8 owner review

On main the owner approved A6, A7 and native remembered login through 927463b. Checkpoint 619e5b7 records approval and a064b30 adds the private realm read. A8 awaits gameplay and visual review. A9 has not started. No push, deployment or changes to the owner's installation.

## Update and play

For the existing [development installation](development.md#container-workflow), activate with `source .venv/bin/activate`. Run `just realm list` and wait until the realms are vacant. Run `just db-backup`, `just rebuild realms`, `just rebuild web`, `just status` and `just cli` in order. Reload PUBLIC_ORIGIN. Keep pinned releases. No migration is required. Play stays at v11. Deploy realms before clients because older realms can close on the new v12 character read.

Use the [sheet controls](playing.md#live-character-sheet) from roster, tavern, board, preparation, exploration and combat. Try filtering skills and inspecting an ability with a spent quick action, then return to the same decision. Compare all 16 pairs per client at `artifacts/review/index.html#sheet`. The optional owner ZIP stays untracked. Fixtures use authored builds and arrange injuries, supplies, conditions and gold. Native images reconstruct PTY cells. Browser images use Chromium. Review narrow, inherited background, monochrome and zoom samples too.

The sheet uses owned grants and saved combat values. There is no independent mutable loadout. Background knowledge is descriptive. Pending origins and both sides of selected traits await approved mechanics. There is no next-level threshold. Missing historical definitions cannot supply labels or source details. The unarmed example simulates missing grants and definitions.

## Evidence on 2026-12-18

- Engine, protocol, native CLI and preview tests passed, including isolated credential rotation on retry with sandbox restrictions lifted. Clippy and WASM checks passed. The catalogue exercised 18 kits across nine classes and 36 abilities. The largest sampled private reply was 3,022 of 4,096 bytes. Continue checking capacity as content grows. The prior play v11 sample reached 3,965 bytes.
- Disposable PostgreSQL `just test-integration server expedition_resume` passed in 3.66 seconds, including pre-entry, ownership, stale session and revision rejection and unchanged combat save and RNG. Authenticated `just verify gameplay` passed with Chromium preparation, filter and return, exploration focus and native combat inspection after a quick action. Both disposable projects were cleaned up.
- The full `just review` process terminated after fight-06. Remaining scenes passed in batches through the same capture function. Focused recaptures covered revised sheet spacing, condition duration, empty resources and legacy labels. No standalone uninterrupted full gallery run was confirmed.
- Inherited limits include intermittent WSS and offline realm failures in earlier combined journeys, live Windows credential storage and unlocked Linux Secret Service checks, broader browser coverage and sustained combat balance. Earlier isolated WSS, authentication and restart checks passed. No full CI, deployment suite, full auth suite, fresh balance simulation or live upgrade was run for A8.
