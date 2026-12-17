# Player interface

**The world is fantasy. The interface is a terminal.** Both clients share this identity. Let narrative, characters and decisions convey atmosphere. Build hierarchy with alignment, spacing, selection and contextual actions. Artwork is optional. Keep the workspace dense enough to compare decisions and sparse enough to scan them. Show working actions and meaningful technical information. Keep developer diagnostics separate.

## Shell and navigation

- Use the viewport. A compact header identifies the configured title and current context. Derive initials from the title. Omit optional context first on small displays. Only report observed service or session state.
- Center compact menus and forms as a unit. Use equal menu widths, a visible > cursor, aligned labels, bounded input regions, a clear submit action and quieter recovery links. Mask passwords and codes. Keep unavailable optional storage out of the focus order.
- Put feedback and bracketed commands near the bottom. Show valid actions for the current focus. Arrows navigate, Home/End or Page Up/Down reach the ends, Tab and Shift+Tab move focus, Space toggles, Enter selects or submits and Esc backs out or cancels. Keep browser editing, zoom, shortcuts and mouse access intact.
- For management, align rows under headings. Keep selection inside the list. Update adjacent details immediately and stack them on narrow displays. Preserve identity through refresh, scroll the cursor into view, and retain drafts on resize. In the directory Enter joins an available realm, R refreshes and A or Esc opens Account. Offline rows remain inspectable.

## Presentation

[Browser CSS](../../apps/web/src/style.css) and [terminal theme](../../apps/cli/src/accounts/view/theme.rs) own semantic colors. Use #10151C for the dark ground, #202A36 for fields, #26435A for selection, #D5DFE9 for ordinary text and #9EB0C4 for secondary text. Cyan identifies focus, keys and headings, blue marks secondary actions, green signals availability and amber warns of consequences. Pair color with text. Reserve red, blue, green, violet and gold for health, mana, stamina, experience and currency respectively.

Use ordinary monospace fonts in the browser, semantic controls, visible focus and polite status updates. Respect terminal defaults. SUD_BACKGROUND=dark opts into a painted surface and SUD_BACKGROUND=light adjusts accents without painting the background. SUD_COLOR accepts truecolor, 256, ansi and mono. A nonempty NO_COLOR wins. Otherwise detect COLORTERM and TERM. SUD_ASCII=1 uses simple separators. Measure terminal cells at grapheme boundaries. Restore terminal state on exit. No essential action may depend on color, font weight, glyph set or theme.

## Character and gameplay direction

On authorization go directly to the roster once supported. Show realm, slot use, name, race, class, applicable specialization, level and status when known. Pair selection with contextual inspection and aligned statistics. Provide entry, creation, archives, restore, deletion and retirement as supported. Distinguish and confirm destructive actions. Keep Quick and Custom drafts editable through review. Use server-provided choices and consequences. Compare equipment and paired trait effects. Align purchased attributes, flexible bonuses, totals, modifiers, adjustment costs and remaining points.

Future gameplay keeps narrative and searchable history beside party resources, objectives, exits and contextual actions. Preserve command drafts and scroll position. Provide history, contextual completion, targets, aliases, help, discoverable actions, structured feedback and separate journal and chat access. Only game commands belong here. Never execute operating system commands or advance the adventure through chat.

## Visual review

Run the [Linux journeys](../testing/checks.md) before and after. Save the first target/review directory separately and set REVIEW_BASELINE to that copy for the second run. Inspect target/review/index.html. Distinguish live Chromium screenshots from styled PTY cells reconstructed by pyte. Exclude secrets and raw streams. Inspect 80×24, 100×30, 120×40, 160×50 and smaller resizes, light and dark backgrounds, ASCII, Unicode, reduced color, desktop and narrow browser widths and zoom. Exercise keyboard focus, recovery, outages, long labels, empty states and interrupted input.
