---
title: Accounts and realms
sidebar:
  order: 2
---

A server has one account directory. Your login works across its realms, but your characters, company, possessions and progress stay in the realm where you created them.

## Account and realm access

1. Choose **Create account** (**C**). Give a unique username, an email you can access and a 15–128 character password. Move through fields with **Enter** in the terminal or **Tab** in the browser.
2. On invite-only servers enter the administrator’s one-use invitation. Closed servers still accept existing logins.
3. Get the newest code from your inbox or the operator’s private mail delivery. Re-enter the password and verify within 30 minutes. If interrupted, return through **Log in → Verify email**. Request a replacement there if needed.

### Sign in or recover access

Choose **Log in** (**L**) with a username or email. **Forgot password** requests a reset. **Reset password** resumes one. Use the newest code within 15 minutes. A reset signs you out on all devices.

### Choose a realm

Use arrows to inspect realms, then Enter or **Join**. Escape returns from a realm. Refresh with **Refresh** or R. The Version column shows each realm’s advertised server version. On narrow screens look in the selected realm’s details. A dash means the version is unavailable. The footer shows your client version and, after joining, the connected server version when the controls leave room. Use `/version` for build and protocol details.

[![Ashenfall selected above Blackmarsh with Normal rules on the right](/termyra/screens/realms.webp)](/termyra/screens/realms.webp)

*Read the recovery rule before joining. Realm names vary by server.*

### Leave or sign out

| Goal | Action |
| --- | --- |
| Resume later | In the native client open Account from realm selection or press Esc in play, then **Q** for Quit game. Ctrl+C also keeps a remembered login. In a browser close the tab. |
| Forget this login | **Log out** ends this session. Use **L** in the directory. |
| Revoke other sessions too | Choose **Log out everywhere**. |

Your saved adventure waits for you. On a shared device sign out before leaving.

## Remember me

Remembering is off by default and lasts at most 30 days. Tab to Remember me and press Space. Native uses Windows Credential Manager or Linux Secret Service. On headless Linux or SSH, choose Save locally only on a trusted account. The token is **unencrypted**. Anyone who reads it could sign in. Esc cancels. Sign out with L in the realm directory to forget this login.

### Native storage options

Set `TERMYRA_CREDENTIAL_STORE` in your shell before launching. `auto` prefers a system login, then a previously approved Linux file. It offers file storage if system storage is unavailable. `system` uses only the platform store, `file` uses only Linux files with confirmation, and `disabled` skips saved logins. If locked, unlock the system store and restart to restore that login. Changing stores does not transfer tokens. Sign out everywhere to revoke other logins.

Files live in `$XDG_STATE_HOME/termyra/credentials/` (default `~/.local/state/termyra/credentials/`). Termyra directories use 0700 and files use 0600. Each HTTPS origin has its own token. A connection or certificate failure leaves a saved login intact. A rejected refresh clears it. If saving fails, check the warning before exiting and sign in again if necessary.

## Connecting to a server

The native client starts at [Official Termyra](https://termyra.voidmoose.net). Each installation has its own accounts. Browsers always use the hosting site.

1. Before login press **S**, even offline. Use arrows and **Enter** to select and remember a server.
2. To add a server press **A**. Use **Enter** to move through name, HTTPS origin and optional CA path, then save and connect. **Esc** cancels.
3. **Check the actual address and trust label before typing secrets.** Anyone can choose a similar name.

Use **E** to edit a profile or **D** then **Y** to remove it. Sign out before removal. Removing the profile leaves vault entries in place. You can also revoke all sessions through Account.

### Command line and private certificates

`termyra --server https://game.example.org` overrides `ACCOUNT_ORIGIN`, which overrides the saved preference. Add `--save-server` to remember it.

1. For private TLS ask the administrator for the public root from `just ca`. Compare the output of `openssl x509 -in root.crt -noout -fingerprint -sha256` with the fingerprint supplied over a separate trusted channel.
2. Use `termyra --server https://game.lan:9443 --ca root.crt --save-server` or set `ACCOUNT_CA` with `ACCOUNT_ORIGIN`. Keep the file available.
3. If verification fails, check the name, clock and certificate with the operator. Never bypass verification.

Names, origins and CA paths live in `termyra/connection.json` under `APPDATA` or `XDG_CONFIG_HOME` (default `~/.config`). Remembered logins are separate for each normalized origin and custom CA file digest. After changing a CA, sign in again.

If a realm reports incompatibility, check `termyra --version` and use the client release recommended by that installation, or reload its browser client.

## Check versions

Use `/version` in the tavern, exploration or combat to see the client build and available realm, accounts, gameplay and content versions. **V** works at the title and in the tavern or combat outside text entry. **Esc** closes the popup without spending an action. Unknown means the information is unavailable. If asked to update, refresh the browser or install the newer native client.

[Create your first character](/termyra/playing/characters/) or [follow the walkthrough](/termyra/first-adventure/).
