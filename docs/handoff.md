# Character management and terminal interface

P2 is accepted. P3 is implemented and verified on Linux. The deployment split and UI-01 through UI-03 are complete. Both clients enter the authorized roster and support Quick and Custom creation, inspection, selection, recovery and archives. No P4 work is authorized.

## Prior deployment evidence

DEP-01 passed the full workspace check, isolated deployment suite and Linux browser and terminal journeys. The old edge stack had 66 accounts before baseline tests. All 70 IDs at migration, the CA certificate and .env checksum matched immediately after migration. The new seven-service development stack passed registration, recovery, browser restart and WSS entry. The separate-network suite tested changed origin, verified TLS, MIME, caching and outages. Native Hardcore entry succeeded without web and a Normal socket answered a ping across web replacement on a different IP. Replacing Caddy itself may disconnect sockets. Preserve the data and ca volumes and the ignored configuration. See [operator instructions](../README.md#independent-updates).

Setup accepts explicit SMTP_MODE matching the selected stack. Omit it for automatic defaults. The isolated deployment suite generates its own settings. See OPS-01/02 and TEST-01 for external verification gaps and fixed host test ports.

## Player interface

UI-03 adds L/C/Q, authenticated account labels and a persistent service indicator. Ashenfall and Blackmarsh are display defaults only. The account API adds two response headers. GAME_ABBR is optional. The isolated deployment check passed on Linux. Chromium reported ERR_NETWORK_CHANGED during concurrent Docker changes. Rerunning separately passed, including session expiry, nine realms and a long label. Run Docker replacement checks separately from Chromium.

UI-02 supersedes the centered crest and gold treatment. See the [interface guide](engineering/interface.md). Native and browser clients share a compact title path, adaptive workspace, contextual keys and a realm table with separate details. Only the directory fields available today are shown. This session passed node scripts/check.mjs and Linux --e2e with disposable Secret Service, Chromium restart, account recovery, real outages, reconnect and terminal restoration. The first resize check sent a key during repaint. Waiting for the resized footer resolved it. Verified PTY cells from 38×18 to 160×50 plus smaller resize messaging, ANSI, NO_COLOR, light and dark, ASCII and Unicode. Chromium checks included 320–1200 pixels, a 48-character title and CSS zoom. No physical terminal, screen reader or Windows validation.

Compare ignored target/refinement-baseline and target/review in target/review/index.html. Set REVIEW_BASELINE=target/refinement-baseline to regenerate the comparison. Keep captures before cleaning build artifacts.

## P3 verification

Deploy the upgraded realm image to each realm before releasing clients that request character commands after v2 entry. Older clients still receive the same admission. Use [the client guide](../README.md#project-status) and [verification instructions](testing/checks.md#character-creation-and-storage). Selection holds a fenced character session. It stops at character information. Adventures, progression and pending capabilities remain future milestones.

This session passed node scripts/check.mjs with RUST_TEST_THREADS=2, including SQLx concurrency and rollback, creation catalog coverage, both clients and generated types. The disposable --deployment run created a Hardcore character through the CLI with web offline, checked an empty Normal roster, replaced web at a new IP, restarted Hardcore and reselected the saved character. The remote origin passed independent service failures. The local development stack was preserved. Run the database suite, --deployment and --e2e sequentially. A concurrent PostgreSQL interruption recovered without a reset.

The extended socket tests consume more tickets. The original combined journey hit the 30 POST source limit. The recovery journey now uses a fresh supervised account process on the same database. The clients reconnect between automated command bursts. The shared-address client test waits for the source window before password recovery. Existing production limits still apply. A reviewed build lives only on its admitted socket. Recheck the roster after interrupted confirmation. The current authored combinations fit the wire budget. Oversized future content needs pagination or revision before release.

The final --e2e run passed with disposable Secret Service and Chromium. Browser Quick creation, shared native selection, deletion, recovery, retirement, reconnect, Custom creation, a reserved name rejection, suggestion retry, browser Custom cancellation and 320 px and 38×18 draft preservation passed. Both clients returned to normal authentication flows. The refreshed gallery passed image and layout checks at 1440 and 360 pixels. A final browser heading adjustment preserves character capitalization and passed lint, tests, build and visual review.

Next owner decision is P4 scope and mechanics approval. Do not start P4 without it. Existing platform and external deployment gaps remain in the backlog.
