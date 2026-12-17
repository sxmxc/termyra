# Verification

Use [local setup](../../README.md) first. Run node scripts/check.mjs from the root. This is the GitHub Actions check entry point. SQLx tests create isolated databases and run migrations using DATABASE_URL. The runner derives it from .env when absent. Never use production credentials. To run Cargo tests directly export the development URL first.

| Command | Coverage |
| --- | --- |
| cargo fmt --all --check | Rust formatting |
| cargo clippy --workspace --all-targets --locked -- -D warnings | Rust lint |
| cargo test --workspace --locked | Key handling, labels, serialization, rules, startup conflicts, readiness and real socket exchanges |
| cargo run --locked -p protocol --example types -- --check | Generated TypeScript drift |
| npm --prefix apps/web run lint | Biome formatting and lint |
| npm --prefix apps/web test | Runtime decoder rejection and valid responses |
| npm --prefix apps/web run build | Strict types and production bundle |

## Interactive smoke test

1. Start the clients with the server stopped. Attempt connection and verify an error and available retry action.
2. Start the server. Check 200 from both HTTP probes. Use the keyboard to connect both clients and compare title, realm ID, ruleset and protocol version with the configured JSON.
3. Resize the clients, disconnect, reconnect, then quit the terminal and check restored input. Verify browser focus remains on the toggle.
4. Stop the server, switch REALM_CONFIG to the Hardcore example and restart. Verify the new ID and ruleset. Try changing only the ruleset for an existing ID in a temporary config. Startup must reject it.
5. For future gameplay, include ownership, illegal transitions, duplicate requests, replay after save, concurrent resolution and solvability regressions alongside each feature.
