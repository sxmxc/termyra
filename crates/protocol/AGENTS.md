# Shared wire contract

Rust definitions in src/lib.rs own the Serde JSON tags, fields, version, byte limit and ruleset keys. Keep the crate independent of databases, HTTP, socket IO, client rendering and authoritative simulation. Use structured messages with explicit meaning. Never embed terminal control sequences or browser markup.

## Change procedure

1. Compare old and new serialized examples in both directions. Check peer handling of unknown fields. Adding a field can break a strict decoder. Keep protocol versions independent from ruleset versions.
2. For incompatible changes define the version transition, supported combinations and deployment order. Keep a recognizable hello and incompatible response where possible. An unsupported hello version gets the server version and closure. Malformed or unknown variants must never enter a successful state.
3. Update Rust types, Serde fixtures, server transitions, CLI handling and browser runtime checks together. Validate byte limits, tags, ranges and control characters. Check the generator includes every new referenced type.
4. From the root run `cargo run --locked -p protocol --example types`. Review and include the generated apps/web/src/protocol.ts. Never patch generated output. ts-rs declarations do not enforce Serde constraints at runtime.
5. Run `cargo test --locked -p protocol`, `cargo run --locked -p protocol --example types -- --check` and `node scripts/check.mjs` after [setup](../../README.md). Exercise both clients with valid, incompatible and malformed replies. Test exact field names, unknown fields, size boundaries and repeated requests.

When introducing requests beyond hello, define stable machine-readable error codes, safe details, request correlation and allowed responses per state. For mutations specify the idempotency scope, duplicate response and conflicting reuse behavior. Do not infer authorization from a request ID.
