# Diagnostic v1

Keep this path for [lifecycle tests](../../tests/e2e/system/lifecycle.py), compatibility, malformed negotiation, focus, close and terminal restoration. It has no identity, session, TLS or character access. Never enter credentials. Use a disposable checkout with isolated ports and project for manual probes. Revisit removal only after migrating those tests and reviewing compatibility.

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
