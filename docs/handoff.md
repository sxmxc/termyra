# Termyra · P4 in progress

A6, A7 and remembered login were approved at 927463b and A8 at 85fb450. A9 direction is accepted, gameplay and visual review remain open. P4 is not ready for owner review. [TODO](../TODO.md) owns remaining work.

The 8a83388 handoff records A9 corrections (2abad94, 4572b28), package consolidation (d2d0fd0), versioning (b3a865f) and runtime metadata (05003ff). Inherited evidence covers pinned legacy catalogue resolution, duplicate gear, boss loot, variable inventory pages and an authenticated cache and restart journey. The prior gallery at artifacts/review/index.html#inventory predates P4 company work. The owner removed extracted references and supplied a Company ZIP outside Git. Preserve both changes.

## Current evidence

On 2026-12-19 after fae5f62, exercised the offline company prototype through departure. The founder [merchant](playing.md#merchant-and-storage) uses inventory 15. Engine tests passed for inventory, boss drops, quotes, protection, storage, buyback and save reload. A disposable PostgreSQL test verified duplicate purchase, stale control and handoff. The shared controller test covered typed quantity, cancellation and menu confirmation. Protocol tests passed. Full client journeys and gallery comparison remain open.

The merchant buys at half price rounded down. Specials replenish after successful extraction with the boss defeated. Storage grows by ten slots per upgrade to ninety. Keep the [coordinated backup and rollback](development.md#inventory-review) and avoid older writers. No version bump or deployment. The merchant checkpoint is 980fbab.

Gameplay 16 adds [company controls](playing.md#company), separate candidate randomness, reserve swaps, manual initiative, ally support, rescue, lead selection and assisted checks. Starter kits stay with recruits. The default fee is 8 gold. Engine tests covered all four actors with save reload, invalid rescue and founder recovery. The isolated PostgreSQL company test raced hires and handed off a four-member boss battle between controlling sessions. This is not a process restart. WASM lint passed before lead selection. Company checkpoint 43f9c57 precedes member sheets and gear allocation. A focused test verified preview, duplicate rejection and return on dismissal. Next finish progression, then complete the remaining integrated outcomes in TODO.md.

At fddd391 the isolated company check also read candidate sheets and active inventories. Gameplay 17 adds [advancement](product/mechanics.md#advancement). All 23 expedition tests passed with 27 paths through cap, promotion retry rejection, a level-five reload, rescue XP, reserve shares and second departure. Seventeen client preview checks passed. The next live check extends the solo journey through recruitment, leader selection and a disposable active-company process restart.

Advancement checkpoint 5ea71bf passed focused Clippy and protocol checks. The journal adds eight prior summaries alongside the latest receipt and saves terminal snapshots in the existing history transaction. Abandonment lost field loot, retained XP and survived reload in the focused test. The initial live attempt used the wrong Python interpreter. A subsequent run timed out in realm selection. Rechecking with the virtual environment and an explicit wait for the normal realm.
