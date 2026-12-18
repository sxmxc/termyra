# Termyra · P4-A6 owner review

Await owner gameplay and visual approval. TERM-01 and P4-INFRA remain accepted. P4-A7 has not started. The starting point was 51ebe0a. No deployment or push was performed.

## Play and inspect

Read the [controls](playing.md#exploration-commands) and open artifacts/review/index.html locally. Compare explore-hidden and explore-secret, inspect the map, and try search, investigation and family techniques with different classes. The gallery uses real generated graphs with arranged cleared trails for deep views. Ambiguity and overlay boundaries use presentation fixtures.

For the existing [development installation](development.md#container-workflow), check `just realm list` and wait for vacancy. Back up with `just db-backup`, then use `just rebuild realms`, `just rebuild web`, `just status` and `just cli`. Reload the browser at PUBLIC_ORIGIN. Realm startup applies migration 0005. Use matching play v9 clients. A prior board or expedition stays pinned until resolution. A compatible replacement board introduces [release 3](../content/README.md#solo-expedition-content). Preserve release rows with history and saves.

## Evidence and limits

- cf5469d and ee8894f cover generation, discovery, compatibility, shared input, map and preview export. A 256-seed sample gave 40 combinations of opening degree, first adjacent encounter, loop, lock and secret presence. The largest sampled disclosed scene was 2,610 bytes.
- Service-free Rust tests, focused command and content checks, native and WASM Clippy, tooling and gallery checks passed. Verified background inheritance and monochrome with native terminal output. Reviewed native and Ratzilla captures including the corrected large map.
- Four isolated PostgreSQL expedition checks passed in 4.48 seconds with upgrade rollback, concurrent retry, legacy hydration, incompatible release retention, combat and settlement. These use reconstructed legacy data. Process restart evidence remains inherited from d82ac35.
- The isolated gameplay journey passed with browser zoom, exploration, native handoff, combat and settlement. Separate social and character journeys passed using the same package. Subsequent map label, command history and equipment compatibility refinements received focused checks. No second full journey or optimized browser package was requested.
- ecf7af8 groups 42 public recipes. See [verification selections](testing/checks.md). The full CI sequence, separate auth selection, deployment rehearsal, Windows and a real installation upgrade were not run. The deployment probe now waits for an empty realm and follows displayed exits.
