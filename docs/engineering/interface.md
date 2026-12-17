# Player interface

The title screen pairs a sword and mountain silhouettes with the configured game title. Keep the artwork independent of the name. Use straight edges, compact monospaced text, one prominent action and short, specific feedback. Leave diagnostics in their separate connection mode. Show only actions that work.

## Shared roles

[Browser styles](../../apps/web/src/style.css) and the [terminal theme](../../apps/cli/src/accounts/view.rs) own presentation. Dark surfaces use #10131A and #191E29, selected rows #293B50, text #D5D9E0 and secondary text #A4AFC3. Use gold #D6AD60 for titles and focus, blue #83BDE8 for actions, green #82C69A for availability and amber #E9AC56 for caution. Pair color with labels, a selection marker and visible input boundaries. Keep secrets masked, including codes. Use headings, native controls, accessible names and polite status updates in the browser.

The terminal uses the player's background by default. SUD_BACKGROUND=dark opts into an application background. SUD_COLOR supports truecolor, 256, ansi and mono. A nonempty NO_COLOR takes precedence. Otherwise use COLORTERM and TERM hints. SUD_ASCII=1 replaces Unicode ornamentation. Never change terminal preferences. Use ordinary cell widths and grapheme boundaries. Preserve raw mode cleanup and cursor restoration.

## Layout and input

- Center title and authentication screens. Bound field widths and keep the active cursor in view. On small screens omit ornamentation before hiding information. Retain drafts and selection through resize. Give a resize instruction when the view cannot fit.
- Pair realm rows with contextual rules. Stack details below the list when narrow. Keep offline rows inspectable. Only join available realms. Use the same pattern for P3 rosters and creation choices with server-provided names, values and comparisons. Keep the review editable before confirmation.
- Future gameplay separates status, narrative, contextual actions and command input. Preserve scroll position and drafts as messages arrive. Social input must never advance an adventure.

Use arrows to move through menus, Home/End and Page Up/Down for list bounds, Tab and Shift+Tab for focus, Enter for selection or submission, Space for toggles and Escape for back or cancellation. Keep text editing and browser shortcuts intact. Reuse [terminal navigation](../../apps/cli/src/accounts/navigation.rs) and [browser controls](../../apps/web/src/controls.ts). Treat shortcuts as optional.

## Review

Run the [Linux journeys](../testing/checks.md#environment-independence-and-deployment). Review the actual browser captures and styled PTY buffers in target/review/index.html. Keep baseline captures under target/before for comparison. Exercise narrow and desktop browser widths, zoom, 80×24 through 160×50 terminals, smaller resizes, monochrome, light and dark backgrounds, long labels, failed login, missing secure storage and offline realms. Never include secret input or raw session streams in a review.
