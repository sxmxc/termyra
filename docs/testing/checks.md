# Verification procedures

Use the [change matrix](../../AGENTS.md#verification-matrix) to choose checks. Run commands from the repository root. Documentation-only edits need source comparison, path and link checks, review of new files and `git diff --check`. Also run `git diff --cached --check` when changes are staged.

## Choose by impact

Use `just check` for cheap static checks and `just test` for service-free Rust behavior. Select `just test cli exploration_tests`, `just test content discover` or another package and filter when possible. Use `just verify tools` for Node behavior and PKI. `just test accounts` covers the executable. `just test-integration accounts` covers database and email.

`just verify gameplay` uses a disposable account and one seeded mine contract. It checks starting equipment, map focus, browser zoom, loot, drop and retrieval, comparison against sheet armor, native handoff, combat tonic use and equipment after settlement. Use `just verify characters` for roster and creation, `just verify auth` for account and session services, and `just verify social` for three players. `just verify e2e` includes account, character and expedition coverage. CI adds the independent social and deployment runs. Use `just review` for the canonical service-free gallery.

For tactical changes run `cargo test --locked -p termyra-content --test expedition`, `cargo test --locked -p termyra-server combat_wire_budget` and `just test-integration server expedition_resume` as applicable. The last checks rollback, concurrent tonic use and handoff within a turn. The gameplay journey also exercises a generated helmet through buyback and loans, a failed investigation followed by resolution and a local referral. The gameplay journey arranges an injury and inventory on its disposable character, cancels targeting and spends a quick action before switching clients. See [preview commands](../../scripts/README.md#combat-previews).


| Tier | Change and smallest evidence | Warm aim |
| --- | --- | --- |
| T0 | Docs links and diff, command help and rejection without tools, format or affected type check | 30 s |
| T1 | Filtered Rust or Node test, clipping by cell width, content validation, deterministic replay | 1 min |
| T2 | SQLx transaction or upgrade, SMTP, protocol generation plus the shared decoder on both targets and relevant frame exchanges | 1–3 min |
| T3 | Affected authenticated journey, interruption or focus. Inspect zoom at the changed view separately | As needed |
| T4 | Changed TLS, deployment, upgrade, outage or restart guarantees on isolated infrastructure | As needed |

Targets guide optimization only. Preserve timeouts and assertions. Use native filters. Record evidence by change and investigate failure before retry. Higher tiers do not imply lower suites.

Install WASM prerequisites once with `node scripts/web.mjs setup`. Local routine work selects T0/T1. [CI](../../.github/workflows/check.yml) requires static, component and integration evidence, Linux journeys and deployment on pushes and PRs. Reuse debug binaries, web bundle and disposable services in --ci. Keep deployment sequential to avoid disturbing Chromium. The expensive image replacements and browser runs are candidates for separate jobs if coverage remains mandatory. No scheduled workflow exists. Schedule larger seed corpora and platform checks when available. Release owners additionally rehearse populated upgrades, rollback, restore and external checks below.

Never run raw SQLx suites against an existing stack. Use `node scripts/check.mjs --integration accounts mailpit` or substitute server and a test filter. Local Docker with Compose reset support is required. Unset database and Compose selectors and Docker host/context overrides. The harness checks a random project, selects private loopback ports and fresh credentials, addresses the exact DB container for expiration tests, and tears down only its fixtures. After a hard kill inspect labels and establish ownership before manual cleanup. Never prune. Explicit operator shutdown is separate.

P3 incident review found no down operation in the original workspace path. It accepted inherited database settings, default Compose targets and fixed mail ports. Retained events show disposable P3 cleanup but do not establish why working containers disappeared. Do not infer a cause or reproduce on live data.

| Command | Evidence |
| --- | --- |
| `cargo fmt --all --check` | Rust formatting |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Rust lint including test targets |
| `cargo build --workspace --locked` | Debug build using the lockfile |
| `cargo test --workspace --locked` | Key and label handling, serialization, rule binding, readiness handler and live socket exchanges |
| `node scripts/lib/account-types.mjs --check` | Rust account contract drift |
| `just verify wasm` | Adapter syntax and WASM Clippy |
| `just build-web` | Optimized packaging without browser interaction |
| `just test cli` | Shared state, rendering and decoding |
| `just build-clients` | Native release and optimized WASM builds |

The default check script invocation does not launch either client, inspect visuals, test an upgrade from a prior schema or build Rust release artifacts. Use `cargo build --release --workspace --locked` for release verification. The broader Linux journey includes the following step.

## Linux client lifecycle

Use a Python 3.14 virtual environment. CI installs Playwright for Chromium, pyte for terminal screen assertions and websockets for controlled negotiation and close observation.

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install -r tests/requirements.txt
python3 -m playwright install --with-deps chromium
node scripts/check.mjs --e2e
```

The secure journey sets up headless Remember me in an isolated XDG state directory. It checks confirmation, permissions, certificate failure, restart, rotation, sign-out and rejection of a revoked login. Use TEST_KEYRING=1 only with a disposable isolated keyring. Other terminal fixtures disable persistence.

An installed Chromium can be selected with CHROMIUM_PATH. The check uses ephemeral loopback ports, launches the static WASM build and native debug binaries, registers both example IDs in the disposable development database and terminates its children. Expect a narrow terminal capture, probe timings and a lifecycle success message. Local Linux debug baseline on 2026-12-17 with both clients connected, 100 alternating health/readiness requests and four workers measured p50 4.09 ms and p95 10.23 ms. This measures local request overhead including connection setup. No release target has been set.

## Choose meaningful evidence

| Risk | Appropriate test | Insufficient evidence |
| --- | --- | --- |
| Invalid configuration | Unit-test rejected values and confirm the persisted binding survives conflicting registration in PostgreSQL | Only parsing a valid example |
| Protocol compatibility | Compare serialized JSON and the shared decoder on both targets, then exchange real frames with the server, including wrong versions | A Rust round trip or generated file check alone |
| CLI or browser lifecycle | Drive a pseudo-terminal and a real browser end to end. Observe cancellation, focus, retry and cleanup | Mocking the connection being tested or only compiling |
| Concurrent gameplay, when introduced | Race real database transactions and check final owner, outcome and reward count | Checking one successful response |
| Dice and simulation, when introduced | Property-test bounds, overflow and invalid syntax. Replay fixed transcripts with a save boundary and compare events, state and next draw | Matching only a final score |
| Procedural generation, when introduced | Validate reachable objectives and alternate paths over a seed corpus. Save failing seeds as regressions | Inspecting one attractive map |
| Network performance | Measure representative load, latency, saturation, memory and recovery against a recorded baseline | Timing a single local handshake |

For defects reproduce the original failure, add a regression test where practical and verify the fix. Preserve existing integration coverage. Use fakes only for surrounding dependencies. Describe unavailable checks and their impact separately from successful results.

## Interactive smoke test

1. Use the [diagnostic instructions](diagnostics.md) in a disposable checkout with the server initially stopped. Attempt connection in both clients. Verify a useful failure and retry action.
2. Start the server. Check HTTP 200 from both probes. Connect using the keyboard. Compare title, realm and ruleset with the selected JSON. Compare protocol version with VERSION in crates/protocol/src/lib.rs.
3. Resize both clients. Inspect text wrapping, focus and visible controls. Disconnect and reconnect. Stop the server while connected and check recovery. Quit the terminal client and check echo, cursor and original screen.
4. For realm changes, restart with REALM_CONFIG pointing to the Hardcore example. Verify its distinct identity. Change only the ruleset of a registered ID in a temporary copy. Expect startup rejection. Restore the original settings and confirm the original binding still works.
5. Record platform, scenarios and observations. Stop test processes and preserve local data.

## Secure stack and test ownership

Run `node scripts/check.mjs --unit` for database-free checks, `--integration` for the Rust workspace with SQLx and Mailpit, or omit the flag for both. Run `--e2e` on Linux with Caddy 2.11, NSS certutil and the Python environment above. The suite owns ephemeral listeners and a private CA. It deliberately expires only generated records in termyra_accounts and removes test data with the project. It covers SMTP failure, retries, restarts, registration, verification, recovery, races, invalid login, CSRF, revocation and both clients.

Keep Rust tests close to services and browser journeys in tests/e2e/system. Python remains limited to cross-process checks. Its Linux PTY, termios, pyte and Playwright support terminal restoration, browser focus and real services in one process tree. Windows lacks these PTY APIs. Maintain pinned test dependencies in tests/requirements.txt together. Replacing this harness with separate browser and terminal frameworks would duplicate process and failure cleanup.

## Environment independence and deployment

Full verification runs format, static checks, contract generation, web build, component tests, PostgreSQL isolation tests and Mailpit delivery. CI also runs the Linux HTTPS journey, separate three-account social journey and deployment probes via --ci. Choose the affected boundary for networking, configuration or trust changes. The HTTPS suite advertises Normal on another host, port and path, keeps Hardcore same-origin and checks both real clients with and without CA trust, browser restart, saved native connection options, origin rejection, directory and ticket failures, interrupted sockets and revocation. Only --review writes browser PNGs, styled pyte buffers and a standalone index.html in artifacts/review/journey. Open artifacts/review/journey/index.html to compare the two targets. Keep optional manual captures with the same revision. The focused gameplay journey checks the exploration draft at 150% page zoom. Use isolated test accounts only. The journey stops the supervised Hardcore process to verify offline selection and continued Normal entry. Set TEST_KEYRING=1 only under a disposable unlocked Linux Secret Service to require native restoration. Ordinary CI need not provide that service.

The deployment suite needs a local Linux Docker daemon with bind mounts, Node 24 and the Python test dependencies. It creates a randomly named project, provisions fresh credentials including URL punctuation, parses the relay and Mailpit Compose models, builds images and checks both published and private paths. It registers through verified IPv4-literal HTTPS and Mailpit on ephemeral ports, recreates the project with a different hostname and checks the original CA and login. A separate client bridge sees only Caddy as game.test. The client uses verified TLS and directory-advertised WSS URLs during individual service outages. The suite builds the CLI, holds authorized WSS open across a web rebuild on a new address, enters Hardcore from a PTY during the outage and checks MIME and cache headers. Both test realms share a project-specific image tag. Cleanup removes only the disposable project's containers, networks, volumes and application image tags. The operator installation and shared base images are independent. Never point these tests at production.

Before a public release separately check a real Windows workstation and Credential Manager, public DNS and ACME renewal, external authenticated SMTP, firewall rules, external IP SANs and any upstream proxy with verified HTTPS and WebSocket forwarding. Validate each independent public realm from outside its network. An isolated bridge covers routing and trust inside Docker, leaving those external checks open.

Configuration tests in tests/config.test.mjs use temporary files to verify migration, credential preservation and independent mail, database and gateway settings. Use `just doctor` for read-only diagnostics. The HTTPS suite also checks four distinct realm bindings and offline directory entries.

## Character creation and storage

Run `cargo test --locked -p termyra-content` for source discovery, malformed content, compatibility, combinations and equipment without database prerequisites. Run `cargo test --locked -p termyra-engine` for point buy, names and party constraints. The full check includes both and the SQLx suite in apps/server/tests/characters.rs. It upgrades a populated P2 schema, reopens storage, verifies a prior release, injects an item constraint failure and races duplicate requests, slots, names and session replacement. All database mutations in these tests use disposable databases. The HTTPS journey continues through [character management](../../tests/e2e/system/characters.py). It exercises both clients across empty, populated and full rosters. Walk all races and classes, including the additional page for Warrior. Check allocation, skill replacement, conflicting traits, package contents, reserved-name retry, keyboard review, cancellation and narrow draft preservation. Verify the saved notification and compare identity, review, inspection and lifecycle actions in the [gallery workflow](../engineering/interface.md#visual-review). The Hardcore interruption runs against the isolated test realm. Do not target an operator process. Socket checks cover invalid commands, replay, cross-connection confirmation rejection, selection and revocation. Recovery runs in another supervised account process to separate the combined journeys from the per-source request window. The deployment suite checks creation during web downtime, realm isolation and selection after a realm restart. Run deployment separately from browser automation because Docker network changes can interrupt Chromium.

### Private expeditions

For layout changes use [scene previews](../development.md#scene-previews). Use `node scripts/check.mjs --gameplay` for the isolated shared character journey. This covers solo handoff, settlement, storage, supply purchase, advancement, recruitment, allocation, another departure, active company restart, private history, a companion check, rescue, victory, withdrawal, resale and a higher-tier departure. The journey fixes a public mine offer and arranges injuries in the disposable database.

See the [P5 replay](../handoff.md#focused-replay--2026-12-19-utc) and compare company-53 and company-54 on both clients. Use `cargo test --locked -p termyra-content --test expedition` for procedural construction, every starting kit and command replay. Use `node scripts/check.mjs --integration server expedition` for disposable SQLx checks of first entry, rejection, fencing, recovery, rollback and terminal settlement. The shared character journey in `just verify e2e` moves a live encounter from Chromium to the terminal and back. Check the battle at 80×24 and 360px, then confirm the returned roster and management flow. Keep rehearsal characters on isolated realms.

Run `node --test tests/pki.test.mjs` with Node 24+ and OpenSSL 3. The suite creates temporary authorities and ephemeral listeners and never consumes operator credentials.

### Dynamic realm migration

The deployment journey exercises actual core and per-realm Compose projects. It requires the browser, terminal and trust-store prerequisites of the HTTPS journey. A synthetic character enters battle before the provisioner adds Frosthold. The test checks both directories, WSS admission, character recovery, the renewed certificate, unchanged root, uninterrupted battle and unchanged unrelated containers. Separate probes exercise unavailable services from a second network. For a populated upgrade also follow the offline [backup and rollback rehearsal](../deployment.md#database-migrations). Never use player characters as automation fixtures.

## Termyra reference comparison

Use `just review` for deterministic production renderer comparisons. The harness checks actual uncollapsed cell rows and relative panel bounds against the [reference set](../design/gameplay/README.md). Open artifacts/review/index.html inside the checkout. Inspect style, spacing, cursor, wrapping, and focus. The native view uses Crossterm output decoded by pyte and the browser uses a development WASM build with Canvas and the shared controller. The accessible transcript intentionally skips blank rows. The temporary site copies the browser adapter verbatim. Only preview WASM exports fixture selection and the full grid. Use `cargo test --locked -p termyra-client --features preview preview::tests` to check first-draw tab labels, content and navigation.

Use `node scripts/check.mjs --social` with the Linux journey prerequisites to verify actual three-account chat, whisper isolation, departure and combat. It uses a private project, 80×24 PTY and 112×30 Canvas. Use `--review` only for an explicitly requested integrated gallery. Deployment verification remains independent.
