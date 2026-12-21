# ADR 002 · Shared adventure construction

Accepted for character content and adventure construction. The development agent builds systems and original game content under the owner’s creative direction. Provide documented data formats, diagnostics and tools for independent owner edits and additions without engine changes where existing mechanics suffice. Keep neutral fixtures confined to tests. No runtime AI.

1. Authors define immutable, versioned content with stable IDs, references, variation, weights and constraints. Loading validates shapes, bounds and references before exposing a read-only registry.
2. Explicit layouts supply placement choices. Procedural generation makes choices from the same registry using bounded constraints, weights and a recorded seed and generator version. Both use the same construction operations.
3. Validate every constructed adventure for references, reachability, objective solvability and alternatives to mandatory checks. Reject invalid results with useful diagnostics and bound retries.
4. Instantiate mutable adventure state separately. The headless engine consumes validated state, compatible definitions and commands without branching on layout origin.
5. Persistence records compatible versions, initial layout, seed and RNG state, ordered commands and saves. Resume without rerolling. Verify both paths through identical replay and rejection tests.

## Current construction boundary

[Generated and explicit coordinates](../../crates/engine/src/adventure/layout.rs) share room construction. Play still starts from a board offer. Its family, allowed name, size, Keeper, seed and incident plan govern population. Resume regenerates the initial layout to validate saved references. A referral has specific placement and reward rules.

When a real story needs different inputs, change departure and validation together. Reuse the expedition, interaction, combat, settlement and recovery paths. Do not fabricate procedural offers, employers or referrals to represent stories. Authored campaigns remain planned.
