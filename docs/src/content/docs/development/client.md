---
title: Shared client development
---

The native terminal and browser use the same Rust controllers and Ratatui views. A change to the way a player chooses a reply, for example, belongs in the shared client. The browser also needs a focusable target that covers every line of that reply.

| Task | Start here |
| --- | --- |
| Change what a key does | Find the controller in [accounts](https://github.com/sxmxc/termyra/tree/main/apps/client/src/accounts). For example, [story input](https://github.com/sxmxc/termyra/blob/main/apps/client/src/accounts/play/story.rs) handles selecting and sending replies. |
| Change what appears on screen | Edit the [shared views](https://github.com/sxmxc/termyra/tree/main/apps/client/src/accounts/view). Have the renderer measure the visible rows and register the matching targets. |
| Translate device input | Check [native terminal handling](https://github.com/sxmxc/termyra/blob/main/apps/client/src/accounts/native.rs) or [browser controls](https://github.com/sxmxc/termyra/blob/main/apps/client/src/accounts/web/controls.rs). Keep native text editing and browser shortcuts available. |
| Check the result | [Preview both clients](/termyra/development/setup/#scene-previews), then exercise the [connected journey](/termyra/development/testing/#connected-journeys-and-gameplay-diagnostics) for actions that require the server. |

Build hierarchy with alignment, spacing, selection and contextual actions. Leave enough space to compare choices. Let the narrative and artwork convey atmosphere. When space runs short, preserve the text and controls first. Keep developer diagnostics separate.

## Shell and navigation

- Use the viewport. A compact header identifies the configured title and current context. Keep title and breadcrumb left and identity and state right. GAME_ABBR overrides automatic initials. Use the authenticated display name, never the login identifier. Distinguish the last account response from an admitted realm socket. Avoid polling. Drop the abbreviation first, then secondary context and identity if necessary. Keep the current task visible in the workspace. Truncate long titles last. On the web allow wrapping.
- Center compact menus and forms as a unit. Use equal menu widths, a visible > cursor, aligned labels, bounded input regions, a clear submit action and quieter recovery links. Mask passwords and codes. Keep unavailable optional storage out of the focus order and explain it next to the unchecked control.
- Put feedback and bracketed commands near the bottom. Show valid actions for the current focus. Display mnemonic keys in uppercase. L logs in, C creates an account and Q quits native. Accept either case outside editable fields. Arrows navigate, Home/End or Page Up/Down reach the ends, Tab and Shift+Tab move focus, Space toggles, Enter selects or submits and Esc backs out or cancels. Keep browser editing, zoom, shortcuts and mouse access intact.
- For management, align rows under headings. Keep selection inside the list. Update adjacent details immediately and stack them on narrow displays. Preserve identity through refresh, scroll the cursor into view, and retain drafts on resize. In the directory Enter joins an available realm, R refreshes and A or Esc opens Account. Offline rows remain inspectable.

## Signed-out menu

The opening menu replaces the compact header. Keep the server, connection state, version and feedback in the footer. Native **S** changes server and **Q** quits. The browser stays on its origin. Use the shared menu rows for labels, selection and pointer targets. Keep decorative cells out of the transcript and announcements.

The owner supplied the Dusk artwork in Termyra-dusk-kit. The client embeds [dusk.json](https://github.com/sxmxc/termyra/blob/main/apps/client/assets/dusk.json) as reserved creative material under the [repository policy](https://github.com/sxmxc/termyra/blob/main/README.md#community-and-licensing). It needs no exporter or external files. The [shared view](https://github.com/sxmxc/termyra/blob/main/apps/client/src/accounts/view/dusk.rs) validates the embedded palette and indices once. Each palette entry gives a single-cell glyph, foreground and background. Every patch replaces offset and palette-index pairs on a fresh 132×33 base. The 55×4 logo starts at column 38, row 3, counting from zero. Keep both half-block colors. Use a full block when illuminated halves collapse to one color.

Use the Termyra theme and true color for reference comparisons. Terminal inherits the background. Compact layouts place the inn and cemetery beside the controls. Below 80×24 omit the landscape. Below 55 columns or in ASCII mode use a text title. Keep custom branding visible.

The native event loop and browser adapter schedule visible scenery at 125 ms intervals for a 96-frame cycle. Use elapsed time to skip missed frames. Stop on overlays, connection work, focus loss and hidden pages. Reduced motion holds frame zero independently of event speed. Ambient ticks update only the terminal backend.

## Presentation

The shared renderer loads [illustrations](https://github.com/sxmxc/termyra/blob/main/apps/client/assets/illustrations.json) once, using a palette of single-cell ASCII glyphs and foreground colors. Preserve the underlying panel background, including in empty spaces. Keep silhouettes readable in terminal ink alone, with subdued accents for identifying details. The owner’s Termyra ASCII studies supplied the Warlock, Bell Widow, Goblin Scout, Tin Bell, Edric and Crypt. These and the other emblems are reserved creative material. Stable catalogue identities select pictures independently of labels. Missing artwork leaves the text controls available. The browser omits decorative cells from its readable frame.


[Browser CSS](https://github.com/sxmxc/termyra/blob/main/apps/web/public/screen.css) and [terminal theme](https://github.com/sxmxc/termyra/blob/main/apps/client/src/accounts/view/theme.rs) own semantic colors. Use #0C1521 for the dark ground, #192D41 for fields, #155571 for selection, #E3EDF7 for ordinary text, #94ACBF for secondary text and #38546A for separators. Subdue supporting text and disabled controls while keeping them legible. Cyan identifies focus, keys and headings, blue marks secondary actions, green signals availability and amber warns of consequences. Use red for errors and danger and purple for magic. Pair color with text. In controlled play use the [gameplay color roles](https://github.com/sxmxc/termyra/blob/main/docs/design/interface.md#shared-language-and-input).

Use ordinary monospace fonts in the browser, semantic controls, visible focus and polite status updates. Respect terminal defaults. Native TERMYRA_THEME=terminal inherits the profile background. TERMYRA_THEME=termyra opts into the full Canvas palette. TERMYRA_THEME=monochrome or NO_COLOR keeps reversed focus and default colors. TERMYRA_BACKGROUND=light adjusts accents in terminal mode. TERMYRA_COLOR accepts truecolor, 256, ansi and mono. A nonempty NO_COLOR wins. Otherwise detect COLORTERM and TERM. TERMYRA_ASCII=1 uses simple separators. Measure terminal cells at grapheme boundaries. Restore terminal state on exit. No essential action may depend on color, font weight, glyph set or theme.

## Character and gameplay direction

### Roster and control

Open the active roster on admission. Show slot use and put Quick (Q) and Custom (C) in the workspace on an empty roster. Keep A for archives. Hide creation when full. Align name, level, class and state. Let the highlighted character drive a separate summary with origin, scores, training, kit, inventory and availability. Preserve selection by character ID on refresh and return. Enter selects an active character and acquires control. I or Enter on an archive inspects without taking control. Label these states explicitly.

Keep lifecycle actions inside Manage (M). Offer D for a seven-day recoverable deletion, T for permanent retirement and U only for an eligible restoration. Show the actual recovery deadline when available. Explain slot and name consequences. Never focus a destructive operation by default. Use a separate review with explicit Y and safe Esc. Keep memorials distinct from recoverable deletions.

### Creation and roster sheets

- Show mode, position, completed steps, current step and remaining path. Shorten to mode, position and current step when necessary. Quick recommends after race and class. Custom adds a hub of independently editable choices. Include that hub during optional Quick edits too. Enter chooses a row. N fetches more choices and F returns to the first page.
- Retain compatible choices on revision. Report dependent replacements and show the revised values. Keep ordinary typing in identity fields. Label pronouns everywhere. Suggestions use the same server policy as typed names. Returning from review preserves fields. Y creates, Esc edits and X discards the draft. Explain permanence, slot use and the admitted realm’s death rule before commitment.
- Reuse the sheet sections across summaries, review, inspection and selection. Pair identity or editing controls with supporting detail. Use accent headings, quiet aligned labels and primary values. Keep prose separate from grants. During creation align attribute, purchased score, bonus, total, signed modifier and cost. Show remaining allocation while buying and flag unspent points during creation.
- Identify trained skills by attribute, source and choice or grant. List proficiencies separately. Name the starting package once and count its contents separately from background possessions and current inventory. Keep paired trait benefits, drawbacks and incompatibilities together. Render unavailable effects as secondary text with an explicit availability label. Use server data and pinned labels. Never infer combat roles or show internal IDs.
- Keep the selected row visible and its highlight inside its column. Reserve space for a range or directional hint only when content overflows. Reset the detail offset on selection change. Give reading panes independent scrolling with Page Up and Page Down, visible focus and native browser scrolling. Wrap at cell boundaries in the terminal. Stack on narrow screens and keep the complete selected value accessible in details.
- Use green for success, neutral or cyan for information, amber for warnings, red for failures or irreversible harm and subdued text for unavailable effects. State the outcome in words. Preserve a cursor or focus cue in monochrome.

Keep combat targets, hero resources, dice results, inventory and action choices aligned for quick comparison. Use the appropriate scene hierarchy for narrative, history, resources, objectives and actions. Preserve command drafts and scroll position. Provide history, contextual completion, targets, aliases, help, discoverable actions, structured feedback and separate journal and chat access. Only game commands belong here. Never execute operating system commands or advance the adventure through chat.

## Visual review

Check real keyboard and pointer flows on both targets. Use `just review` for a full [gallery](/termyra/development/testing/). Verify compact and wide layouts, browser zoom, visible focus and readable status announcements.

### Expedition scenes

Render the realm’s available services in order and use typed equipment categories for inspection. Keep shortcuts and labels in the shared view. Display text cannot authorize an action.

Follow the [canonical gameplay design](https://github.com/sxmxc/termyra/blob/main/docs/design/interface.md) for dedicated layouts, navigation, evidence and owner approval. The [installed controls](/termyra/playing/) cover current solo and company play. Preserve the distinction between extraction and completion and warn of permanent death risk before departure.

## Termyra widgets

The [approved study](https://github.com/sxmxc/termyra/blob/main/docs/design/interface.md) governs cell roles. Use Ratatui Layout, Block, ListState, TableState, Tabs, LineGauge, Paragraph and Clear. Keep ASCII meters for terminals without line glyphs. [ratatui-textarea](https://docs.rs/ratatui-textarea/0.9.5/ratatui_textarea/) supplies the chat editor without its default Crossterm feature. Browser fields retain IME, selection and paste. Built-in tabs need no additional tab manager. Wrapped histories use Paragraph line counts and offsets to avoid allocating a scrollview buffer. Centered rectangles keep popup and pointer geometry together. The map uses cardinal coordinates and fog, so automatic node layout would distort known exits. Connection feedback stays event-driven without timer-based spinner frames.

## Settings and event playback

Use the shared [Settings editor](/termyra/interface/#settings-and-playback) for device preferences. Keep a draft for preview and write only on Apply. Platform adapters own storage and wakeups. Pause the presentation while reading combat history, editing settings or chatting. Consume playback controls before evaluating gameplay input. Keep outcome dialogs readable until dismissed.

Name the actor and target. Group a cost with the action and reveal damage, healing and conditions with the corresponding meters. Keep full calculations in expanded history. Distinguish witness speech, observable events and available commands. Describe payment, optional work and losses separately.

## Reading and social controls

Keep long material in a scrollable reading area. Reserve room for responses and navigation. Preserve the selected journal section and individual list positions while browsing. At compact widths open a separate detail view. The server selects known entries, outcomes and combat traits. Avoid fixed scaled statistics in permanent records.

Use badges from the realm for staff identity. A selected message can be reported or blocked. Keep staff actions separate from public chat. Administrator input uses a masked field and never enters draft history.
