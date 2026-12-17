# Player interface

**The world is fantasy. The interface is a terminal.** Both clients share this identity. Let narrative, characters and decisions convey atmosphere. Build hierarchy with alignment, spacing, selection and contextual actions. Artwork is optional. Avoid decorative fantasy elements, artificial activity, boot effects, CRT filters and dashboard cards. Use btop, lazygit, k9s and htop as references for organization and keyboard interaction. Keep the workspace dense enough to compare decisions and sparse enough to scan them. Show working actions and meaningful technical information. Keep developer diagnostics separate.

## Shell and navigation

- Use the viewport. A compact header identifies the configured title and current context. Keep title and breadcrumb left and identity and state right. GAME_ABBR overrides automatic initials. Use the authenticated display name, never the login identifier. Distinguish the last account response from an admitted realm socket. Avoid polling. Drop the abbreviation first, then secondary context and identity if necessary. Keep the current task visible in the workspace. Truncate long titles last. On the web allow wrapping.
- Center compact menus and forms as a unit. Use equal menu widths, a visible > cursor, aligned labels, bounded input regions, a clear submit action and quieter recovery links. Mask passwords and codes. Keep unavailable optional storage out of the focus order and explain it next to the unchecked control.
- Put feedback and bracketed commands near the bottom. Show valid actions for the current focus. Display mnemonic keys in uppercase. L logs in, C creates an account and Q quits native. Accept either case outside editable fields. Arrows navigate, Home/End or Page Up/Down reach the ends, Tab and Shift+Tab move focus, Space toggles, Enter selects or submits and Esc backs out or cancels. Keep browser editing, zoom, shortcuts and mouse access intact.
- For management, align rows under headings. Keep selection inside the list. Update adjacent details immediately and stack them on narrow displays. Preserve identity through refresh, scroll the cursor into view, and retain drafts on resize. In the directory Enter joins an available realm, R refreshes and A or Esc opens Account. Offline rows remain inspectable.

## Presentation

[Browser CSS](../../apps/web/src/style.css) and [terminal theme](../../apps/cli/src/accounts/view/theme.rs) own semantic colors. Use #10151C for the dark ground, #202A36 for fields, #204353 for selection, #D5DFE9 for ordinary text, #9EB0C4 for secondary text and #354658 for separators. Subdue supporting text and disabled controls while keeping them legible. Cyan identifies focus, keys and headings, blue marks secondary actions, green signals availability and amber warns of consequences. Use red for errors and danger and purple for magic. Pair color with text. Reserve red, blue, green, violet and gold for health, mana, stamina, experience and currency respectively.

Use ordinary monospace fonts in the browser, semantic controls, visible focus and polite status updates. Respect terminal defaults. SUD_BACKGROUND=dark opts into a painted surface and SUD_BACKGROUND=light adjusts accents without painting the background. SUD_COLOR accepts truecolor, 256, ansi and mono. A nonempty NO_COLOR wins. Otherwise detect COLORTERM and TERM. SUD_ASCII=1 uses simple separators. Measure terminal cells at grapheme boundaries. Restore terminal state on exit. No essential action may depend on color, font weight, glyph set or theme.

## Character and gameplay direction

### Roster and control

Open the active roster on admission. Show slot use and put Quick (Q) and Custom (C) in the workspace on an empty roster. Keep A for archives. Hide creation when full. Align name, level, class and state. Let the highlighted character drive a separate summary with origin, scores, training, kit, inventory and availability. Preserve selection by character ID on refresh and return. Enter selects an active character and acquires control. I or Enter on an archive inspects without taking control. Label these states explicitly.

Keep lifecycle actions inside Manage (M). Offer D for a seven-day recoverable deletion, T for permanent retirement and U only for an eligible restoration. Show the actual recovery deadline when available. Explain slot and name consequences. Never focus a destructive operation by default. Use a separate review with explicit Y and safe Esc. Keep memorials distinct from recoverable deletions.

### Creation and character sheets

- Show mode, position, completed steps, current step and remaining path. Shorten to mode, position and current step when necessary. Quick recommends after race and class. Custom adds a hub of independently editable choices. Include that hub during optional Quick edits too. Enter chooses a row. N fetches more choices and F returns to the first page.
- Retain compatible choices on revision. Report dependent replacements and show the revised values. Keep ordinary typing in identity fields. Label pronouns everywhere. Suggestions use the same server policy as typed names. Returning from review preserves fields. Y creates, Esc edits and X discards the draft. Explain permanence, slot use and the admitted realm’s death rule before commitment.
- Reuse the sheet sections across summaries, review, inspection and selection. Pair identity or editing controls with supporting detail. Use accent headings, quiet aligned labels and primary values. Keep prose separate from grants. Align attribute, purchased score, bonus, total, signed modifier and cost. Show remaining allocation while buying and flag unspent points during creation.
- Identify trained skills by attribute, source and choice or grant. List proficiencies separately. Name the starting package once and count its contents separately from background possessions and current inventory. Keep paired trait benefits, drawbacks and incompatibilities together. Render unavailable effects as secondary text with an explicit availability label. Use server data and pinned labels. Never infer combat roles or show internal IDs.
- Keep the selected row visible and its highlight inside its column. Reserve space for a range or directional hint only when content overflows. Reset the detail offset on selection change. Give reading panes independent scrolling with Page Up and Page Down, visible focus and native browser scrolling. Wrap at cell boundaries in the terminal. Stack on narrow screens and keep the complete selected value accessible in details.
- Use green for success, neutral or cyan for information, amber for warnings, red for failures or irreversible harm and subdued text for unavailable effects. State the outcome in words. Preserve a cursor or focus cue in monochrome.

Keep combat targets, party resources, dice results, inventory and action choices aligned for quick comparison. Future gameplay keeps narrative and searchable history beside party resources, objectives, exits and contextual actions. Preserve command drafts and scroll position. Provide history, contextual completion, targets, aliases, help, discoverable actions, structured feedback and separate journal and chat access. Only game commands belong here. Never execute operating system commands or advance the adventure through chat.

## Visual review

Check affected views and input at representative sizes. For requested comparisons or comprehensive redesigns use the [Linux journeys](../testing/checks.md) with --review before and after. Save the first target/review directory separately and set REVIEW_BASELINE to that copy for the second run. Inspect target/review/index.html. Distinguish live Chromium screenshots from styled PTY cells reconstructed by pyte. Exclude secrets and raw streams. Choose affected cases from 80×24, 100×30, 120×40, 160×50 and smaller resizes, light and dark backgrounds, ASCII, Unicode, reduced color, desktop and narrow browser widths and zoom. Exercise keyboard focus, recovery, outages, long labels, empty states and interrupted input.

### Expedition scenes

Keep character and location above the resource line, narrative, intent and last outcome. Put numbered choices beside those details, stacking on narrow displays. Use the current server choice order, with keyboard and browser buttons submitting the same action and revision. I opens the controlled sheet without consuming a turn. Esc returns to play from the sheet and releases control from play. Distinguish extraction from completion and state permanent death risk before departure.
