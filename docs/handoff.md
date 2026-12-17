# Independent deployment and player interface priority

P2 is accepted. Both clients reach authorized realm entry. P3 storage, engine and content are in place through P3-10b. P3-10 socket operations and P3-11/12 clients and verification remain open. No character screens exist yet. Resume P3-10 with bounded reads before mutations. Keep P4 and unresolved mechanics on hold.

## Prior deployment evidence

DEP-01 passed the full workspace check, isolated deployment suite and Linux browser and terminal journeys. The old edge stack had 66 accounts before baseline tests. All 70 IDs at migration, the CA certificate and .env checksum matched immediately after migration. The new seven-service development stack passed registration, recovery, browser restart and WSS entry. The separate-network suite tested changed origin, verified TLS, MIME, caching and outages. Native Hardcore entry succeeded without web and a Normal socket answered a ping across web replacement on a different IP. Replacing Caddy itself may disconnect sockets. Preserve the data and ca volumes and the ignored configuration. See [operator instructions](../README.md#independent-updates).

Setup accepts explicit SMTP_MODE matching the selected stack. Omit it for automatic defaults. The isolated deployment suite generates its own settings. See OPS-01/02 and TEST-01 for external verification gaps and fixed host test ports.

## Player interface

UI-03 adds L/C/Q, authenticated account labels and a persistent service indicator. Ashenfall and Blackmarsh are display defaults only. The account API adds two response headers. GAME_ABBR is optional. The isolated deployment check passed on Linux. Chromium reported ERR_NETWORK_CHANGED during concurrent Docker changes. Rerunning separately passed, including session expiry, nine realms and a long label. Run Docker replacement checks separately from Chromium.

UI-02 supersedes the centered crest and gold treatment. See the [interface guide](engineering/interface.md). Native and browser clients share a compact title path, adaptive workspace, contextual keys and a realm table with separate details. Only the directory fields available today are shown. This session passed node scripts/check.mjs and Linux --e2e with disposable Secret Service, Chromium restart, account recovery, real outages, reconnect and terminal restoration. The first resize check sent a key during repaint. Waiting for the resized footer resolved it. Verified PTY cells from 38×18 to 160×50 plus smaller resize messaging, ANSI, NO_COLOR, light and dark, ASCII and Unicode. Chromium checks included 320–1200 pixels, a 48-character title and CSS zoom. No physical terminal, screen reader or Windows validation.

Compare ignored target/refinement-baseline and target/review in target/review/index.html. Set REVIEW_BASELINE=target/refinement-baseline to regenerate the comparison. Keep captures before cleaning build artifacts.

## P3 boundary

Storage already supports ownership checks, timed recovery, fencing and pinned snapshots. The v2 admission loop currently accepts only control frames after entry. Keep diagnostic v1 and existing admission replies compatible. Add versioned, correlated requests scoped to the active lease and configured realm. Bound reads and writes by lease deadlines. P3-10b resolved roster labels from pinned releases. Server tests passed for current, differently named, archived and unlabeled legacy records. Map absent labels explicitly and keep internal IDs out of the UI. Require explicit replay-safe confirmation, content release binding and stale-session rejection before mutations. Follow with P3-11 and P3-12. No P4.
