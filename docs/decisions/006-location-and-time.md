# ADR 006 · Persistent locations and private gameplay time

Accepted for future gameplay. The [runtime](../architecture/system.md) still ends at P3. Applies [account isolation](003-accounts.md) and [shared construction](002-content.md) to the [approved loop](../product/gameplay.md).

## Context

Characters may meet at the same tavern but resume different private runs. A connection, a location label or a ruleset cannot identify a character’s current state. A restart, lost reply or chat flood must not change a result.

## Decision

Use stable realm-scoped references for persistent places. Separate versioned location definitions and service capabilities from realm configuration, which designates a starting location independently of the named ruleset. Keep mutable character context in realm storage. Represent a private adventure’s internal locations and temporary encounter state within its saved instance. Never infer location from presence or bake a tavern constant into navigation, persistence or wire contracts.

Resolve the authorized context under the controlling character epoch and valid account lease. Recheck both before mutation. Serialize competing commands, scope receipts to owner and operation, commit before reply and reject conflicting replay. Persist compatible content, engine, generator and ruleset versions, layout, seed, RNG algorithm and state, ordered commands and committed outcomes. Preserve old releases or migrate explicitly. Fail safely on incompatible versions. Rejection leaves state and random streams intact.

Only accepted gameplay actions can change simulation time. Operational timers fence access independently. Keep presence and messaging outside the deterministic engine with bounded resources and independent failure handling. Shared information may be offered to players. Any information affecting a private decision must become an explicit reproducible input. Social traffic cannot advance the run.

## Consequences

A persistent context costs validation and compatibility work, including transition of existing P3 characters. It enables direct resume without deriving gameplay from a socket, running background ticks or depending on other players. Test two owners at one place, identical presets with different starting places, concurrent admission, interrupted commits, restart replay and social outages. Defer schemas, travel, algorithms, clock units and social topology until required.
