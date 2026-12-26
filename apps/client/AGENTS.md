# Shared player client

## Terminal ownership

- Keep raw mode, alternate screen and cursor ownership together. Pair ratatui::init with restoration after run returns, including recoverable input, draw and network errors. Restore before printing diagnostics. Preserve panic cleanup when changing initialization or panic hooks. Unwind partially completed setup.
- Keep one reader for Crossterm events. Distinguish key presses from releases and repeats. Preserve Enter to connect, Esc to cancel or disconnect, and lowercase q or Ctrl+C to quit in the diagnostic connection menu. Scope shortcuts so text entry can accept ordinary letters.
- Use the current frame area after resize. Keep status and the recovery action visible at narrow widths. Measure terminal cells, account for combining and wide glyphs, and avoid splitting graphemes. Provide readable fallbacks for limited color or glyph support. Never interpret remote terminal escapes.

## Event loop

- Keep key mapping and session transitions testable without a terminal. Rendering reads view state and must never initiate a connection.

- Keep input responsive while connecting, receiving and closing. Preserve the same pending handshake across redraws. Cancel it on exit. Bound shutdown and handle EOF without polling a closed stream in a loop.
- Render on state, input or size changes. Avoid idle busy loops. Keep drafts, cursor and scroll position independent of server output. Never draw concurrently from network tasks.
- Distinguish incompatibility, unavailability, unexpected connection loss and intentional disconnect. Validate server labels before rendering. Retry only with a fresh session.

## Verify from the root

Run `cargo test --locked -p termyra-client` for key mapping and response handling. For lifecycle changes launch `cargo run --locked -p termyra-client` in a terminal using the [smoke procedure](../../docs/src/content/docs/development/testing.md). Inspect narrow and normal sizes, cancel during connection, reconnect and quit. Check that echo, cursor and original screen return on normal exit and any affected error path. Inline tests cannot prove terminal restoration.

Follow the [player interface guide](../../docs/src/content/docs/development/client.md). Keep theme and cell layout in the view, key transitions independent of I/O and shortcuts optional. Review styled PTY buffers including ASCII, NO_COLOR, light and dark backgrounds, narrow resize and masked cursor movement.

Keep selection styles on row cells, clear of contextual details. Use bracketed keys, measured input windows and a textual cursor. Never require a font, theme or color depth. Use subdued dividers, color-independent cues and case-insensitive menu shortcuts. Test with unavailable storage and narrow title paths.

For controlled play follow the [gameplay design and approval gates](../../docs/design/interface.md). Keep scene controllers and rendering separate from the roster.

For creation and roster views reuse accounts/view/sheet.rs for character sections, cell wrapping, selection ranges and bounded reading offsets. Keep the editor mode and draft separate from the visible step. Check the last choice page, clipped labels in detail, review cancellation, monochrome focus and safe management defaults in a live PTY.

The termyra-client package owns both targets under [ADR 008](../../docs/decisions/008-unified-client.md). Compile shared modules on native and wasm32. Isolate terminal events, native transport and keyring handling from browser bindings. Changes to shared presentation require the [browser checks](../web/AGENTS.md) too.

Render equipment and services from typed server facts. Route social input before gameplay and preserve the underlying scene. Use just preview or just capture for layout changes. Use node scripts/check.mjs --social for delivery, isolation and real client integration. Keep fixtures behind the preview feature.

Use the server’s visible utterances and choice IDs for conversations. Keep guest names, actions and narration distinguishable in the current exchange and scrollback on both targets. Test compact wrapping in the connected story and People journeys.
