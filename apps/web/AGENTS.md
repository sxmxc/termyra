# Browser target

Follow [ADR 008](../../docs/decisions/008-unified-client.md) and the [shared client guide](../client/AGENTS.md). Keep public/index.html, screen.css and platform.js limited to startup, platform networking, accessibility, input and sizing. Rust owns every view and transition. Keep native controls aligned with the rendered cells and preserve drafts, selection, composition, tab order, password masking and visible focus.

Keep fetch same-origin, credentials in protected cookies, admission on verified WSS and reply sizes bounded. Cancel outstanding work on teardown. Never reconnect by replaying a mutation. Maintain the production CSP. The image contains only the static application, Nginx configuration and runtime.

Run `just verify wasm`, relevant `just test cli` filters and focused Chromium checks. Use `just review` for a full comparison. Check high density, narrow windows, keyboard and pointer behavior after resize. Update the build and deployment guides with any change to browser dependencies or assets.

Separate pushed events from request replies. Preserve native input composition and prevent pointer events through overlays. Measure the effective Canvas grid before accepting [reference comparisons](../../docs/src/content/docs/development/testing.md).
