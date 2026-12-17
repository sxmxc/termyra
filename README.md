# Terminal RPG development workspace

This monorepo contains a Rust realm server, a native terminal client and a browser client for an online text RPG. Both clients use the same versioned protocol.

## Gameplay concept

Players sign in, choose a realm and create or select a persistent character. Each realm has its own characters, rules and community. A player can leave the social space for a private adventure generated from a reproducible seed.

The server's rule-based game master will resolve commands against authored content and simulation rules. Adventures advance through player actions and pause while the player is disconnected.

## Project status

Both clients register, verify email, recover passwords, sign in, optionally remember a session, switch authorized realms and sign out. Authorized entry opens the active roster. Choose Q for Quick creation or C for Custom. Pick race and class, then review the recommended build or edit it. Use Tab to move through identity fields and actions. Suggestions do not reserve names. At review, Y saves, Esc edits and X cancels. Use Page Up and Page Down for long character details. If a connection drops during confirmation, rejoin the realm and check the roster. Unconfirmed drafts end on disconnect.

Use A to switch between active and archived characters, R to refresh, N for the next page, F to return to the first and Esc to return to realms. Upgrade realm servers before clients that request roster pages. Enter selects an active character and I inspects without taking control. Open M to manage the highlighted character. Choose D to delete, T to retire or U to restore a recoverable archive. Review the consequences before confirming. See [content authoring](content/README.md) for current mechanics, pending effects and validation. Adventures remain planned. See [the backlog](TODO.md).

## Architecture and technology

```mermaid
flowchart LR
    Players[Browser and native CLI] -->|HTTPS and WSS| Edge[Caddy]
    Edge -->|Static HTTP| Web[Vite assets on Nginx]
    Edge -->|API| Accounts
    Edge -->|WebSockets| Realms[Independent realms]
    Realms -->|Private ticket redemption and renewal| Accounts
    Accounts --> AccountsDB[(Global accounts)]
    Accounts --> SMTP
    Realms --> DB[(One database per realm)]
```

| Component | Technology and responsibility |
| --- | --- |
| Server | Rust, Tokio, Axum, SQLx and tracing. One configured realm per process. |
| Character content | The game-content crate loads [authored sources](content/manifest.json) once per realm startup. The Rust engine resolves creation choices without I/O. |
| Native client | Rust, Ratatui, Crossterm and Tokio Tungstenite for terminal input, rendering and connection management. |
| Browser client | Strict TypeScript, Vite, HTML, CSS and browser WebSockets. |
| Protocol | Rust and Serde define wire messages. ts-rs generates TypeScript declarations. Both clients validate received data. |
| Development tooling | Cargo workspace, Node.js scripts, Docker Compose for PostgreSQL and GitHub Actions for checks. |

### Repository structure

| Path | Contents |
| --- | --- |
| [apps/server](apps/server/) | HTTP routes, WebSocket sessions, realm registration and server tests |
| [apps/cli](apps/cli/) | Native client and key-handling tests |
| [apps/web](apps/web/) | Browser client, generated protocol types and decoder tests |
| [crates/engine](crates/engine/), [crates/content](crates/content/) and [content](content/README.md) | Headless creation rules and validated versioned definitions |
| [crates/protocol](crates/protocol/) | Shared contract, tests and type generator |
| [config/realms](config/realms/) | Example realm settings |
| [migrations](migrations/) and [compose.yaml](compose.yaml) | Versioned SQL and local PostgreSQL service |
| [scripts](scripts/) and [CI workflow](.github/workflows/check.yml) | Setup, server launch and verification |
| [docs](docs/) | Project decisions, requirements and engineering references |

## Secure local stack

Use Node.js 24 and recent Docker Compose with Linux containers and support for YAML reset tags. Run from the root in PowerShell or a Linux shell. Setup generates secrets, explicitly selects the development files for setup, provisions roles and checks isolation. The first build downloads the pinned build images and locked dependencies. The host needs neither Caddy nor Rust for browser play.

