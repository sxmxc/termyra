# Playing on either client

## Account and realm access

Choose **Create account** and use a unique username, synthetic email and a 15–128 character password. Use Enter in the terminal or Tab in the browser. Copy the latest code from [Mailpit](http://127.0.0.1:8025/), re-enter the password and verify within 30 minutes. Resume under **Log in → Verify email**. Resend from verification. Set GAME_TITLE in .env and recreate accounts to change the browser title. GAME_ABBR optionally overrides initials with one to six ASCII letters or digits. The native client reads these settings from its environment. Use L for login, C for registration and Q to quit native. See [display and keyboard options](../docs/engineering/interface.md).

Choose **Log in** with a username or email. Use **Forgot password** to request a reset or resume with **Reset password**. Use the newest code within 15 minutes. Reset signs out all devices.

Remembering is off by default. Tab to Remember me and use Space. Native storage uses Windows Credential Manager or the Linux Secret Service with an unlocked collection. If unavailable use ordinary login. Remembering lasts at most 30 days.

Use arrows to inspect realms, then Enter or **Join**. Escape returns from a realm. Refresh with **Refresh** or R. Use **Account** to sign out here or everywhere. Ctrl+C exits the terminal. See the [interface guide](../docs/engineering/interface.md) for terminal color, background and ASCII overrides.


Both clients register, verify email, recover passwords, sign in, optionally remember a session, switch authorized realms and sign out. Authorized entry opens the active roster. Choose Q for Quick creation or C for Custom. Pick race and class, then review the recommended build or edit it. Use Tab to move through identity fields and actions. Suggestions do not reserve names. At review, Y saves, Esc edits and X cancels. Use Page Up and Page Down for long character details. If a connection drops during confirmation, rejoin the realm and check the roster. Unconfirmed drafts end on disconnect.

Use A to switch between active and archived characters, R to refresh, N for the next page, F to return to the first and Esc to return to realms. Enter selects an active character and I inspects without taking control. Open M to manage the highlighted character. Choose D to delete, T to retire or U to restore a recoverable archive. Review the consequences before confirming. See [content authoring](../content/README.md) for current mechanics, pending effects and validation.

## First expedition

Choose a Normal realm for a recoverable first trip.

Select an active character with **Enter**. At the tavern **B** opens the dungeon board. Use Up and Down to inspect the rooms, threat and reward for each opportunity. In the browser you can also click a row. **R** reviews recovery and a second **R** confirms it. **C** opens your sheet and **I** opens inventory. **Esc** backs out of a review or opens the game menu at the tavern. Use **L** from that menu before switching clients.

1. Pick a Low threat contract. **Enter** opens preparation. **D** departs and **Esc** returns to the board.
2. Pick **1** at the entrance to reach a guard. Use the numbers beside actions or click in the browser. Choices change as you move. Visit unexplored exits and backtrack through visited ones.
3. Attack is free. Percentages show the chance to hit the visible enemy. Warrior and Paladin build resources by attacking or defending. Other classes start with charges. Read the intent before every turn. Defend blocks the Bell Widow’s charged blow.
4. Take gold and tonics in cleared rooms. When wounded, drink the most recently packed tonic between fights or as a quick action before your main combat action. A quick action leaves the turn with you. Attacking, using a class ability or defending ends the turn. Pick **Complete and return** after defeating the boss. Taking the exit at the entrance ends a trip without a bounty.
5. Rest upstairs to restore HP and resources before your next contract. Reconnect and select the same character to resume after an interruption. Nothing advances while you are away.

At zero HP, roll death saves until three successes or failures. Rescue and Normal revival cost expedition spoils. **Hardcore death permanently archives the character.** The current solo release records XP and gold. Level advancement, party management and shops remain in development.

Browser buttons follow the terminal layout. Click a service to open it. Click another contract to select it, then click the selected contract to prepare. Use **Depart** or D to commit. Use native text selection and paste in fields. On the identity step choose **Review** after filling in the name and optional pronouns. Use Y to confirm, Esc to edit or X to cancel.

## Social tavern

Tab and Shift+Tab move between services, channels and adventurers. Press P to select a player, then Enter for Whisper, Inspect or Mute. A muted player remains available for Unmute after leaving. Public inspection shares character name, class and level.

Press / to write. On the tab strip use Left and Right, then Enter. While writing, Tab and Shift+Tab change channels, Up and Down switch whispers, and Left and Right edit the draft. Page Up and Page Down read history. Enter sends. Escape returns to the strip, then to play. A star marks unread messages. System is read-only. Chat closes with the character session.

The board, exploration and combat support a chat overlay. Realm and Whisper remain available away from home. Tavern delivery ends on departure. In combat press A to review your class ability or T for tonic use. Enter uses an available choice. Escape cancels. Numbered actions still work directly outside overlays. All expeditions are solo.

## Display and navigation

The native default follows your terminal background. Set `TERMYRA_THEME=termyra` for the full browser palette or `TERMYRA_THEME=monochrome` for color-free focus. NO_COLOR still takes precedence. Use `TERMYRA_BACKGROUND=light` for a light terminal, `TERMYRA_ASCII=1` for simple borders and `TERMYRA_COLOR=ansi`, `256` or `truecolor` to override detection.

Use Left and Right to change class, review and character sheet tabs. Up and Down select choices. Page Up and Page Down scroll longer details. Each sheet tab remembers its own position. On narrow screens, find level, experience and supplies on Overview. In combat, Up and Down preview actions and Enter uses the selection. Number keys still act directly. Preparing a contract opens a dialog over the board. Esc returns to the highlighted row. Only D departs.
