---
title: Controls and navigation
sidebar:
  order: 1
---

Look for the highlight and the **>** beside a selected row. Brackets around a letter in the footer show a shortcut. When you see a command line instead, type a word and press **Enter**. **Esc** backs out of a selection. Select any screenshot to read the full-size text.

| Where you are | What to open |
|---|---|
| At the inn | [Tavern](/termyra/interface/tavern/) · [Conversations and Journal](/termyra/interface/conversations/) |
| Planning a trip | [Board and preparation](/termyra/interface/board/) · [Company](/termyra/interface/company/) |
| In the field | [Exploration](/termyra/interface/exploration/) · [Combat](/termyra/interface/combat/) |
| Reviewing a member | [Character sheet and advancement](/termyra/interface/sheet/) · [Inventory and equipment](/termyra/interface/inventory/) |
| At Orla’s counter | [Merchant and storage](/termyra/interface/merchant/) |

## Navigation

Use Left and Right to change class, review and character sheet tabs. Up and Down select choices. Page Up and Page Down scroll longer details. Each sheet tab remembers its own position. On narrow screens, find level, experience and supplies on Overview. In combat, numbers select categories and Enter confirms. Preparing a contract opens a dialog over the board. Esc returns to the highlighted row. Only D departs.

Browser buttons follow the terminal layout. Click a service to open it. Click another contract to select it, then click the selected contract to prepare. Use **Depart** or D to commit. Use native text selection and paste in fields. On the identity step choose **Review** after filling in the name and optional pronouns. Use Y to confirm, Esc to edit or X to cancel.

## Settings and playback

Select **Settings** or press **P** at the opening menu, even offline. In play press **Esc** to open the game menu, then **P**. During playback press **P** directly. Use **Up/Down** to select a preference and **Left/Right** to change it. In the browser you can click a row. **Enter** applies changes, **Esc** cancels and **R** previews the defaults. Apply to keep them.

- **Theme** previews colors immediately. Terminal follows the native background. Termyra uses the game palette and is the browser default. Monochrome keeps selection markers. Native **Color depth** offers Auto, ANSI, 256 colors and True color.
- **Reduced motion** keeps the opening landscape still and limits highlights during play. Auto follows your browser preference. On and Off override automatic detection. Timing is separate.
- **Event speed** sets the usual pause between events. Choose Relaxed (0.9 seconds), Normal (0.55), Fast (0.25) or Instant. Longer field messages can stay longer.
- **Detailed rolls** shows dice and modifiers by default. Turn it off for shorter combat and field checks. Trap saves report success or failure and the consequence. **Effect timers** adds durations to the combat log. Expanded combat history keeps the calculations.

These choices stay on this device across servers and characters. Browsers use the site’s local storage under `termyra.settings`. Native clients keep `settings.json` beside `connection.json` in `$XDG_CONFIG_HOME/termyra/`, normally `~/.config/termyra/`, or `%APPDATA%\termyra\` on Windows. If settings are unreadable, the client uses defaults and keeps changes in memory. Repair the file or move it aside before restarting to save again.

## Advanced native overrides

Shell overrides take precedence over saved preferences for this launch. They leave the saved values intact. Set `TERMYRA_REDUCED_MOTION=1` to disable highlights. The native default follows your terminal background. Set `TERMYRA_THEME=termyra` for the full browser palette or `TERMYRA_THEME=monochrome` for color-free focus. NO_COLOR still takes precedence. Use `TERMYRA_BACKGROUND=light` for a light terminal, `TERMYRA_ASCII=1` for simple borders and `TERMYRA_COLOR=ansi`, `256` or `truecolor` to override detection.
