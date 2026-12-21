# Shared wire contract

Rust definitions in src/lib.rs own the Serde JSON tags, fields, versions, directional WebSocket byte limits and ruleset keys. Keep the crate independent of databases, HTTP, socket IO, client rendering and authoritative simulation. Use structured messages with explicit meaning. Never embed terminal control sequences or browser markup.

## Change procedure

1. Compare old and new serialized examples in both directions. Check peer handling of unknown fields. Adding a field can break a strict decoder. Use comparisons to detect breaks. Support retired versions only by owner request.
2. For incompatible changes define the version transition, supported combinations and deployment order. Keep a recognizable hello and incompatible response where possible. In diagnostic v1 an unsupported hello version gets the server version and closure. Malformed or unknown variants must never enter a successful state.
3. Update Rust types, Serde fixtures, server transitions, CLI handling and browser runtime checks together. Validate byte limits, tags, ranges and control characters.
4. Both clients compile the same Rust wire types. Regenerate OpenAPI requests with `just generate` after account changes.
5. Run `cargo test --locked -p termyra-protocol`, `just verify wasm` and affected consumer tests. Exercise both clients with valid, incompatible and malformed replies. Test exact field names, unknown fields, size boundaries and repeated requests. Check complete UTF-8 JSON messages up to 8 KiB from clients and 64 KiB from realms, including fragmented input.

For admitted sessions and gameplay, define stable machine-readable error codes, safe details, request correlation and allowed responses per state. For mutations specify the idempotency scope, duplicate response and conflicting reuse behavior. Do not infer authorization from a request ID.
