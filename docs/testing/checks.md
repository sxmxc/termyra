# Verification procedures

Use the [change matrix](../../AGENTS.md#verification-matrix) to choose checks. Run commands from the repository root. Documentation-only edits need source comparison, path and link checks, review of new files and `git diff --check`. Also run `git diff --cached --check` when changes are staged.

## Setup and complete checks

Follow [local setup](../../README.md). `node scripts/setup.mjs` starts Compose and runs npm ci. For web-only work `npm --prefix apps/web ci` installs locked packages without PostgreSQL. Native and protocol unit tests also run without PostgreSQL.

Workspace tests also require the Compose Mailpit SMTP listener on 127.0.0.1:1025. Inspect both synthetic messages in the local inbox. Account SQLx tests apply their own migration on an empty database and rerun after insertion. Never apply account migrations to the realm database.

For database work, confirm any exported DATABASE_URL points to a disposable development instance. SQLx tests create isolated databases and require database creation rights. Direct Cargo invocations do not use the Node password-to-URL helper. Supply DATABASE_URL in the environment for the full server or workspace suite. Alternatively run `node scripts/check.mjs` to derive the local URL from POSTGRES_PASSWORD in .env when DATABASE_URL is absent. Never print credentials or use a production instance.

[CI](../../.github/workflows/check.yml) runs setup, `node scripts/dev.mjs normal migrate` and `node scripts/check.mjs`. The [check script](../../scripts/check.mjs) stops at the first failing command. Rerun after fixes. The table lists each stage.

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
python3 -m pip install -r tests/requirements.txt
python3 -m playwright install --with-deps chromium
node scripts/check.mjs --e2e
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

## Secure stack and test ownership

Run `node scripts/check.mjs --unit` for database-free checks, `--integration` for the Rust workspace with SQLx and Mailpit, or omit the flag for both. Run `--e2e` on Linux after setup with Caddy 2.11, NSS certutil and the Python environment above. The suite owns ephemeral listeners and a private CA. It deliberately expires only generated records in sud_accounts and leaves synthetic messages and identities in place. It covers SMTP failure, retries, restarts, registration, verification, recovery, races, invalid login, CSRF, revocation and both clients.

Keep Rust tests close to services and browser tests in apps/web. Python remains limited to cross-process checks. Its Linux PTY, termios, pyte and Playwright support terminal restoration, browser focus and real services in one process tree. Windows lacks these PTY APIs. Maintain pinned test dependencies in tests/requirements.txt together. Replacing this harness with separate browser and terminal frameworks would duplicate process and failure cleanup.

## Environment independence and deployment

Ordinary verification runs format, static checks, contract generation, web build, component tests, PostgreSQL isolation tests and Mailpit delivery. CI also runs the Linux HTTPS journey and `node scripts/check.mjs --deployment`. Run these explicitly after changing networking, configuration or trust. The HTTPS suite advertises Normal on another host, port and path, keeps Hardcore same-origin and checks both real clients with and without CA trust, browser restart, saved native connection options, origin rejection, directory and ticket failures, interrupted sockets and revocation. It writes browser PNGs, styled pyte buffers and a standalone index.html in target/review. Copy the baseline captures to target/before before changing the clients to include comparisons. Use isolated test accounts only. The journey stops the supervised Hardcore process to verify offline selection and continued Normal entry. Set TEST_KEYRING=1 only under a disposable unlocked Linux Secret Service to require native restoration. Ordinary CI need not provide that service.

The deployment suite needs a local Linux Docker daemon with bind mounts, Node 24 and the Python test dependencies. It creates a randomly named project, provisions fresh credentials including URL punctuation, parses the base and development Compose models, builds images and checks both published and private paths. It registers through verified IPv4-literal HTTPS and Mailpit on ephemeral ports, recreates the project with a different hostname and checks the original CA and login. A separate client bridge sees only Caddy as game.test. The client uses verified TLS and directory-advertised WSS URLs during individual service outages. The suite builds the CLI, holds authorized WSS open across a web rebuild on a new address, enters Hardcore from a PTY during the outage and checks MIME and cache headers. Both test realms share a project-specific image tag. Cleanup removes only the disposable project's containers, networks, volumes and application image tags. The development stack and shared base images are independent. Never point these tests at production.

Before a public release separately check a real Windows workstation and Credential Manager, public DNS and ACME renewal, external authenticated SMTP, firewall rules, external IP SANs and any upstream proxy with verified HTTPS and WebSocket forwarding. Validate each independent public realm from outside its network. An isolated bridge covers routing and trust inside Docker, leaving those external checks open.

Configuration tests in tests/config.test.mjs run with the unit checks. They use a temporary working directory and compare generated credentials without logging values. Run `node scripts/setup.mjs --check` for development or add --base for relay validation. The HTTPS suite starts an additional configured directory with four distinct realm bindings sharing two rulesets and checks that offline instances keep their own public endpoints and availability.

## Character creation and storage

Run `cargo test --locked -p game-content` for source discovery, malformed content, compatibility, combinations and equipment without database prerequisites. Run `cargo test --locked -p engine` for point buy, names and party constraints. The full check includes both and the SQLx suite in apps/server/tests/characters.rs. It upgrades a populated P2 schema, reopens storage, verifies a prior release, injects an item constraint failure and races duplicate requests, slots, names and session replacement. All database mutations in these tests use disposable databases. The HTTPS journey continues through [character management](../../tests/e2e/system/characters.py). It exercises both clients across empty, populated and full rosters. Walk all races and classes, including the additional page for Warrior. Check allocation, skill replacement, conflicting traits, package contents, reserved-name retry, keyboard review, cancellation and narrow draft preservation. Verify the saved notification and compare identity, review, inspection and lifecycle actions in the [gallery workflow](../engineering/interface.md#visual-review). The Hardcore interruption runs against the isolated test realm. Do not target an operator process. Socket checks cover invalid commands, replay, cross-connection confirmation rejection, selection and revocation. Recovery runs in another supervised account process to separate the combined journeys from the per-source request window. The deployment suite checks creation during web downtime, realm isolation and selection after a realm restart. Run deployment separately from browser automation because Docker network changes can interrupt Chromium.
