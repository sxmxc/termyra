# Current runtime

One Tokio/Axum process serves a single configured realm over loopback HTTP. PostgreSQL 18 runs in Compose with a named volume. SQLx applies embedded migrations. Normal startup then registers the realm in a separate transaction. Migration-only startup exits before registration. Conflicting IDs are checked against the locked row. An incompatible version requires an explicit migration. The initial table stores only the ID and versioned ruleset key. Titles and slot limits are startup settings.

GET /health returns 200 while serving. GET /ready checks the matching database row within two seconds and returns 200 or 503. JSON tracing records startup metadata and protocol negotiation. These probes do not authenticate users. There is no reverse proxy, TLS or metrics collector.

## Connection lifecycle

Ratatui/Crossterm and the Vite browser app connect to ws://127.0.0.1:8080/ws. The server accepts an absent Origin for native clients or exactly one HTTP origin at localhost or 127.0.0.1 on port 5173. Origin filtering cannot establish identity. After the origin check, the server admits at most 32 upgrade attempts per one-second global window and holds at most 64 socket permits. This limiter does not cover the HTTP probes. Frames and messages are capped at 4096 bytes. The first receive has a five-second deadline. After welcome, the server waits up to five minutes for one more message or closure. No further application messages are accepted. Clients time out after six seconds and allow manual retries.

The Rust protocol crate defines the JSON contract. The client sends `{"type":"hello","version":1}`. A compatible server sends a welcome with version, title, realm and ruleset. A mismatch yields incompatible with the server version and a close. Malformed input and repeated hellos terminate the session. Clients validate messages before rendering. The browser handles page exit and the native client restores terminal state on normal exit.

## Future boundaries

P2 introduces global registration, authentication, account management, a realm directory and realm-specific authorization before selection. Separate global data from realm-scoped characters, adventures and social data even within one database. Derive ownership from authenticated sessions. No such storage or access is implemented yet.

The future headless Rust engine takes validated commands and returns state and structured domain events. Persist initial state, seed, RNG algorithm and state, engine/content/ruleset versions and ordered commands for reproducibility. Isolate presentation randomness. Save on suspension and resume without time simulation. Serialize mutations and atomically commit final history, rewards and death with deduplication before acknowledgment. Future deployments may split account and realm roles.
