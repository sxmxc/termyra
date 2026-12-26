---
title: Controls and navigation
sidebar:
  order: 1
---

Look for the highlight and the **>** beside a selected row. Brackets around a letter in the footer show a shortcut. When you see a command line instead, type a word and press <kbd>Enter</kbd>. <kbd>Esc</kbd> backs out of a selection. Select any screenshot to read the full-size text.

| Where you are | What to open |
|---|---|
| At the inn | [Tavern](/termyra/interface/tavern/) · [Conversations and Journal](/termyra/interface/conversations/) |
| Planning a trip | [Board and preparation](/termyra/interface/board/) · [Company](/termyra/interface/company/) |
| In the field | [Exploration](/termyra/interface/exploration/) · [Combat](/termyra/interface/combat/) |
| Reviewing a member | [Character sheet and advancement](/termyra/interface/sheet/) · [Inventory and equipment](/termyra/interface/inventory/) |
| In chat | [Messages and whispers](/termyra/playing/tavern/#send-a-message) · [Reporting](/termyra/interface/tavern/#report-a-message) |
| At Orla’s counter | [Merchant and storage](/termyra/interface/merchant/) |

## Navigation

| Context | Control | Result |
| --- | --- | --- |
| Class, review and character sheet | <kbd>Left</kbd> / <kbd>Right</kbd> | Change tabs |
| Lists | <kbd>Up</kbd> / <kbd>Down</kbd> | Select a choice |
| Longer details | <kbd>Page Up</kbd> / <kbd>Page Down</kbd> | Scroll |
| Combat | Number, then <kbd>Enter</kbd> | Select a category and confirm |
| Expedition preparation | <kbd>Esc</kbd> | Return to the highlighted offer |
| Expedition preparation | <kbd>D</kbd> | Depart |

Each sheet tab remembers its position. On narrow screens, find level, experience and supplies on Overview. Preparing for an expedition opens a dialog over the board.

Browser buttons follow the terminal layout. Click a service to open it. Click another row to select it, then click the selected row to prepare. Use **Depart** or <kbd>D</kbd> to commit. Use native text selection and paste in fields. On the identity step choose **Review** after filling in the name and optional pronouns. Use <kbd>Y</kbd> to confirm, <kbd>Esc</kbd> to edit or <kbd>X</kbd> to cancel.

## Settings and playback

Select **Settings** or press <kbd>P</kbd> at the opening menu, even offline. In play press <kbd>Esc</kbd> to open the game menu, then <kbd>P</kbd>. During playback press <kbd>P</kbd> directly.

Use <kbd>Up</kbd> / <kbd>Down</kbd> to select a preference and <kbd>Left</kbd> / <kbd>Right</kbd> to change it. In the browser you can click a row. <kbd>Enter</kbd> applies changes, <kbd>Esc</kbd> cancels and <kbd>R</kbd> previews the defaults. Apply to keep them.

- **Theme** previews colors immediately. Terminal follows the native background. Termyra uses the game palette and is the browser default. Monochrome keeps selection markers. Native **Color depth** offers Auto, ANSI, 256 colors and True color.
- **Artwork** controls the opening landscape and illustrations in play. Smaller windows leave more room for text by hiding pictures.
- **Reduced motion** keeps the opening landscape still and limits highlights during play. Auto follows your browser preference. On and Off override automatic detection. Timing is separate.
- **Event speed** sets the usual pause between events. Choose Relaxed (0.9 seconds), Normal (0.55), Fast (0.25) or Instant. Longer field messages can stay longer.
- **Detailed rolls** shows dice and modifiers by default. Turn it off for shorter combat and field checks. Trap saves report success or failure and the consequence. **Effect timers** adds durations to the combat log. Expanded combat history keeps the calculations.

These choices stay on this device across servers and characters. Browsers use the site’s local storage under `termyra.settings`. Native clients keep `settings.json` beside `connection.json` in `$XDG_CONFIG_HOME/termyra/`, normally `~/.config/termyra/`, or `%APPDATA%\termyra\` on Windows. If settings are unreadable, the client uses defaults and keeps changes in memory. Repair the file or move it aside before restarting to save again.

## Advanced native overrides

Shell overrides take precedence over saved preferences for this launch. They leave the saved values intact. Set `TERMYRA_REDUCED_MOTION=1` to disable highlights. The native default follows your terminal background. Set `TERMYRA_THEME=termyra` for the full browser palette or `TERMYRA_THEME=monochrome` for color-free focus. NO_COLOR still takes precedence. Use `TERMYRA_BACKGROUND=light` for a light terminal, `TERMYRA_ASCII=1` for simple borders and `TERMYRA_COLOR=ansi`, `256` or `truecolor` to override detection.
