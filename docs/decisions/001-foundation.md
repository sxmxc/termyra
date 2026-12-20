# ADR 001 · Local connectivity foundation

Browser implementation and binding generation superseded by [ADR 008](008-unified-client.md).

Accepted for P0 and the P1 slice.

- Use one local Rust server process per configured realm and one Compose database. This exercises real persistence with low operating cost. P1-04 added configurable loopback addresses for concurrent local servers. Realm identity is operator-assigned and stable. Unknown version keys fail closed, and updates require deliberate schema and data migration.
- Define tagged Serde messages and versioned rule identifiers in Rust. The original browser used generated TypeScript declarations. Both clients now compile the Rust models directly. Static types cannot validate incoming JSON, so both clients also validate at runtime. Share no simulation implementation with clients.
- Use Node scripts for cross-platform checks because the web build already requires Node. Use GitHub Actions provisionally since the repository had no host. The same commands run locally on Linux. CI also uses a Linux pseudo-terminal and Chromium for client checks. Keep PostgreSQL in Docker and run apps directly for fast iteration.
