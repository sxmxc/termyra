# Verification procedures

Use the [change matrix](../../AGENTS.md#verification-matrix) to choose checks. Run commands from the repository root. Documentation-only edits need source comparison, path and link checks, review of new files and `git diff --check`. Also run `git diff --cached --check` when changes are staged.

## Setup and complete checks

Follow [local setup](../../README.md). `node scripts/setup.mjs` starts Compose and runs npm ci. For web-only work `npm --prefix apps/web ci` installs locked packages without PostgreSQL. Native and protocol unit tests also run without PostgreSQL.

Workspace tests also require the Compose Mailpit SMTP listener on 127.0.0.1:1025. Inspect both synthetic messages in the local inbox. Account SQLx tests apply their own migration on an empty database and rerun after insertion. Never apply account migrations to the realm database.

For database work, confirm any exported DATABASE_URL points to a disposable development instance. SQLx tests create isolated databases and require database creation rights. Direct Cargo invocations do not use the Node password-to-URL helper. Supply DATABASE_URL in the environment for the full server or workspace suite. Alternatively run `node scripts/check.mjs` to derive the local URL from POSTGRES_PASSWORD in .env when DATABASE_URL is absent. Never print credentials or use a production instance.

[CI](../../.github/workflows/check.yml) runs setup, `node scripts/server.mjs migrate` and `node scripts/check.mjs`. The [check script](../../scripts/check.mjs) stops at the first failing command. Rerun after fixes. The table lists each stage.

| Command | Evidence |
| --- | --- |
| `cargo fmt --all --check` | Rust formatting |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Rust lint including test targets |
| `cargo build --workspace --locked` | Debug build using the lockfile |
| `cargo test --workspace --locked` | Key and label handling, serialization, rule binding, readiness handler and live socket exchanges |
| `cargo run --locked -p protocol --example types -- --check` | Generated declaration drift |
| `npm --prefix apps/web run lint` | Biome checks within configured file scope |
| `npm --prefix apps/web run test` | Node decoder tests |
| `npm --prefix apps/web run build` | Strict TypeScript and production bundle |

The check script does not launch either client, inspect visuals, test an upgrade from a prior schema or build Rust release artifacts. Use `cargo build --release --workspace --locked` for release verification. CI runs the following additional step.

## Linux client lifecycle

After the full check, use a Python 3.14 virtual environment. CI installs Playwright for Chromium, pyte for terminal screen assertions and websockets for controlled negotiation and close observation.

```sh
python3 -m pip install -r scripts/requirements.txt
python3 -m playwright install --with-deps chromium
node scripts/lifecycle.mjs
```

An installed Chromium can be selected with CHROMIUM_PATH. The check uses ephemeral loopback ports, launches Vite and debug binaries, registers both example IDs in the disposable development database and terminates its children. Expect a narrow terminal capture, probe timings and a lifecycle success message. Local Linux debug baseline on 2026-12-17 with both clients connected, 100 alternating health/readiness requests and four workers measured p50 4.09 ms and p95 10.23 ms. This measures local request overhead including connection setup. No release target has been set.

## Choose meaningful evidence

| Risk | Appropriate test | Insufficient evidence |
| --- | --- | --- |
| Invalid configuration | Unit-test rejected values and confirm the persisted binding survives conflicting registration in PostgreSQL | Only parsing a valid example |
| Protocol compatibility | Compare serialized JSON and both decoders, then exchange real frames with the server, including wrong versions | A Rust round trip or generated file check alone |
| CLI or browser lifecycle | Drive a pseudo-terminal and a real browser end to end. Observe cancellation, focus, retry and cleanup | Mocking the connection being tested or only compiling |
| Concurrent gameplay, when introduced | Race real database transactions and check final owner, outcome and reward count | Checking one successful response |
| Dice and simulation, when introduced | Property-test bounds, overflow and invalid syntax. Replay fixed transcripts with a save boundary and compare events, state and next draw | Matching only a final score |
| Procedural generation, when introduced | Validate reachable objectives and alternate paths over a seed corpus. Save failing seeds as regressions | Inspecting one attractive map |
| Network performance | Measure representative load, latency, saturation, memory and recovery against a recorded baseline | Timing a single local handshake |

For defects reproduce the original failure, add a regression test where practical and verify the fix. Preserve existing integration coverage. Use fakes only for surrounding dependencies. Describe unavailable checks and their impact separately from successful results.

## Interactive smoke test

1. Follow the README launch commands with the server initially stopped. Attempt connection in both clients. Verify a useful failure and retry action.
2. Start the server. Check HTTP 200 from both probes. Connect using the keyboard. Compare title, realm and ruleset with the selected JSON. Compare protocol version with VERSION in crates/protocol/src/lib.rs.
3. Resize both clients. Inspect text wrapping, focus and visible controls. Disconnect and reconnect. Stop the server while connected and check recovery. Quit the terminal client and check echo, cursor and original screen.
4. For realm changes, restart with REALM_CONFIG pointing to the Hardcore example. Verify its distinct identity. Change only the ruleset of a registered ID in a temporary copy. Expect startup rejection. Restore the original settings and confirm the original binding still works.
5. Record platform, scenarios and observations. Stop test processes and preserve local data.

## Secure stack

After the secure local launch in README, run `ACCOUNT_CA="$PWD/target/pki/caddy/pki/authorities/local/root.crt" python3 scripts/secure.py` with the lifecycle dependencies and NSS certutil on Linux. The harness imports only the development root into temporary Chromium trust storage, tests both rejection and trusted access, and exercises both WSS paths. Keep generated captures in target.

With ACCOUNT_CA exported, `python3 scripts/registration.py` runs real HTTPS races and Mailpit checks against the local stack. It deliberately expires only its own random synthetic record in sud_accounts. The secure harness also registers and verifies via keyboard on both clients. These tests leave synthetic accounts and messages in place. A burst of reruns may require a minute for the source limit to reset.

Stop the local account process only. With Caddy running, debug binaries built and ACCOUNT_CA exported, run `python3 scripts/sessions.py`. It owns the account listener, exercises a failed SMTP port, restarts the service and tests invalid login, concurrent sessions, CSRF, revocation, idle and absolute expiry and throttling. It uses random synthetic records and leaves the account service stopped.
