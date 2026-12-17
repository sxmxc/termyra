# Playing on either client

## Account and realm access

Choose **Create account** and use a unique username, synthetic email and a 15–128 character password. Use Enter in the terminal or Tab in the browser. Copy the latest code from [Mailpit](http://127.0.0.1:8025/), re-enter the password and verify within 30 minutes. Resume under **Log in → Verify email**. Resend from verification. Set GAME_TITLE in .env and recreate accounts to change the browser title. GAME_ABBR optionally overrides initials with one to six ASCII letters or digits. The native client reads these settings from its environment. Use L for login, C for registration and Q to quit native. See [display and keyboard options](../docs/engineering/interface.md).

Choose **Log in** with a username or email. Use **Forgot password** to request a reset or resume with **Reset password**. Use the newest code within 15 minutes. Reset signs out all devices.

Remembering is off by default. Tab to Remember me and use Space. Native storage uses Windows Credential Manager or the Linux Secret Service with an unlocked collection. If unavailable use ordinary login. Remembering lasts at most 30 days.

Use arrows to inspect realms, then Enter or **Join realm**. Escape returns from a realm. Refresh with **Refresh realms** or native R. Use **Account** to sign out here or everywhere. Ctrl+C exits the terminal. See the [interface guide](../docs/engineering/interface.md) for terminal color, background and ASCII overrides.


Both clients register, verify email, recover passwords, sign in, optionally remember a session, switch authorized realms and sign out. Authorized entry opens the active roster. Choose Q for Quick creation or C for Custom. Pick race and class, then review the recommended build or edit it. Use Tab to move through identity fields and actions. Suggestions do not reserve names. At review, Y saves, Esc edits and X cancels. Use Page Up and Page Down for long character details. If a connection drops during confirmation, rejoin the realm and check the roster. Unconfirmed drafts end on disconnect.

Use A to switch between active and archived characters, R to refresh, N for the next page, F to return to the first and Esc to return to realms. Enter selects an active character and I inspects without taking control. Open M to manage the highlighted character. Choose D to delete, T to retire or U to restore a recoverable archive. Review the consequences before confirming. See [content authoring](../content/README.md) for current mechanics, pending effects and validation.

## First expedition

Choose a Normal realm for a recoverable first trip.

**Corrective checkpoint with play v5** — Enter selects a character. At home press B to browse contracts. Use Up and Down or click a row to inspect it. Choose a Low threat contract, press Enter to prepare, then D to depart. Esc cancels preparation or returns from the board. R reviews rest and a second R confirms it. C opens the sheet and I opens inventory at home. Esc at the root opens a menu. L releases control and saves your place. These changes are pending visual approval and have not been deployed to the existing installation.

**Existing installation with play v4** — Highlight any active character and press Enter. The first visit opens that realm’s tavern. In play, **I** opens your sheet and **Esc** closes it. From the main scene Esc releases control and leaves your progress saved.

1. Pick **1** on the board for the lowest threat. The board lists size and completion gold. Each contract leads to its own Bell crypt.
2. Pick **1** at the entrance to reach a guard. Use the numbers beside actions or click in the browser. Choices change as you move. Visit unexplored exits and backtrack through visited ones.
3. Attack is free. Percentages show the chance to hit the visible enemy. Warrior and Paladin build resources by attacking or defending. Other classes start with charges. Read the intent before every turn. Defend blocks the Bell Widow’s charged blow.
4. Take gold and tonics in cleared rooms. When wounded, drink the most recently packed tonic between fights or as a quick action before your main combat action. A quick action leaves the turn with you. Attacking, using a class ability or defending ends the turn. Pick **Complete and return** after defeating the boss. Taking the exit at the entrance ends a trip without a bounty.
5. Rest upstairs to restore HP and resources before your next contract. Reconnect and select the same character to resume after an interruption. Nothing advances while you are away.

At zero HP, roll death saves until three successes or failures. Rescue and Normal revival cost expedition spoils. **Hardcore death permanently archives the character.** The current solo release records XP and gold. Level advancement, party management and shops remain in development.
