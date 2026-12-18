# Unified Rust client

Checkpoint 2 remains approved at c77aa1b and 05f08d7. P4-INFRA at 088c6da remains in place. The owner selected Option C after the [evaluation](ratzilla.md) at 6790cce. The next gameplay checkpoint is P4-A checkpoint 3, Dungeon Master generation and exploration. Wait for explicit approval. Keep the existing solo rules and [acceptance sequence](design/gameplay/README.md).

## Running the game

Use `just up` and open PUBLIC_ORIGIN, or run `just cli` with the same services. See [playing](playing.md), [development](development.md), [commands](../scripts/README.md) and [ADR 008](decisions/008-unified-client.md). The shared client is in apps/cli. The browser image serves only the static release. Use `just rebuild web` to replace it independently. Return to the roster with Esc then L before changing clients.

Preserve .env, .runtime, the development database and both trust domains. Notify the owner before disruptive changes. See [PKI](pki.md) and [backup and rollback](deployment.md#database-migrations). The earlier infrastructure migration verified populated restore and rollback independently of this client change.

## Evidence

- The shared application landed at aacf361 and the old frontend and evaluation launchers were removed at 347b8aa. The shared decoder gained rejection tests at de8367f. Review tooling and prerequisite checks landed at 276a557.
- Linux native and wasm32 builds, optimized binaries, Clippy, shared and protocol tests, the documentation and tooling checks, host TLS static asset checks and the HTTPS review passed. The review used scratch databases and browser profiles. It covered registration, remembered browser sessions, reset, revocation, both WSS routes, creation, management, a cross-client saved expedition, combat and settlement. See `target/review/index.html` locally. The historical comparison archive at `target/history/6790cce-comparison.zip` contains only screenshots and HTML.
- The deployment suite passed after correcting a stale second-tab selector. It covered fresh setup, replacing web during active WSS, restart with persistent characters, dynamic Frosthold provisioning, certificate renewal, remote asset MIME and digest checks, independent outages and recovery. The temporary projects were removed.
- Two normal launches retained the same containers, volume creation times, .env and root certificates. Both clients opened the normal menu without operator credentials. Chromium checks included keyboard editing, clipboard, composition events, 320 px layouts, 150% and 200% zoom, and simulated 2× density. The evaluation project, certificates, data, images and build outputs were retired.

## Limits

Native capture colors follow the terminal environment. The browser exposes a frame transcript and focusable controls. Screen-reader usability, physical device input methods, third-party password managers, other browser engines and Windows credential storage need real platform review. Native remembered login requires a working credential store. Public ACME and external SMTP remain operator checks. The [gameplay audit](../P4-A-IMPLEMENTATION-AUDIT.md) describes historical limitations. The migration retains current exploration and combat mechanics.
