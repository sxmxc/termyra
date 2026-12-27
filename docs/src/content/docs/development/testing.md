---
title: Testing and diagnostics
---

Start with `just check` in the repository root. Before submitting, inspect `just verify changed --dry-run` and run `just verify changed`. The selector covers common dependencies. Add tests that exercise the particular failure your change could introduce.

| Change | First check | What to inspect next |
| --- | --- | --- |
| RPG mechanic | `just test rpg` | Check deterministic replay, resource limits and inventory transfers. |
| World simulation | `just test dungeon-master` | Verify graph connectivity, repetition and encounter budgets. |
| Termyra rule | `just test game`, `just test content` | Check character constraints, then replay and rejected commands against the catalogue. For a change to saved state, add [transaction tests](#secure-stack-and-test-ownership). |
| Adventure or dialogue | `just test content` | [Campaign tests](#campaign-and-recovery-tests) and a connected journey if the player interaction changed |
| Shared screen | `just test cli` | [Preview both targets](/termyra/development/setup/#scene-previews), then check the real controls with the [Linux harness](#linux-client-lifecycle). |
| Documentation | `just docs-build` | Check links, search and the [rendered pages](/termyra/website/). Run `git diff --check` and `git diff --cached --check`. |

:::caution
Use disposable services for persistence, mail and deployment checks. Read [test ownership](#secure-stack-and-test-ownership) before starting any service.
:::

## Choose by impact

Use `just check` for cheap static checks and `just test` for service-free Rust behavior. Select `just test cli exploration_tests`, `just test content discover` or another package and filter when possible. Use `just verify tools` for Node behavior and PKI. `just test accounts` covers the executable. `just test-integration accounts` covers database and email.

| Tier | Change and smallest evidence | Warm aim |
| --- | --- | --- |
| T0 | Docs links and diff, command help and rejection without tools, format or affected type check | 30 s |
| T1 | Filtered Rust or Node test, clipping by cell width, content validation, deterministic replay | 1 min |
| T2 | SQLx transaction or upgrade, SMTP, protocol generation plus the shared decoder on both targets and relevant frame exchanges | 1–3 min |
| T3 | Affected authenticated journey, interruption or focus. Inspect zoom at the changed view separately | As needed |
| T4 | Changed TLS, deployment, upgrade, outage or restart guarantees on isolated infrastructure | As needed |

Targets guide optimization only. Preserve timeouts and assertions. Use native filters. Record evidence by change and investigate failure before retry. Higher tiers do not imply lower suites.

### Change verification

Every nonempty selection includes static checks. An empty comparison exits successfully. Use the dry run to confirm the base revision and selected suites before relying on the result.

The [selector](https://github.com/sxmxc/termyra/blob/main/scripts/lib/verification.mjs) compares HEAD with the merge base of origin/main (the tracked upstream when there is no origin) or an explicit revision such as `just verify changed HEAD~2`. It adds staged, unstaged and nonignored untracked paths, including deletions and both names of moves. It never fetches. Check that your local base is current. Prose changes run static checks. Agent instructions also trigger agent validation. Other changes, unknown paths and unavailable history select `just verify ci`, which adds locked workspace and WASM Clippy. Install the browser target with `rustup target add wasm32-unknown-unknown`.

[Verify](https://github.com/sxmxc/termyra/blob/main/.github/workflows/check.yml) uses the same selection for pushes and pull requests. Pull requests compare the base tree with the tested merge. Pushes compare with a successful ancestor on the same branch. Failed and cancelled runs cannot establish a baseline. Manual Verify runs check the workspace and agent definitions.

For comprehensive testing choose **Actions → System tests → Run workflow**. This separate [workflow](https://github.com/sxmxc/termyra/blob/main/.github/workflows/tests.yml) runs tooling and Rust tests, migrations, browser packaging, wiki generation, connected journeys, deployment and hygiene on demand. Use the focused commands above for individual scenarios. Before release also rehearse populated upgrades, rollback, restore and platform distribution.

Never run raw SQLx suites against an existing stack. Use `node scripts/check.mjs --integration accounts mailpit` or substitute server and a test filter. Local Docker with Compose reset support is required. Unset database and Compose selectors and Docker host/context overrides. The harness checks a random project, selects private loopback ports and fresh credentials, addresses the exact DB container for expiration tests, and tears down only its fixtures. After a hard kill inspect labels and establish ownership before manual cleanup. Never prune. Explicit operator shutdown is separate.

Never reproduce a suspected cleanup failure on live data. Reject inherited database targets, shared mail ports and default Compose projects.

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

The default check script invocation does not launch either client, inspect visuals, test an upgrade from a prior schema or build Rust release artifacts. Use `cargo build --release --workspace --locked` for release verification.

## Investigate a failure

Start with the first failing command. Record the revision, test name, target and any reported seed. Run the smallest relevant case again with the same inputs. If the failure depends on a database or mail service, use the [isolated harness](#secure-stack-and-test-ownership) again.

| Evidence | Where to look |
| --- | --- |
| A failed expedition or repeated contract | `target/diagnostics/` contains each analysis run. Check the manifest and summary, then the matching record in `failures.jsonl`. A defeat can be a valid game result. [Replay a single offer](/termyra/development/commands/#just-analyze) before diagnosing a rule. |
| A clipped panel or wrong focus | Open `artifacts/review/index.html` after `just review`. Compare the same scene at both client sizes and check the focused row after resizing. |
| A connected client disagreement | Run `just verify review` for `artifacts/review/journey/index.html`. Compare the last matching action on both clients before inspecting the first difference. |

Keep raw transcripts and screenshots private. Redact player identifiers, messages and credentials before sharing a reproduction.

## Connected journeys and gameplay diagnostics

`just verify people` captures timed opening and advancement frames, runs the shipped conversations on disposable clients and writes the connected gallery and transcripts to artifacts/review/people/index.html. Use **Replay timed frames** for native arrival, settlement, class training, specialization, mastery and capstone pacing. Browser samples record changes to the accessible frame with elapsed times. For late levels, the isolated realm supplies XP and gold while the connected client makes the decisions. Review the first meetings, browser handoff, dialogue after returning from a service or restarting, and contrasting campaign choices. Run `cargo test --locked -p termyra-content --test campaigns` for all nine founders and the companion exclusion. Use `just test-integration server` for catalogue repinning and replay.

Run `cargo test --locked -p termyra-content --test sources` for YAML validation, speaker attribution, memory, reload, checks and expansion. Check an active play 33 exchange before and after removing its node and verify rollback on a rejected operation change.

`just verify story` uses only the noncanonical conversation and crossing fixtures in temporary category directories. It exercises recruitment, the Company tab, an interrupted conversation, a withdrawal with a unique find, return, restart and dialogue access to the merchant. Inspect the arrival before conversation and the other native and browser frames in artifacts/review/story/index.html. Run `just capture foundation` for compact, desktop, narrow and scrolling comparisons in artifacts/review/index.html.

`just verify gameplay` uses a disposable account and seeded contracts across all five families. After a completion, the fixture adds the price of a forged piece to isolate purchase and comparison from recruitment expenses. Check the same piece after restarting and withdrawing. It checks starting equipment, map focus, browser zoom, loot, drop and retrieval, comparison against sheet armor, native handoff, combat item use and equipment after settlement. Use `just verify characters` for roster and creation, `just verify auth` for account services, session lifecycle and the nine-realm directory at 320px, and `just verify social` for three players. `just verify e2e` includes account, character and expedition coverage. Use `just test-deployment` for the isolated Compose rehearsal. Use `just review` for the canonical service-free gallery.

Run `just capture title` to compare the static opening menu, or `just capture title 132 37` for the full grid. The client test `approved_frames_and_wraparound` pins the supplied asset and compares all scenery cells including both colors through one complete cycle and the next first frame. Use `just verify e2e` for live controls and account transitions. Check focus and transcript stability, resize at 80×24 and 100×26, and compare Reduced motion On with the first frame.

Run `cargo test --locked -p termyra-content --test inhabitants` for quiet and occupied departures with and without quests, a split in player decisions, interruption and rival casualties. Use `cargo test --locked -p termyra-content --test sources sky::` for the alternate setting, including property tests over generated inputs and command sequences. Compare the same seed before and after a save with the same commands. Then change an action and inspect position, health, rewards and quest credit separately.

On both connected clients make consecutive visits to the five families. Include exploration without a quest. Try following sounds, blocking a route, waiting and choosing a retreat. Record what was visible before the decision, how the occupants reacted and whether a different route or outcome became possible. Keep unassisted play separate from controlled fixtures. Distinct generated layouts alone cannot establish that decisions differ.

For quest sources, run `just analyze adventures 10000` and `just analyze combat`. Compare ordinary outcomes and the [matched posting counts](/termyra/development/commands/#just-analyze). Use the production campaign tests for actual choices and the connected people gallery for two founders after restart. Exercise catalogue additions and duplicate departure with `just test-integration server`.

For smaller board or settlement changes compare fixed-seed records from `just analyze adventures 1000` before and after. Exercise editorial collisions, capability changes, replay and locked retries with content and server tests. Check Tavern departure, return, replacement and revocation separately from Realm broadcasts.

For tactical changes run `cargo test --locked -p termyra-content --test expedition`, `cargo test --locked -p termyra-server combat_wire_budget` and `just test-integration server expedition_resume` as applicable. The last checks rollback, concurrent item use and handoff within a turn. See [preview commands](/termyra/development/commands/#combat-previews).

## Campaign and recovery tests

Run `cargo test --locked -p termyra-content --test campaigns -- --nocapture` for chapter XP, alternate routes, personal work, mandates and resumed field commands. Compare the direct route with early personal work and work split across chapters. Only the spaced route keeps purchases. The others check a copy of the offer, including resale and rejected retries. In `just verify people` follow the native opening through the browser crossing and check the return to the board. Check that bulk collection leaves the appointment decision open. Retain current-format snapshots during a conversation, in an expedition, before a vote and after settlement. Restart, compare the full state, then reconnect and retry a command.

Run `just test content night_book_reread` to check fixed discovery credit across visits.

Run `just test-integration server current_` for fresh schema initialization, repeated startup, incompatible migration history and current-save validation for each actor. Test [explicit reset](/termyra/updates/#reset-disposable-development-data) only on a disposable source installation. Populate two realms, reset one, then verify the other realm, Accounts, both authorities and the private backup. Rehearse [restoration](/termyra/backups/#restore-in-isolation) with matching software.

For recovery checks use a disposable play 33 realm. Advance a Warlock, rest and leave with full charges. Compare roster, inspection and play after a fresh join on each client. Check 3/3 at levels 10 and 13 and 4/4 at 19. Compare saved state across server replacement. The server test `roster_tracks_applied_growth_across_pages` checks growth and pagination.

## Linux client lifecycle

Use a Python 3.14 virtual environment. The local journeys use Playwright for Chromium, pyte for terminal screen assertions and websockets for controlled negotiation and close observation.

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
| Concurrent gameplay | Race real database transactions and check final owner, outcome and reward count | Checking one successful response |
| Dice and simulation | Property-test bounds, overflow and invalid syntax. Replay fixed transcripts with a save boundary and compare events, state and next draw | Matching only a final score |
| Procedural generation | Validate reachable objectives and alternate paths over a seed corpus. Save failing seeds as regressions | Inspecting one attractive map |
| Network performance | Measure representative load, latency, saturation, memory and recovery against a recorded baseline | Timing a single local handshake |

For defects reproduce the original failure, add a regression test where practical and verify the fix. Preserve existing integration coverage. Use fakes only for surrounding dependencies. Describe unavailable checks and their impact separately from successful results.

## Interactive smoke test

1. Use the [diagnostic instructions](#getting-started-with-diagnostic-connections) in a disposable checkout with the server initially stopped. Attempt connection in both clients. Verify a useful failure and retry action.
2. Start the server. Check HTTP 200 from both probes. Connect using the keyboard. Compare title, realm and ruleset with the selected JSON. Compare protocol version with VERSION in crates/protocol/src/lib.rs.
3. Resize both clients. Inspect text wrapping, focus and visible controls. Disconnect and reconnect. Stop the server while connected and check recovery. Quit the terminal client and check echo, cursor and original screen.
4. For realm changes, restart with REALM_CONFIG pointing to the Hardcore example. Verify its distinct identity. Change only the ruleset of a registered ID in a temporary copy. Expect startup rejection. Restore the original settings and confirm the original binding still works.
5. Record platform, scenarios and observations. Stop test processes and preserve local data.

## Secure stack and test ownership

Run `node scripts/check.mjs --unit` for database-free checks, `--integration` for the Rust workspace with SQLx and Mailpit, or omit the flag for both. Run `--e2e` on Linux with Caddy 2.11, NSS certutil and the Python environment above. The suite owns ephemeral listeners and a private CA. It deliberately expires only generated records in termyra_accounts and removes test data with the project. It covers SMTP failure, retries, restarts, registration, verification, recovery, races, invalid login, CSRF, revocation and both clients.

Keep service tests with the Rust components. Linux journeys in tests/e2e/system supervise both clients and services together using PTYs, pyte and Playwright. Maintain pins in tests/requirements.txt. Windows needs separate native verification.

## Environment independence and deployment

Full verification runs format, static checks, contract generation, web build, component tests, PostgreSQL isolation tests and Mailpit delivery. Run the Linux HTTPS journey with `just verify e2e`, three-account communication with `just verify social` and deployment probes with `just test-deployment`. Choose the affected boundary for networking, configuration or trust changes.

The HTTPS suite advertises Normal on another host, port and path, keeps Hardcore same-origin and checks both real clients with and without CA trust, browser restart, saved native connection options, origin rejection, directory and ticket failures, interrupted sockets and revocation.

Only `--review` writes browser PNGs, styled pyte buffers and a standalone index.html in artifacts/review/journey. Open artifacts/review/journey/index.html to compare the two targets. Keep optional manual captures with the same revision. The focused gameplay journey checks the exploration draft at 150% page zoom. Use isolated test accounts only. The journey stops the supervised Hardcore process to verify offline selection and continued Normal entry. Set TEST_KEYRING=1 only under a disposable unlocked Linux Secret Service to require native restoration. Ordinary CI need not provide that service.

The deployment suite needs a local Linux Docker daemon with bind mounts, Node 24 and the Python test dependencies. It creates a randomly named project, provisions fresh credentials including URL punctuation, parses the relay and Mailpit Compose models, builds images and checks both published and private paths. It registers through verified IPv4-literal HTTPS and Mailpit on ephemeral ports, recreates the project with a different hostname and checks the original CA and login.

A separate client bridge sees only Gateway as game.test. The client uses verified TLS and directory-advertised WSS URLs during individual service outages. The suite builds the CLI, holds authorized WSS open across a web rebuild on a new address, enters Hardcore from a PTY during the outage and checks MIME and cache headers. Both test realms share a project-specific image tag. Cleanup removes only the disposable project's containers, networks, volumes and application image tags. The operator installation and shared base images are independent. Never point these tests at production.

Before a public release separately check a real Windows workstation and Credential Manager, public DNS and ACME renewal, external authenticated SMTP, firewall rules, external IP SANs and any upstream proxy with verified HTTPS and WebSocket forwarding. Validate each independent public realm from outside its network. An isolated bridge covers routing and trust inside Docker, leaving those external checks open.

Configuration tests in tests/config.test.mjs use temporary files to verify migration, credential preservation and independent mail, database and gateway settings. Use `just doctor` for read-only diagnostics. The HTTPS suite also checks four distinct realm bindings and offline directory entries.

## Character creation and storage

The `keeper_campaign` test holds the goal constant over consecutive boards and reports spending by level band. `mine_blade_distinguishes_assassin_from_other_rogues` pins a mine roll, then checks custody and two wearers.

The people journey follows a fresh founder through the main crossing and checks later work. Its separate level twenty setup exercises training and retraining. Campaign command tests replay alternate endings and founder investigations across serialized saves.

Use `just test content` for definitions, compatibility, combinations and equipment, and `just test game` for point buy, names and party constraints. The [SQLx tests](https://github.com/sxmxc/termyra/blob/main/apps/server/tests/characters.rs) initialize current schemas, resume saved expeditions, reject mismatched definitions, inject a constraint failure and race requests, slots, names and session replacement.

### Private expeditions

Use [scene previews](/termyra/development/setup/#scene-previews) for layouts including company-53 and company-54. The gameplay journey arranges a mine offer and injuries on disposable data, checks companion inspection and treatment and reconnects after a restart. For broader coverage use `just verify e2e` to switch clients during combat and return to roster management. Check 80×24 and 360px.

Use `cargo test --locked -p termyra-content --test expedition` for procedural construction, starting kits and replay. Run `just test-integration server expedition` for first entry, rejection, fencing, recovery, rollback and settlement.

Run `node --test tests/pki.test.mjs` with Node 24+ and OpenSSL 3. The suite creates temporary authorities and ephemeral listeners and never consumes operator credentials.

### Dynamic realm migration

The deployment journey exercises actual core and per-realm Compose projects. It requires the browser, terminal and trust-store prerequisites of the HTTPS journey. A synthetic character enters battle before the provisioner adds Frosthold. The test checks both directories, WSS admission, character recovery, the renewed certificate, unchanged root, uninterrupted battle and unchanged unrelated containers. Separate probes exercise unavailable services from a second network. For a populated upgrade also follow the offline [backup and rollback rehearsal](/termyra/backups/#database-migrations). Never use player characters as automation fixtures.

## Termyra reference comparison

Use `just review` for deterministic production renderer comparisons. The harness checks actual uncollapsed cell rows and relative panel bounds against the [reference set](https://github.com/sxmxc/termyra/blob/main/docs/design/interface.md). Open artifacts/review/index.html inside the checkout. Inspect style, spacing, cursor, wrapping, and focus. The native view uses Crossterm output decoded by pyte and the browser uses a development WASM build with Canvas and the shared controller. The accessible transcript intentionally skips blank rows. The temporary site copies the browser adapter verbatim. Only preview WASM exports fixture selection and the full grid. Use `cargo test --locked -p termyra-client --features preview preview::tests` to check first-draw tab labels, content and navigation.

Use `node scripts/check.mjs --social` with the Linux journey prerequisites to verify actual three-account chat, whisper isolation, departure and combat. It uses a private project, 80×24 PTY and 112×30 Canvas. Use `--review` only for an explicitly requested integrated gallery. Deployment verification remains independent.

## Knowledge and social review

Use `just preview journal-people`, `just preview journal-bestiary browser`, `just capture journal-long 80 24` and `just preview social-login` for presentation checks. Compare `journal-meeting` with `journal-people`, and `fight-13` with `no-art`. Preview fixtures do not authenticate. Use `just verify social` for paired connected delivery, the private operator process, browser elevation, live revocation and graceful scheduled stop and `just test-integration server` for evidence, authorization, expiry, replay and isolation. Use a disposable installation for staff credentials and scheduled shutdowns.


## Getting started with diagnostic connections

Run `just verify e2e` with the [Linux test prerequisites](#linux-client-lifecycle). The [lifecycle harness](https://github.com/sxmxc/termyra/blob/main/tests/e2e/system/lifecycle.py) starts the v1 terminal and static WASM clients on disposable loopback ports. It checks negotiation, malformed replies, cancellation, keyboard focus, restoration, server shutdown and failure isolation. A test-only loopback proxy verifies each realm's private TLS certificate. The application listeners always use TLS.

The v1 hello grants no account or character access. Keep credentials out of diagnostic sessions. The ordinary supported entry points are `just cli` and your configured HTTPS origin. For operator checks use `just realm status normal`, `just realm logs normal` and `just pki verify realm-normal`. See the [command reference](/termyra/development/commands/).

The browser handshake is available on an explicit HTTP loopback test page such as `http://127.0.0.1:8091/#probe=127.0.0.1:8080` served from apps/web/dist. Use only an uncredentialed diagnostic listener. The HTTPS application always uses the normal account and realm flow.
