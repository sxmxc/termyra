# 008. One Rust player interface

Accepted. Supersedes the browser implementation and binding generation choices in [001](001-foundation.md) and [003](003-accounts.md). Deployment independence in [005](005-deployment.md) and trust boundaries in [007](007-realm-provisioning.md) still apply.

## Decision

The termyra-client package builds the termyra binary and a termyra_web WebAssembly library. Both compile the same account form, directory, character editor, roster, gameplay controllers, Serde wire models and Ratatui views. Platform modules supply input, transport, lifecycle and credentials. Authority stays in the services. A browser replacement has no database, configuration or protocol migration of its own.

The native target uses Crossterm, Tokio and the native credential stores in [ADR 003](003-accounts.md). The browser uses [Ratzilla 0.3.1 CanvasBackend](https://docs.rs/ratzilla/0.3.1/src/ratzilla/backend/canvas.rs.html) through [wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/). Canvas preserves the approved cell layout and avoids creating one DOM node per cell. The cost is explicit accessibility, text input and pointer integration. Rust exports a readable frame and named control regions. The platform module maps them to focusable controls, native editable fields and status announcements. Use the system monospace stack. Recheck the backend's 10 by 19 pixel grid and five pixel inset on upgrades. Measure resize and zoom against CSS pixels and scale the backing buffer for display density. Draw on input, resize and network transitions. The [signed-out scene](../src/content/docs/development/client.md#signed-out-menu) also schedules local decorative frames while visible. Live event playback schedules one redraw per visible step. Cancel the timer on teardown. Reduced motion disables emphasis independently of event timing.

Account HTTP uses same-origin fetch with browser-managed HttpOnly cookies. Only a short-lived admission ticket goes into the first WSS frame. Native credentials and browser cookies stay separate. Never replay a pending mutation on reconnect. Rediscover realms and select the character to read durable state.

## Consequences

[The evaluation](#browser-evaluation) established visual reuse. Keeping two screen implementations would leave navigation, validation and gameplay changes duplicated. Rust changes now require both target builds. Keep JavaScript limited to browser capabilities and verify real input, keyboard focus, pointer regions, assistive output and scaling on each affected view. The [web image](../../apps/web/Dockerfile) packages static assets independently with content hashes. The only additional script permission is `wasm-unsafe-eval` for module compilation.

The native executable and browser library share the termyra-client manifest, footer and local version dialog. Adapters supply platform input and build target. Contract checks use semantic wire versions independently of client releases.

## Browser evaluation

Checkpoint 6790cce evaluated sharing the approved Ratatui tavern and board. The owner chose the full shared implementation in [ADR 008](008-unified-client.md). The exploratory source and its original measurements remain recoverable from that commit. The current [review procedure](../src/content/docs/development/testing.md) exercises the regular clients.

The comparison showed that Ratatui selection, tables, colors, wrapping and game navigation could run in the browser. The [Canvas backend](https://docs.rs/ratzilla/0.3.1/src/ratzilla/backend/canvas.rs.html) gave predictable coordinates for compact layouts. A canvas alone lacked semantic navigation and ordinary browser text editing. Browser zoom and high-density displays exposed the difference between layout dimensions and the backing bitmap. The production adapter addresses those findings with native inputs, an accessible transcript, positioned controls and density-aware canvas resizing.

The evaluation covered a limited part of gameplay. Its timings and reuse measurements describe that revision only. Use the live comparison gallery to assess the full client.
