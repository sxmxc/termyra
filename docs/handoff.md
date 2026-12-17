# Current state · P1 connectivity

P0 and the first P1 slice are verified locally. The initial workspace was empty. The server migrates PostgreSQL, binds a configured realm to a versioned ruleset, reports readiness and negotiates protocol v1 with both clients. No account, character or gameplay implementation exists.

## Last verification

On Linux with Rust 1.100.1, Node 24.24.0, npm 12.2.3, Docker 29.10.2 and Compose 5.8.1, ran node scripts/setup.mjs, node scripts/server.mjs migrate, node scripts/check.mjs and cargo build --release --workspace --locked. All passed, including six Rust tests and two web tests. SQLx tests require database creation rights. See [checks](testing/checks.md).

Ran node scripts/server.mjs, the CLI under a pseudo-terminal and the Vite client in headless Chromium. Both connected, disconnected, reconnected and reported an unavailable server after shutdown. Both probes returned 200. The browser also identified the Hardcore example. Rebinding local-normal to hardcore_v1 failed startup as intended. Services stopped with the local database volume and ignored .env retained.

Node and npm were absent from the host PATH. This session used /tmp/sud-tools/bin on PATH. Install Node 24 if those temporary tools disappear. The external smoke harness is temporary. Hosted CI and Windows remain unverified.

## Next

Start P1-03 in [TODO](../TODO.md). Automate the interactive smoke checks and failure cases. Then address fixed ports, five-minute socket expiry, global limits and configurable deployment in P1-04. The service is local and unauthenticated. No public deployment. GitHub Actions is provisional because no remote was configured.

No product decision blocks connectivity. Before P2 agree on account identifier, recovery and session policy. Before gameplay settle naming, classes and playtest goals. Keep death penalties and retention open.
