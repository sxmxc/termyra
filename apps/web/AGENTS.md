# Browser terminal

## State and trust boundaries

- Maintain strict TypeScript and unchecked-index protection. Keep WebSocket ownership and decoding in src/connection.ts. Use src/main.ts to wire the view to the connection lifecycle. Keep rendering logic out of socket callbacks. Model new lifecycle states explicitly so a stale close cannot overwrite a successful retry.
- Import generated types and limits from src/protocol.ts. Follow the [protocol guide](../../crates/protocol/AGENTS.md) for changes. Validate unknown JSON, UTF-8 byte length, exact keys, numeric ranges, labels and ruleset membership before rendering. A cast cannot validate input.
- Own one active attempt per view. Bound negotiation, clear timers, detach socket handlers, close on page exit and clean up listeners on teardown. Handle error followed by close once. Never reconnect after deliberate cancellation without user intent.

## Browser interaction

- Use landmarks, headings, native controls, visible focus and keyboard-accessible actions. Announce connection changes through the existing polite live region. Avoid refocusing the toggle on every message or announcing entire histories.
- Use textContent for untrusted strings. Preserve input, selection and composition while receiving events. Keep scrollback bounded. Follow new output only when already at the end.
- Keep the terminal layout readable at narrow widths, zoom and long labels. Check contrast, wrapping, status visibility and tab order. Avoid layouts dependent on a fixed viewport or mouse hover.

## Verify from the root

Choose relevant checks from `npm --prefix apps/web run lint`, `npm --prefix apps/web test` and `npm --prefix apps/web run build`. Exercise decoder failures in Node for schema changes. For meaningful UI changes launch `npm --prefix apps/web run dev -- --host 127.0.0.1 --strictPort` and inspect the [smoke scenarios](../../docs/testing/checks.md) in an actual browser. Check focus and layout visually in connected, disconnected and error states.

## Deployment

Follow [ADR 005](../../docs/decisions/005-deployment.md). Build and replace web independently of ingress, accounts, realms and development utilities. Ship only compiled public assets and their static server. Keep branding and endpoints at runtime. For delivery changes check entry revalidation, immutable hashed assets and live realm continuity with the deployment suite.

Follow the [player interface guide](../../docs/engineering/interface.md). Reuse semantic CSS roles and keyboard controls. Preserve native form editing, accessible names and focus. Inspect desktop and narrow screenshots with real authentication, interruption and offline selection.

Use the browser viewport for the terminal shell. Keep monospace typography, rectangular controls, native fields and keyboard-accessible footer commands. Let management lists expand independently of form widths. Keep account availability and realm socket state distinct in the persistent header. Respect modifier keys, composition and editable fields.

For controlled play follow the [gameplay design and approval gates](../../docs/design/gameplay/README.md). Keep scene controllers and rendering separate from the roster.

For creation and roster views reuse sheet.ts for semantic character sections and pane scrolling. Validate new character data before display and disconnect observers when leaving a realm. Preserve focused controls, native text editing and safe confirmation defaults. Check wrapped tables, keyboard scrolling, saved-state feedback and narrow layouts in Chromium.
