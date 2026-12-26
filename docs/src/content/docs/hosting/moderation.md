---
title: Moderators and administrators
slug: moderation
---

Sign in normally, enter the realm where you have a role and select a character. From play, press **Esc** to back out of any active panels and open the game menu. Look for **M** (Moderation). Administrators also see **A** (Administration). You can do this work in either client without access to the server host.

If those entries are missing, check the account and realm with the operator. Only someone with installation access can [grant, inspect or revoke staff roles](/termyra/commands/#realm-staff-and-maintenance).

## Review a report privately

1. Press **M**, choose **reports** with the arrow keys and press **Enter**. You can also type `/reports` in chat. Staff results appear in a private panel.
2. Note the report number. Press **Esc** to return, choose **report** and enter the number. For example, `/report 42` opens report 42.
3. Check who was reported and which evidence the realm verified. A written accusation may be all that remains if a message expired. Keep the evidence and the reporter’s details private.
4. Choose an action if warranted. Review the target, duration and reason before confirming with **Enter**. **Esc** backs out of confirmation. Check the result before closing the report.
5. Resolve or dismiss the report with a reason. You can review recent actions with `/history` and active restrictions with `/restrictions`.

## Choose a response

A restriction follows the account across characters in this realm. Use a report number with **#**, a username with **@** or a quoted character name. You can also press **M** on a selected player or a highlighted message to start with that person.

| Purpose | Example in chat |
| --- | --- |
| Warn the player | `/warn @alice Respect other players` |
| Stop messages temporarily | `/silence #42 24h Repeated spam` |
| Deny access to this realm | `/ban @alice 7d Repeated harassment` |
| Lift a restriction | `/unsilence @alice Appeal accepted` or `/unban @alice Appeal accepted` |
| Close the report | `/resolve 42 Warning issued` or `/dismiss 42 Insufficient evidence` |

Use a duration such as `30m`, `24h` or `7d`. An `indefinite` restriction needs manual removal. Moderators cannot sanction staff. An elevated administrator can sanction a moderator. Refer concerns about administrators to the installation operator. See [evidence retention](/termyra/commands/#data-retention).

## Administrator access and maintenance

1. Open **A** and choose **admin login**, or type `/admin login`. Enter the separate administrator credential **only in the dedicated prompt**. Keep it out of chat and command arguments.
2. Use `/admin status` to check connections, capacity and maintenance. Send a notice with `/announce Maintenance in 15 minutes`.
3. To schedule a graceful stop, use `/shutdown 15m Scheduled maintenance`. The realm closes admission and sends countdown notices. Use `/shutdown cancel` before the deadline to cancel. An independent drain stays in effect.
4. Arrange for an operator to [restart the realm](/termyra/commands/#operate-a-live-realm) after the stop. Players can resume from committed state.
5. Use `/admin logout` when finished. Elevation also ends on disconnect, loss of authorization or 15 minutes without administrative activity. Ordinary play does not extend it.

Use `/drain` to close admission without a countdown and `/enable` to reopen it. The installation directory can still prevent entry. To disconnect someone once, use `/kick @alice REASON`. This alone does not ban the account.