```sh
node scripts/setup.mjs --database-only
node scripts/setup.mjs --check
docker compose -f compose.yaml -f compose.dev.yaml up -d --build --wait
node scripts/dev.mjs ca
```

Verify the SHA-256 fingerprint of `target/development-root.crt` with the operator. Trust only this public root in a dedicated development browser profile. Never copy the CA private key. Open [the game](https://localhost:8443/) and [Mailpit](http://127.0.0.1:8025/). Keep both -f arguments for development updates and shutdown. Use `docker compose -f compose.yaml -f compose.dev.yaml down` to stop. Plain `docker compose up -d --build` runs the base stack with external SMTP. Preserve the data and ca volumes with the matching ignored .env. Setup preserves standard legacy passwords, refuses conflicts and verifies logins before removing matching old service files. Back up existing configuration and databases first. Do not copy blank example secrets over working values.

### Independent updates

For migration, stop the old edge service using the previous Compose files before starting Caddy on the same ports. Keep the project name, .env, data and ca volumes. Never use down -v for an upgrade. Compare the public CA fingerprint and known login before and after. Plan a reconnect when replacing ingress.

Use these commands after base setup. For development replace each `docker compose` with `docker compose -f compose.yaml -f compose.dev.yaml`.

```sh
docker compose up -d --build
docker compose up -d --build --no-deps web
docker compose up -d --build --no-deps accounts
docker compose up -d --build --no-deps normal
docker compose up -d --no-deps hardcore
docker compose ps
docker compose logs --tail 100 web
```

Normal and Hardcore use the same sud-realm:local tag. Rebuilding Normal leaves the running Hardcore container on its old image until the last update command. Compose names the other application images by project (sud-web and sud-accounts here). Caddy reads mounted configuration on startup. Replace only caddy for ingress changes. Mailpit belongs to the development overlay. Optional SMTP_MODE must match the selected stack (mailpit for development, starttls for base). Omit it to switch stacks without editing .env.

### Operator-managed ingress

After provisioning, run `docker compose up -d --build db accounts normal hardcore web` and attach your trusted proxy to the private network. Supply public DNS, trusted certificates with renewal, HTTP redirection and the exact PUBLIC_ORIGIN. Clients verify HTTPS and WSS. Use authenticated TLS for upstream hops outside an isolated trusted bridge. Restrict direct access and overwrite untrusted forwarding headers. Preserve Host and Origin. Re-resolve service DNS on new connections.

Mirror [Caddyfile](Caddyfile) including CSP with explicit WSS origins, nosniff and no-referrer. Forward only /api/v1/* to accounts:8090 unchanged with a 4096-byte body limit, retaining cookies and request headers. Keep internal redemption and renewal private. Forward GET WebSocket upgrades on /realms/normal/ws and /realms/hardcore/ws to /ws on normal:8080 and hardcore:8080 respectively. Preserve Upgrade and Connection, support long-lived sockets and strip Cookie and Authorization. Match advertised WSS overrides and origin checks at each external realm. Send remaining static requests to web:8080 without credentials and preserve cache headers. Avoid logging secrets or caching API responses. See [ADR 005](docs/decisions/005-deployment.md).

### Native client

Install stable Rust and a native linker. Run `node scripts/dev.mjs cli` for the local Compose server. This copies its public CA automatically in internal TLS mode. For an independent workstation use the following commands. The first installs the client from this checkout.

```sh
cargo install --locked --path apps/cli
sud --server https://game.example.org --save-server
sud
```

For a private CA use `sud --server https://game.lan:9443 --ca development-root.crt --save-server`. Omit --save-server for one run. A new explicit server takes precedence over the saved connection. The JSON stores only the HTTPS origin and optional absolute CA path under sud in APPDATA or XDG_CONFIG_HOME (default ~/.config on Linux). ACCOUNT_ORIGIN and ACCOUNT_CA are environment alternatives. Default TLS uses public roots. With Cargo alone use `cargo run --locked -p cli -- --server https://game.example.org`.

### Remote deployment

1. For private development run the local setup on the server. For the base stack copy .env.example to .env on a clean host, supply SMTP settings and run `node scripts/setup.mjs --base` then `node scripts/setup.mjs --base --check`. This provisions the private database alone. Stop the development overlay before switching to base. Keep the same project, .env secrets and volumes.
2. Set PUBLIC_ORIGIN to the exact URL players use, such as https://game.lan:9443 or https://192.0.2.5:9443. Set HTTPS_PORT to 9443 and EDGE_BIND to the server interface address. Restrict access to intended players. Use a resolvable DNS name or the certificate's exact IPv4 address. The edge checks the port and uses this host for TLS clients that omit the server name. For private trust transfer the public root securely. Access development mail from the workstation using `ssh -L 8025:127.0.0.1:8025 user@game.lan` and the local Mailpit URL.
3. For a public domain use https://game.example.org, HTTPS_PORT=443, HTTP_PORT=80 and TLS_ISSUER set to the ACME contact email. Configure DNS, firewall and authenticated SMTP. Run `docker compose up -d --build --wait`. Behind an upstream proxy preserve Host, Origin and WebSocket upgrades. Forward HTTPS with verified SNI to Caddy on the canonical port, restrict ingress to the proxy and arrange certificate challenge forwarding or explicitly trusted private upstream TLS. Use the public URL on both clients.
4. To change a host or port, update the origin and matching listener settings, then repeat the appropriate base or development up command without --build. Check /api/v1/ready and both realms. Never expose the internal databases, redemption API or mail catcher.

### Playing

Choose **Create account** and use a unique username, synthetic email and a 15–128 character password. Use Enter in the terminal or Tab in the browser. Copy the latest code from [Mailpit](http://127.0.0.1:8025/), re-enter the password and verify within 30 minutes. Resume under **Log in → Verify email**. Resend from verification. Set GAME_TITLE in .env and recreate accounts to change the browser title. GAME_ABBR optionally overrides initials with one to six ASCII letters or digits. The native client reads these settings from its environment. Use L for login, C for registration and Q to quit native. See [display and keyboard options](docs/engineering/interface.md).

Choose **Log in** with a username or email. Use **Forgot password** to request a reset or resume with **Reset password**. Use the newest code within 15 minutes. Reset signs out all devices.

Remembering is off by default. Tab to Remember me and use Space. Native storage uses Windows Credential Manager or the Linux Secret Service with an unlocked collection. If unavailable use ordinary login. Remembering lasts at most 30 days.

Use arrows to inspect realms, then Enter or **Join realm**. Escape returns from a realm. Refresh with **Refresh realms** or native R. Use **Account** to sign out here or everywhere. Ctrl+C exits the terminal. See the [interface guide](docs/engineering/interface.md) for terminal color, background and ASCII overrides.

## Native service development

With the full stack stopped, run `node scripts/setup.mjs`, then `npm --prefix apps/web run build`. Run `node scripts/dev.mjs accounts`, `node scripts/dev.mjs normal`, `node scripts/dev.mjs hardcore`, `caddy file-server --listen 127.0.0.1:8091 --root apps/web/dist` and `caddy run --config Caddyfile` in separate terminals. Use Caddy 2.11. Set XDG_DATA_HOME to an isolated path on Linux before launching Caddy or locate its storage using `caddy environ`. Supply its public root under caddy/pki/authorities/local/root.crt to the browser and --ca. Native launchers default to the local addresses below. Export matching PUBLIC_ORIGIN and Caddy upstream overrides when changing those defaults. For native Caddy on an IP address set EDGE_SNI to that address. EDGE_HTTP_PORT and EDGE_HEALTH_PORT default to 8088 and 2018 for native Caddy.

## Getting started with diagnostic connections

These optional plaintext loopback checks grant no account access.

Run commands from the repository root in a Linux shell or PowerShell. Use separate terminals for the server and each client.

### Prerequisites

- Stable Rust with Cargo, rustfmt, Clippy and a native linker.
- Node.js 24 LTS with npm.
- Docker with Compose and Linux containers running.
- Available loopback ports `55432` for PostgreSQL, 1025 and 8025 for Mailpit, `8080` for the server and `5173` for Vite.

### 1. Install dependencies

```sh
node scripts/setup.mjs
```

Setup creates an ignored `.env` with a random database password if the file is absent. It starts PostgreSQL and Mailpit, waits for readiness and installs web dependencies using `npm ci`. Cargo downloads Rust dependencies on the first build.

### 2. Start the server

```sh
node scripts/dev.mjs diagnostic
```

Startup validates configuration, applies migrations and registers the realm. Look for the `listening` log entry. Check `http://127.0.0.1:8080/health` for HTTP liveness and `http://127.0.0.1:8080/ready` for a matching database record. Both should return HTTP 200.

### 3. Start the native client

```sh
# Linux
SERVER_ADDR=127.0.0.1:8080 cargo run --locked -p cli
# PowerShell
$env:SERVER_ADDR="127.0.0.1:8080"
cargo run --locked -p cli
```

Press **Enter** to connect, **Esc** to cancel or disconnect, and **q** to quit.

### 4. Start the browser client

```sh
npm --prefix apps/web run dev -- --host 127.0.0.1 --strictPort
```

Open `http://127.0.0.1:5173/`. Use **Tab** to focus the connection button and **Enter** to toggle it.

Both clients connect to `ws://127.0.0.1:8080/ws`. With the default settings, expect `local-normal`, `normal_v1` and protocol v1. Either client can run independently.

### Shut down

Exit the clients and stop Vite and the server with **Ctrl+C** in their respective terminals. Run `docker compose -f compose.yaml -f compose.dev.yaml down` to stop development containers. Keep the named database volume and its matching `.env` for the next session.

## Configuration

### Environment variables

[.env.example](.env.example) lists Compose settings. Keep only one ignored root .env. Quote literal passwords containing URL punctuation or dollar signs with single quotes. Compose passes PGPASSWORD separately. Native tooling encodes credentials into the connection URL. Avoid printing resolved Compose configurations.

| Scope | Variables and defaults |
| --- | --- |
| Secrets | POSTGRES_PASSWORD for bootstrap. ACCOUNTS_DB_PASSWORD, NORMAL_DB_PASSWORD and HARDCORE_DB_PASSWORD for the respective roles. NORMAL_SERVICE_KEY and HARDCORE_SERVICE_KEY are distinct 64-hex credentials shared only with accounts. All six required after setup. |
| Public | PUBLIC_ORIGIN defaults to https://localhost:8443 without a trailing slash. Match HTTPS_PORT (8443, use 443 for a default HTTPS origin). HTTP_PORT defaults to 8088. EDGE_BIND defaults to 127.0.0.1. TLS_ISSUER defaults to internal. GAME_TITLE is an optional runtime label served through /api/v1/title and used by the local CLI launcher. |
| Directory | [directory.json](config/directory.json) maps up to nine service slugs to names and paths. Each matching realm file owns identity, ruleset and slots. NORMAL_PUBLIC_URL and HARDCORE_PUBLIC_URL optionally override derived WSS URLs. Compose Caddy derives its CSP from these URLs. Native Caddy needs the corresponding space-separated WSS origins in REALM_CONNECT_SOURCES. Configure the external edge to strip credentials and enforce the browser origin. |
| Base mail | SMTP_HOST, SMTP_FROM, SMTP_USERNAME and SMTP_PASSWORD required. SMTP_PORT defaults to 587. The development overlay uses mailpit:1025 instead. |
| Development | DB_PORT, MAIL_SMTP_PORT and MAIL_UI_PORT default to 55432, 1025 and 8025 on loopback. Automated checks select disposable ports. |
| Internal | Compose sets PRIVATE_BRIDGE=1 for private application listeners. Native ACCOUNT_LISTEN, NORMAL_LISTEN and HARDCORE_LISTEN default to IPv4 loopback ports 8090, 8080 and 8081. WEB_UPSTREAM defaults to 127.0.0.1:8091. Caddy ACCOUNT_UPSTREAM, NORMAL_UPSTREAM and HARDCORE_UPSTREAM default to those addresses. Set ACCOUNT_INTERNAL_URL for realms and each service prefix plus _INTERNAL_URL for accounts. Cross-host services require HTTPS. BROWSER_ORIGIN defaults to PUBLIC_ORIGIN. |

Setup reconciles missing settings, renames PUBLIC_HOST, PUBLIC_BIND and VITE_GAME_TITLE, and removes recognized Compose selectors and redundant CSP lists. A protected .env.backup-* is created before replacement. Restrict the project directory and backups to the operator, including Windows ACLs. Check mode reads only and rejects duplicates, unknown variables, invalid origins, conflicting ports and incomplete credentials. Setup checks for the project's data volume before generating credentials. Restore missing secrets from backup on an existing installation. Use one literal per line without interpolation. Credentials and their backups are ignored.

To add a realm, choose a service slug such as west. Add config/realms/west.json with its unique realm ID, existing ruleset and slots. Reference west in config/directory.json. Supply distinct WEST_DB_PASSWORD and WEST_SERVICE_KEY in .env on existing deployments. Explicitly configure the Compose service, its private database login, and WEST_INTERNAL_URL and WEST_SERVICE_KEY on accounts. For local routing add the matching Caddy path and upstream. For a separate public host pass WEST_PUBLIC_URL to accounts and caddy instead. Use TLS outside the trusted bridge. Run setup and rebuild after changing tracked files. Service slugs map to database and secret names independently of the ruleset. Native launchers default to consecutive ports from 8080 in directory order, with per-service listener overrides.

Direct server and diagnostic settings follow.

| Variable | Purpose | Default | Required |
| --- | --- | --- | --- |
| LISTEN_ADDR | Native realm IPv4 loopback address and nonzero port | 127.0.0.1:8080 | Optional |
| SERVER_ADDR / VITE_SERVER_ADDR | CLI / Vite target in the same format, set before launch or web build | 127.0.0.1:8080 | Explicit SERVER_ADDR selects diagnostics |
| ALLOWED_ORIGINS | Exact HTTPS origins or comma-separated diagnostic HTTP origins on localhost or 127.0.0.1 with explicit non-default ports, no spaces | http://localhost:5173,http://127.0.0.1:5173 | Optional |
| `REALM_CONFIG` | Path to the server's realm JSON file | `config/realms/normal.json` | Optional |
| `POSTGRES_PASSWORD` | Initializes the Compose database and supplies the local URL helper | Random value in `.env` on first setup | Required by Compose and by the helper when no URL is exported |
| `DATABASE_URL` | PostgreSQL connection URL for the server and SQLx tests | Node scripts construct a URL for user and database `game` on `127.0.0.1:55432` | Required in the environment for direct server and database test commands. Optional with Node scripts. |

Only the diagnostic launcher accepts an exported `DATABASE_URL`. Stateful verification rejects it. Check the target before running migrations or tests. Never commit credentials. Set `REALM_CONFIG` in the server process environment when overriding the default.

### Realm examples and rulesets

| File | Persistent ID | Ruleset | Intended death behavior |
| --- | --- | --- | --- |
| [normal.json](config/realms/normal.json) | `local-normal` | `normal_v1` | Recoverable death |
| [hardcore.json](config/realms/hardcore.json) | `local-hardcore` | `hardcore_v1` | Permanent death, memorial archival and slot release |

The server enforces the ruleset binding. Storage enforces permanent Hardcore death and timed deletion recovery. Player mutations and adventure resolution remain pending. Both examples use the same four fields.

```json
{
  "realm": "local-normal",
  "title": "Development server",
  "ruleset": "normal_v1",
  "slots": 5
}
```

- `realm` accepts 1–48 lowercase ASCII letters, digits or hyphens. A new ID registers a separate realm.
- `title` accepts 1–48 printable ASCII characters without leading or trailing spaces.
- `ruleset` must match a supported version. Changing an existing binding requires explicit migration.
- `slots` accepts integers from 1 through 255. The server reads the title and slot count at startup. The realm binding persists its ID and ruleset. Slot limits apply when creating or restoring a character.

Unknown fields fail validation. Native launchers select the corresponding file.

### Account email

Open [Mailpit](http://127.0.0.1:8025/) to inspect synthetic messages during manual development. Use disposable addresses only. The inbox is local and unauthenticated. Automated tests use a separate inbox.

The accounts library reads SMTP_MODE, SMTP_FROM, SMTP_HOST and SMTP_PORT from the environment via Mailer::from_env. Local mode (local) requires an IPv4 loopback host without credentials. Relay mode (starttls) requires SMTP_USERNAME and SMTP_PASSWORD from external secret configuration. Keep them out of realm and Vite environments. The local account launcher sets these for Mailpit.

### Database migrations

```sh
node scripts/dev.mjs normal migrate
```

This optional command validates the realm configuration, applies embedded migrations and exits before realm registration. Normal startup also applies migrations. Use a regular server start to check an existing realm binding.

## Building and verification

### Build

```sh
cargo build --workspace --locked
cargo build --release --workspace --locked
npm --prefix apps/web run build
```

Cargo writes development and release artifacts to `target/debug` and `target/release`. The web build checks TypeScript and writes the production bundle to `apps/web/dist`.

### Test

After setup, run the complete local check against a disposable development database with permission to create test databases.

```sh
node scripts/check.mjs
```

This runs Rust formatting, Clippy, a locked debug build, Rust tests, generated protocol comparison, web lint, Node tests and the web build. CI also runs the [Linux client lifecycle check](docs/testing/checks.md#linux-client-lifecycle).

To run suites separately, supply `DATABASE_URL` to Cargo for the workspace tests.

```sh
node scripts/check.mjs --integration
npm --prefix apps/web test
```

### Formatting and linting

Check without rewriting source files.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
npm --prefix apps/web run lint
```

To apply formatting and Biome fixes, run the following and review the diff.

```sh
cargo fmt --all
npm --prefix apps/web run format
```

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Setup cannot start PostgreSQL | Confirm Docker is running, Compose is available and port 55432 is free. An existing `.env` needs a nonempty `POSTGRES_PASSWORD`. |
| Database authentication fails | Check for an exported URL override and use the password that initialized the volume. Editing `.env` alone cannot rotate an existing password. Preserve the volume. |
| Startup reports a ruleset mismatch | Restore the original binding or use a distinct ID for a separate realm. Migration-only startup skips the binding check. |
| Diagnostic browser connection fails | Check server readiness and use the documented HTTP origin on port 5173. The server accepts browser origins at localhost or 127.0.0.1 on that port. |
| The diagnostic session ends after five minutes | The v1 session has a five-minute receive timeout. Reconnect manually. |
| Generated types are stale | Follow the [protocol change procedure](crates/protocol/AGENTS.md) to regenerate and review the declarations. |

## Documentation index

| Document | Responsibility |
| --- | --- |
| [Product requirements](docs/product/requirements.md) | Approved player experience and constraints |
| [Provisional mechanics](docs/product/mechanics.md) | Design proposals for playtesting |
| [System architecture](docs/architecture/system.md) | Runtime behavior and planned boundaries |
| [Foundation decision](docs/decisions/001-foundation.md) | Rationale for the local architecture |
| [Engineering guide](AGENTS.md) | Development workflow, component guidance and completion criteria |
| [Security and persistence](docs/engineering/security.md) | Trust boundaries and data integrity |
| [Verification procedures](docs/testing/checks.md) | Test prerequisites, coverage and smoke checks |
| [Roadmap](docs/roadmap.md) | Milestone sequence |
| [Backlog](TODO.md) | Task IDs, dependencies and acceptance criteria |
| [Handoff](docs/handoff.md) | Verified state, limitations and next objective |
