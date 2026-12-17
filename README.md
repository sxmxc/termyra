# Terminal RPG development workspace

This monorepo contains a Rust realm server, a native terminal client and a browser client for an online text RPG. Both clients use the same versioned protocol.

## Gameplay concept

Players will sign in, choose a realm and create or select a persistent character. Each realm has its own characters, rules and community. A player can leave the social space for a private adventure generated from a reproducible seed.

The server's rule-based game master will resolve commands against authored content and simulation rules. Adventures advance through player actions and pause while the player is disconnected.

## Project status

**P2 · Account foundations.** Both clients can connect to independently configured local realms. The accounts library validates identifiers, persists unique identities in separate PostgreSQL tests and sends email through SMTP. The isolated stack supports HTTPS registration, verification, protected resend, login and logout on both clients.

| Implemented | Planned |
| --- | --- |
| Versioned WebSocket handshake, compatibility feedback, disconnect and manual retry | Remembered login and realm selection |
| PostgreSQL migrations and persistent realm ID and ruleset binding | Character creation, classes, slot enforcement and death handling |
| HTTP probes and structured JSON logs | Seeded adventures, saves, combat and social features |

See the [P2 backlog](TODO.md) for implementation order. The development service uses plaintext loopback connections without authentication. **Keep it local.**

## Architecture and technology

The diagram shows the running development system. This diagram covers the diagnostic path. See the secure stack below for accounts.

```mermaid
flowchart LR
    CLI[Native terminal] -->|WebSocket JSON| Server[Realm server]
    Web[Browser] -->|WebSocket JSON| Server
    Server -->|SQLx| DB[(PostgreSQL 18)]
```

| Component | Technology and responsibility |
| --- | --- |
| Server | Rust, Tokio, Axum, SQLx and tracing. One configured realm per process. |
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
| [crates/protocol](crates/protocol/) | Shared contract, tests and type generator |
| [config/realms](config/realms/) | Example realm settings |
| [migrations](migrations/) and [compose.yaml](compose.yaml) | Versioned SQL and local PostgreSQL service |
| [scripts](scripts/) and [CI workflow](.github/workflows/check.yml) | Setup, server launch and verification |
| [docs](docs/) | Project decisions, requirements and engineering references |

## Secure local stack

For native service development use Caddy 2.11 after setup. Setup imports standard generated credentials from legacy service files, refuses conflicts and verifies each login and database isolation before removing the old copies. Back up .env with the PostgreSQL volume. Never regenerate a password for an existing role. Custom IDs stay in game. Use only disposable Mailpit data.

```sh
npm --prefix apps/web run build
node scripts/dev.mjs accounts
node scripts/dev.mjs normal
node scripts/dev.mjs hardcore
XDG_DATA_HOME="$PWD/target/pki" caddy run --config Caddyfile
```

Run each long-lived command in its own terminal. Caddy generates its development CA on first launch. Trust only the public root below in a dedicated browser profile, then open https://localhost:8443/. Never distribute private keys. Use the same public root for the native client.

```sh
export ACCOUNT_CA="$PWD/target/pki/caddy/pki/authorities/local/root.crt"
ACCOUNT_ORIGIN=https://localhost:8443 cargo run --locked -p cli
```

