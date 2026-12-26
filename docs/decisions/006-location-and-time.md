# ADR 006 · Persistent locations and private gameplay time

Accepted. The [runtime](../src/content/docs/development/architecture.md) implements the first solo contexts. Applies [account isolation](003-accounts.md) and [shared construction](002-content.md) to the [approved loop](../product/requirements.md).

## Context

Characters may meet at the same tavern but resume different private runs. A connection, a location label or a ruleset cannot identify a character’s current state. A restart, lost reply or chat flood must not change a result.

## Decision

The approved [world canon](../design/narrative/README.md) supersedes selectable starting locations only. Each realm has its own Tin Bell, community and persistent state. One [authored definition](../../content/play/tavern.json) supplies identity and presentation. The realm offers services according to character state. Neither configuration nor a character selects a home. Other settlements remain narrative places and adventure destinations.

Persist the character’s home, private expedition or fallen context in realm storage. Keep an expedition’s rooms and temporary encounters inside its saved instance. Derive Tavern membership from authorized home state. Presence and displayed names cannot establish context.

Resolve the authorized context under the controlling character epoch and valid account lease. Recheck both before mutation. Serialize competing commands, scope receipts to owner and operation, commit before reply and reject conflicting replay. Persist compatible content, engine, generator and ruleset versions, layout, seed, RNG algorithm and state, ordered commands and committed outcomes. Fail safely on incompatible versions. Rejection leaves state and random streams intact.

Only accepted gameplay actions can change simulation time. Operational timers fence access independently. Keep presence and messaging outside the deterministic engine with bounded resources and independent failure handling. Shared information may be offered to players. Any information affecting a private decision must become an explicit reproducible input. Social traffic cannot advance the run.

## Consequences

Persistent context enables direct resume without background ticks or reliance on a socket or another player. Test two owners at one place, independent realms with identical labels, editorial renaming, departure and return, concurrent admission, interrupted commits, restart replay and social outages.
