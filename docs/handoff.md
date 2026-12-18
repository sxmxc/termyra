# Termyra · P4-A6 owner review

Stop for gameplay and visual approval. P4-A7 through A14 remain open. TERM-01 and P4-INFRA remain accepted. The inherited baseline is dcbb55f, including explicit realm replacement on rebuild. No deployment or modification of the working installation was requested.

## Play and inspect

Use [development rebuild instructions](development.md#container-workflow) when realms are vacant. Rebuild realms before web and launch the current CLI. Play v8 requires matching clients. Use a character without a prior play record for the new families. Previously initialized boards and expeditions remain pinned to their original release. No existing save was upgraded in place. Keep both trust domains and all release rows.

The [player commands](playing.md#exploration-commands) and [authoring rules](../content/README.md#solo-expedition-content) describe the new behavior. Review artifacts/review/index.html for native and Ratzilla pairs. Inspect the cost of optional checks, pack pressure and room variety before approving [checkpoint 3](design/gameplay/README.md#corrective-sequence-and-acceptance).

## Evidence

- e1fee5b added family construction and interaction rules. 032526a added the discovered projection. 149cae7 integrated both clients. The disposable gameplay journey at this stage exercised authenticated entry, lever investigation, a secret cache, backtracking, client handoff, combat and settlement. Its end condition accepts victory, rescue or Normal revival. It does not identify which occurred.
- afe1b67 includes subsequent board compression, size estimates, check consequences, separate gold collection, disclosure and presentation corrections. Targeted headless checks covered 256 reconstruction seeds, all 36 family, size and tier combinations, explicit paths, repeated actions, combat outcomes, legacy RNG and invalid sources. Maximum observed discovered scene in the server sample was 2,084 bytes. A 24-contract board fit the wire budget.
- Four isolated PostgreSQL expedition tests passed in 5.59 seconds, including concurrent search retries, rejection with unchanged saved state, pinned release replacement, rollback, legacy home and settlement. No working databases were used.
- Protocol and shared client tests, Clippy, formatting, web checks and focused Chromium input checks covered the affected surfaces. The gallery was regenerated and affected previews recaptured after correcting map overlap. A browser check exercised focus, Tab and Shift+Tab, expanded map, pointer chat and draft recovery. One optional native tavern PTY test remains ignored by default.
- The integrated journey was not repeated after the follow-up refinements. Live process restart evidence is inherited from d82ac35. Current persistence evidence uses serialization and fresh sessions. No deployment suite, production rollout or blanket content migration was performed.

## Review limits

All three families share the solo keeper objective and interaction rules. Entrances introduce the lever and key clue. The first guard protects access to the optional vault. Hazard names vary by family and use the same provisional damage. No new equipment bonuses were inferred from descriptive grants. Recent command and narration buffers are client-local. Resuming loads the latest authoritative result and persistent world state. In dungeons, presence exposes the realm count and whispers use known contacts.
