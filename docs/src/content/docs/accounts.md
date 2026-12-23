---
title: Accounts and realms
sidebar:
  order: 2
---

A server has one account directory. Your login works across its realms, but your characters, company, possessions and progress stay in the realm where you created them.

## Account and realm access

Choose **Create account** and use a unique username, email you can access and a 15–128 character password. Use Enter in the terminal or Tab in the browser. On invite-only servers, enter the administrator’s one-use invitation as well. Closed servers allow existing users to log in. Copy the latest verification code from your inbox (or ask the operator for private mail delivery), re-enter the password and verify within 30 minutes. Resume under **Log in → Verify email**. Resend from verification.

Use the arrow keys and **Enter** or press **L** to log in, **C** to register or **P** for Settings. The native client also offers **Q** to quit. See [display and navigation](/termyra/interface/).

Choose **Log in** with a username or email. Use **Forgot password** to request a reset or resume with **Reset password**. Use the newest code within 15 minutes. Reset signs out all devices.

Use arrows to inspect realms, then Enter or **Join**. Escape returns from a realm. Refresh with **Refresh** or R. The Version column shows each realm’s advertised server version. On narrow screens look in the selected realm’s details. A dash means the version is unavailable. The footer shows your client version and, after joining, the connected server version when the controls leave room. Use `/version` for build and protocol details.

[![Ashenfall selected above Blackmarsh with Normal rules on the right](/termyra/screens/realms.webp)](/termyra/screens/realms.webp)

*Read the recovery rule before joining. Realm names vary by server.*

In the native client open **Account** from realm selection or press **Esc** in play, then press **Q** for **Quit game**. This disconnects you and keeps your saved adventure and any remembered login. Ctrl+C also keeps the remembered login. **Log out** ends this session and forgets its login. **Log out everywhere** revokes your other sessions too. In the browser close the tab to leave without signing out.

## Remember me

Remembering is off by default and lasts at most 30 days. Tab to Remember me and press Space. Native uses Windows Credential Manager or Linux Secret Service. On headless Linux or SSH, choose Save locally only on a trusted account. The token is **unencrypted**. Anyone who reads it could sign in. Esc cancels. Sign out with L in the realm directory to forget this login.

Set `TERMYRA_CREDENTIAL_STORE` in your shell before launching. `auto` prefers a system login, then a previously approved Linux file. It offers file storage if system storage is unavailable. `system` uses only the platform store, `file` uses only Linux files with confirmation, and `disabled` skips saved logins. If locked, unlock the system store and restart to restore that login. Changing stores does not transfer tokens. Sign out everywhere to revoke other logins.

Files live in `$XDG_STATE_HOME/termyra/credentials/` (default `~/.local/state/termyra/credentials/`). Termyra directories use 0700 and files use 0600. Each HTTPS origin has its own token. A connection or certificate failure leaves a saved login intact. A rejected refresh clears it. If saving fails, check the warning before exiting and sign in again if necessary.

## Connecting to a server

The initial address is [Official Termyra](https://termyra.voidmoose.net). A server is an installation with its own accounts. Realms are separate worlds inside that server. Press **S** before login, even offline. Use arrows and Enter to select and remember a server. **A** adds, **E** edits, **D** then **Y** removes and **Esc** cancels. Enter moves through name, HTTPS origin and optional CA path, then saves and connects. Check the actual address and trust label before typing secrets. Anyone can choose a similar name. Browsers always use the hosting site.

`termyra --server https://game.example.org` overrides ACCOUNT_ORIGIN, which overrides the saved preference. Add `--save-server` to remember it. For private TLS, ask the administrator for the public root from `just ca`. Compare `openssl x509 -in root.crt -noout -fingerprint -sha256` over a separate trusted channel. Use `termyra --server https://game.lan:9443 --ca root.crt --save-server` or set ACCOUNT_CA with ACCOUNT_ORIGIN. Keep this file available. If verification fails, check the name, clock and certificate with the operator. Never bypass verification.

Names, origins and CA paths live in termyra/connection.json under APPDATA or XDG_CONFIG_HOME (default ~/.config). Remembered logins are separate for each normalized origin and custom CA file digest. After changing a CA, sign in again. Removing a profile leaves vault entries in place. Sign out before removal or revoke all sessions through Account. If a realm reports incompatibility, check `termyra --version` and use the client release recommended by that installation, or reload its browser client.

Use `/version` in the tavern, exploration or combat to see the client build and available realm, accounts, gameplay and content versions. **V** works at the title and in the tavern or combat outside text entry. **Esc** closes the popup without spending an action. Unknown means the information is unavailable. If asked to update, refresh the browser or install the newer native client.

[Create your first character](/termyra/playing/characters/) or [follow the walkthrough](/termyra/first-adventure/).
