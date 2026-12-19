# ADR 002 · Shared adventure construction

Accepted for P3 character content and adventure construction (historical P8, previously planned from the original P5, now integrated in P4). The development agent builds systems and original game content under the owner’s creative direction. Provide documented data formats, diagnostics and tools for independent owner edits and additions without engine changes where existing mechanics suffice. Keep neutral fixtures confined to tests. No runtime AI.

1. Authors define immutable, versioned content with stable IDs, references, variation, weights and constraints. Loading validates shapes, bounds and references before exposing a read-only registry.
2. Explicit layouts supply placement choices. Procedural generation makes choices from the same registry using bounded constraints, weights and a recorded seed and generator version. Both use the same construction operations.
3. Validate every constructed adventure for references, reachability, objective solvability and alternatives to mandatory checks. Reject invalid results with useful diagnostics and bound retries.
4. Instantiate mutable adventure state separately. The headless engine consumes validated state, compatible definitions and commands without branching on layout origin.
5. Persistence records compatible versions, initial layout, seed and RNG state, ordered commands and saves. Resume without rerolling. Verify both paths through identical replay and rejection tests.

These are design boundaries. Introduce modules and formats only as their consumers arrive.