Choose **Create account** (native key 1), enter a unique username, synthetic email and a 15–128 character password. Use Enter in the terminal or Tab in the browser. Copy the latest code from [Mailpit](http://127.0.0.1:8025/), re-enter the password and verify within 30 minutes. Use **Verify email** (2) or **Resend code** (3) after interruption. Escape returns to the menu. Set GAME_TITLE for native and VITE_GAME_TITLE before web build.

After verification choose **Log in** (L). Use your username or email. Check session with Enter, log out with L or revoke all sessions with A. The browser also checks the session after reload. Realm selection is pending.

Remembering is off by default. Check Remember me in the browser or press Ctrl+R on the terminal login screen. Native uses Windows Credential Manager or the Linux Secret Service over D-Bus with an unlocked collection. If unavailable use ordinary login. Remembering lasts at most 30 days.

Choose **Forgot password** (4) and enter the verified address. If eligible, use the newest reset code from Mailpit within 15 minutes. Enter a new password and the code. **Reset password** (5) resumes the flow. A successful reset logs out all devices. Sign in again with the new password.

Use PUBLIC_HOST (host and optional port), ACCOUNT_LISTEN, NORMAL_LISTEN and HARDCORE_LISTEN consistently for Caddy and launchers. The latter three default to loopback ports 8090, 8080 and 8081. Public deployments require a trusted certificate, private upstreams and separate service environments. Replace the internal TLS directive with managed public TLS and set PUBLIC_BIND for the edge. Never expose the development stack publicly. The original Vite and ws commands below are diagnostic only.


## Getting started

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

Exit the clients and stop Vite and the server with **Ctrl+C** in their respective terminals. Run `docker compose down` to stop and remove the development containers. Keep the named database volume and its matching `.env` for the next session.

## Configuration

### Environment variables

| Variable | Purpose | Default | Required |
| --- | --- | --- | --- |
| LISTEN_ADDR | Realm IPv4 loopback address and nonzero port | 127.0.0.1:8080 | Optional |
| SERVER_ADDR / VITE_SERVER_ADDR | CLI / Vite target in the same format, set before launch or web build | 127.0.0.1:8080 | Optional |
| ALLOWED_ORIGINS | Comma-separated HTTP origins on localhost or 127.0.0.1 with explicit non-default ports, no spaces | http://localhost:5173,http://127.0.0.1:5173 | Optional |
| `REALM_CONFIG` | Path to the server's realm JSON file | `config/realms/normal.json` | Optional |
| `POSTGRES_PASSWORD` | Initializes the Compose database and supplies the local URL helper | Random value in `.env` on first setup | Required by Compose and by the helper when no URL is exported |
| `DATABASE_URL` | PostgreSQL connection URL for the server and SQLx tests | Node scripts construct a URL for user and database `game` on `127.0.0.1:55432` | Required in the environment for direct server and database test commands. Optional with Node scripts. |

An exported `DATABASE_URL` takes precedence over the Node scripts' local settings. Check the target before running migrations or tests. Never commit credentials. Set `REALM_CONFIG` in the server process environment when overriding the default.

### Realm examples and rulesets

| File | Persistent ID | Ruleset | Intended death behavior |
| --- | --- | --- | --- |
| [normal.json](config/realms/normal.json) | `local-normal` | `normal_v1` | Recoverable death |
| [hardcore.json](config/realms/hardcore.json) | `local-hardcore` | `hardcore_v1` | Permanent death, memorial archival and slot release |

The server enforces the ruleset binding now. Character death and recovery are planned. Both examples use the same four fields.

```json
{
  "realm": "local-normal",
  "title": "Development server",
  "ruleset": "normal_v1",
  "slots": 4
}
```

- `realm` accepts 1–48 lowercase ASCII letters, digits or hyphens. A new ID registers a separate realm.
- `title` accepts 1–48 printable ASCII characters without leading or trailing spaces.
- `ruleset` must match a supported version. Changing an existing binding requires explicit migration.
- `slots` accepts integers from 1 through 255. The server reads the title and slot count at startup. Only the realm ID and ruleset are persisted.

Unknown fields fail validation. To try Hardcore on the default port, stop the running server first. To keep both realms running, set LISTEN_ADDR to 127.0.0.1:8081 for Hardcore and set the desired client target to match.

**Linux**

```sh
node scripts/dev.mjs hardcore
```

**PowerShell**

```powershell
node scripts/dev.mjs hardcore
```

The PowerShell setting lasts for that session. Use a new terminal to return to the default.

### Account email

Open [Mailpit](http://127.0.0.1:8025/) to inspect synthetic messages after workspace tests. Use disposable addresses only. The inbox is local and unauthenticated. Account tests always use loopback port 1025.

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
cargo test --workspace --locked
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
| Browser connection fails | Check server readiness and use the documented HTTP origin on port 5173. The server accepts browser origins at localhost or 127.0.0.1 on that port. |
| The session ends after five minutes | The v1 session has a five-minute receive timeout. Reconnect manually. |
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
