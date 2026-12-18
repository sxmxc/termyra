# Termyra engineering consolidation

**TERM-01 is closed.** The owner accepted P4-INFRA, the unified Rust, Ratatui and Ratzilla clients, shared presentation, workspace hygiene, dependency consolidation, lightweight previews and native background inheritance.

Accepted interface foundations cover authentication, realms, roster, attribute allocation, the social tavern, chat, presence, dungeon board and preparation. Exploration and combat presentation provide the starting point for later gameplay work.

## Next milestone

**P4-A6 — Dungeon Generation, Exploration and Discovery** is pending. Keep P4-A6 through P4-A14 open and wait for explicit direction. The [gameplay guide](design/gameplay/README.md) retains the review gates. No mechanics changed in this increment.

## Evidence

- At 8788c75, opening the signed-in form reset seven requested tab selections. Fixtures now select tabs after initialization. The temporary site loads the unchanged browser adapter and uses the preview-only WASM export. The shared sheet groups bounded meters and authoritative status beside tab details at standard widths and stacks them on narrow screens.
- [Focused previews](development.md#scene-previews) cover selected tabs and content, scrolling, modal navigation, browser pointer and keyboard input and resizing. The canonical artifacts/review/index.html includes the corrected pairs at native 80×24 and Ratzilla 112×30. Preserve the approved references and refresh only affected views.
- Earlier disposable gameplay and three-account social checks remain inherited. This increment did not repeat service journeys or deployment tests. Preview fixtures do not submit server mutations. Preserve the existing installation and both trust domains.
