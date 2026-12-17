# P3 character interface

P3 character creation and management are implemented on both clients. P4 is on hold for the owner’s mechanics discussion. See [requirements](product/requirements.md), [provisional mechanics](product/mechanics.md), [the roadmap](roadmap.md) and [ADR 002](decisions/002-content.md).

## Current increment

Deploy upgraded realms before clients. Character protocol v3 follows unchanged v2 admission. Older character clients retain v2 replies. Read [the system description](architecture/system.md) and [the player interface guide](engineering/interface.md). A connection owns its draft and review token. After losing a connection during confirmation, rejoin and inspect the roster before retrying.

Quick and Custom share a server-validated build. The optional editing hub keeps compatible choices on revision. Both clients use reusable character sections, contextual details, explicit confirmation, separate inspection and selection, and a management menu. Class selection continues onto additional pages. A Mage Ash Staff package gives one Ash Staff and one Spellbook. The old repeated wording was a display issue.

The current catalog fits the message budget. Larger future releases must be verified against the 4096-byte cap. Legacy snapshots without a usable pinned catalog and oversized profiles retain basic inspection. Skill descriptions, equipment categories, class roles, resource systems and ability effects need owner direction. Track these in DESIGN-01. Do not infer new mechanics from scores or descriptive text.

## This session

The workspace check passed with RUST_TEST_THREADS=2, including Rust, browser validation, compiled assets, generated types, SQLx, catalog and lifecycle tests. Additional CLI checks covered wrapped graphemes, selection ranges and scroll bounds. The initial development containers disappeared during verification. The successful workspace rerun used an isolated Compose project with a new PostgreSQL volume and Mailpit. No deployment settings were changed.

The full isolated HTTPS suite passed with disposable Secret Service, both WSS routes, a different Normal host and path, TLS rejection, expired leases, interrupted review and stale-token rejection, confirmation replay, selection conflicts, restoration and retirement. The Python WebSocket client logged an EOF during the origin and handshake probes. The subsequent authenticated flows completed. The Linux sessions exercised all eight races and nine classes, invalid and reserved names, trait conflicts, alternative training, equipment, five active slots, Hardcore cancellation and interruption, browser CSS zoom and native live resizing. Current server limits still apply to command bursts. The isolated verification database and Mailpit project were removed after the tests.

The disposable deployment test passed with native Hardcore creation while web was down, a Normal connection across web replacement, realm restart and reselection, changed public origin, verified TLS, isolated credentials and independent outages. The live development applications were not redeployed.

The final visual pass changed identity labels to sit above browser inputs and anchored the shell at magnification. The workspace rerun passed. The first focused rerun passed the new 150% zoom assertions and reached the full roster before SIGTERM. Stopped its detached test processes. The final authenticated rerun passed through logout and gallery generation.

The comparison uses ignored target/p3-before and target/review. Set REVIEW_BASELINE=target/p3-before for the [Linux journeys](testing/checks.md). Checked the gallery at 1440 and 360 pixels. Keep target/review/index.html and target/p3-discussion.md before cleaning build output. Linux PTY and Chromium evidence does not cover physical terminals, a Windows console or screen readers.

## Prior deployment evidence

DEP-01 passed the full workspace check, isolated deployment suite and Linux browser and terminal journeys. The old edge stack had 66 accounts before baseline tests. All 70 IDs at migration, the CA certificate and .env checksum matched immediately after migration. The new seven-service development stack passed registration, recovery, browser restart and WSS entry. The separate-network suite tested changed origin, verified TLS, MIME, caching and outages. Native Hardcore entry succeeded without web and a Normal socket answered a ping across web replacement on a different IP. Replacing Caddy itself may disconnect sockets. Preserve the data and ca volumes and the ignored configuration. See [operator instructions](deployment.md#independent-updates).

Setup accepts explicit SMTP_MODE matching the selected stack. Omit it for automatic defaults. The isolated deployment suite generates its own settings. See OPS-01/02 and TEST-01 for external verification gaps and fixed host test ports.

Run browser and Docker replacement tests sequentially. Docker network changes can interrupt Chromium. Keep all database fixtures disposable and separate from operational data.

## Pre-P4 engineering checkpoint

P3 evidence above is inherited. Its interruption remains unexplained. Use [impact tiers](testing/checks.md) and [developer commands](../scripts/README.md). Fast checks, targeted Clippy, filtered mail delivery and web Roster, concurrent fixture isolation with failure cleanup, development setup twice, backup, health, web and shared realm rebuilds, restart and down/up preservation passed on Linux. Compared CA, synthetic row and .env bytes. Verified native Caddy with Vite CSS update over WSS and account readiness over HTTPS. No acceptance rerun, full suite or gallery. DX-02 remains open. Next align gameplay planning only.
