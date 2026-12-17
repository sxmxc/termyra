# Independent deployment and player interface priority

P2 is accepted. Both clients reach authorized realm entry. P3 storage, engine and content are in place through P3-10b. P3-10 socket operations and P3-11/12 clients and verification remain open. No character screens exist yet. Resume P3-10 with bounded reads before mutations. Keep P4 and unresolved mechanics on hold.

## Deployment evidence this session

DEP-01 passed the full workspace check, isolated deployment suite and Linux browser and terminal journeys. The old edge stack had 66 accounts before baseline tests. All 70 IDs at migration, the CA certificate and .env checksum matched immediately after migration. The new seven-service development stack passed registration, recovery, browser restart and WSS entry. The separate-network suite tested changed origin, verified TLS, MIME, caching and outages. Native Hardcore entry succeeded without web and a Normal socket answered a ping across web replacement on a different IP. Replacing Caddy itself may disconnect sockets. Preserve the data and ca volumes and the ignored configuration. See [operator instructions](../README.md#independent-updates).

Setup accepts explicit SMTP_MODE matching the selected stack. Omit it for automatic defaults. The isolated deployment suite generates its own settings. See OPS-01/02 and TEST-01 for external verification gaps and fixed host test ports.

## Player interface

The baseline exposed connection diagnostics and recovery on the main menu, unmarked terminal fields and duplicate rules alongside session controls. Both clients now have a centered title, contextual verification and recovery, a separate account menu and selectable realm details. Follow the [interface guide](engineering/interface.md). The browser uses a same-origin crest and semantic controls. Native supports color overrides, ASCII and cell-aware editing. Real Linux PTY buffers and Chromium screenshots are combined in ignored target/review/index.html using target/before. Copy the gallery before cleaning build outputs.

The workspace check and deployment suite passed with the redesigned clients. Linux journeys exercised login failure, registration, recovery, credential restoration under disposable Secret Service and Chromium, both realms, directory interruption, an actual Hardcore outage, resizing and terminal restoration. A repeat with request interception timed out at browser registration. The subsequent full rerun passed with the unmodified request and an explicit assertion of its real response. Browser checks used 320, 360 and 1200 pixel widths, including a 48-character runtime title and a separate CSS zoom check. PTY review used 80×24 through 160×50 plus smaller resizes, ANSI, indexed color, true color and monochrome. No physical terminal or screen-reader verification. Hosted CI and external platforms remain open.

## P3 boundary

Storage already supports ownership checks, timed recovery, fencing and pinned snapshots. The v2 admission loop currently accepts only control frames after entry. Keep diagnostic v1 and existing admission replies compatible. Add versioned, correlated requests scoped to the active lease and configured realm. Bound reads and writes by lease deadlines. P3-10b resolved roster labels from pinned releases. Server tests passed for current, differently named, archived and unlabeled legacy records. Map absent labels explicitly and keep internal IDs out of the UI. Require explicit replay-safe confirmation, content release binding and stale-session rejection before mutations. Follow with P3-11 and P3-12. No P4.
