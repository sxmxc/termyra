# ADR 002 · Shared adventure construction

Accepted for character content and adventure construction. The development agent builds systems and original game content under the owner’s creative direction. Provide documented data formats, diagnostics and tools for independent owner edits and additions without engine changes where existing mechanics suffice. Keep neutral fixtures confined to tests. No runtime AI.

1. Authors define immutable, versioned content with stable IDs, references, variation, weights and constraints. Loading validates shapes, bounds and references before exposing a read-only registry.
2. Explicit layouts supply placement choices. Procedural generation makes choices from the same registry using bounded constraints, weights and a recorded seed and generator version. Both use the same construction operations.
3. Validate every constructed adventure for references, reachability, objective solvability and alternatives to mandatory checks. Reject invalid results with useful diagnostics and bound retries.
4. Instantiate mutable adventure state separately. The headless engine consumes validated state, compatible definitions and commands without branching on layout origin.
5. Persistence records compatible versions, initial layout, seed and RNG state, ordered commands and saves. Resume without rerolling. Verify both paths through identical replay and rejection tests.

6. Separate identity and presence, conversation graphs, quests, campaign membership and expedition layouts in the [catalogue](../../content/README.md#stories). Each NPC references one dialogue resource containing all its greetings and named nodes. Edit that resource directly for later appearances. A campaign can reuse a person without owning their dialogue. A placed feature references one definition and owns its local state. Rules use explicit facts and links. No sentence determines layout or grants an operation.
7. Permit additions only when removing new lookup keys and appended choices reproduces the prior mechanics, ordered draws and references. New chapter membership can only append fresh quests. Independent postings must leave the ordinary draw and every issued source intact. A new campaign cannot silently restrict an existing quest. Register additions and repin saves atomically. Keep structural save compatibility independent.

## Current construction boundary

[Generated and explicit coordinates](../../crates/engine/src/adventure/layout.rs) share room construction. The Director supplies procedural offers with family, Keeper, incident, seed and referral constraints. [Explicit adventures](../../content/README.md#stories) supply their own identity, rooms, connections, placements, destination and optional [requirements](../../content/README.md#explicit-expeditions). Live facts and custody determine eligibility through extraction. Only settlement records completion. Departure pins the source and seed. Resume reconstructs that source to check saved references. Both use the same expedition, exploration, combat, inventory, withdrawal, death and settlement paths. The board derives available stories from private facts independently of generated offers.
