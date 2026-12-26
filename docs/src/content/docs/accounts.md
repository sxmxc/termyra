---
title: Accounts and realms
sidebar:
  order: 2
---

A server has one account directory. Your login works across its realms, but your characters, company, possessions and progress stay in the realm where you created them.

## Account and realm access

1. Choose **Create account** (<kbd>C</kbd>). Give a unique username, an email you can access and a 15–128 character password. Move through fields with <kbd>Enter</kbd> in the terminal or <kbd>Tab</kbd> in the browser.
2. On invite-only servers enter the administrator’s one-use invitation. Closed servers still accept existing logins.
3. Get the newest code from your inbox or the operator’s private mail delivery. Re-enter the password and verify within 30 minutes. If interrupted, return through **Log in → Verify email**. Request a replacement there if needed.

### Sign in or recover access

| Task | Where to start |
| --- | --- |
| Sign in | **Log in** (<kbd>L</kbd>) with a username or email |
| Request a reset | **Forgot password** |
| Resume a reset | **Reset password** with the newest code within 15 minutes |

A reset signs you out on all devices.

### Choose a realm

Use arrows to inspect realms, then <kbd>Enter</kbd> or **Join**. <kbd>Escape</kbd> returns from a realm. Refresh with **Refresh** or <kbd>R</kbd>.

The Version column shows each realm’s advertised server version. On narrow screens look in the selected realm’s details. A dash means the version is unavailable. The footer shows your client version and, after joining, the connected server version when the controls leave room. Use `/version` for build and protocol details.

[![Ashenfall selected above Blackmarsh with Normal rules on the right](/termyra/screens/realms.webp)](/termyra/screens/realms.webp)

*Read the recovery rule before joining. Realm names vary by server.*

### Return to your game

After a disconnect, **Last seen** shows the last report from the directory. Press <kbd>R</kbd> to refresh. Sign in again if prompted, join the same realm and select your character with <kbd>Enter</kbd>. Your adventure waits even without Remember me.

If you lost the reply to a command, it may already have taken effect. Check the restored room, turn or conversation before trying again. Use `look` and `objective` in the field or check the [Journal](/termyra/interface/conversations/) back at the inn.

If a character seems to be missing, check the server address and realm first. Then [check the next roster page and the archives](/termyra/playing/characters/#return-to-a-character).

### Leave or sign out

| Goal | Action |
| --- | --- |
| Resume later | In the native client open Account from realm selection or press <kbd>Esc</kbd> in play, then <kbd>Q</kbd> for Quit game. <kbd>Ctrl+C</kbd> also keeps a remembered login. In a browser close the tab. |
| Forget this login | **Log out** ends this session. Use <kbd>L</kbd> in the directory. |
| Revoke other sessions too | Choose **Log out everywhere**. |

Your saved adventure waits for you. On a shared device sign out before leaving.

## Remember me

Remembering is off by default and lasts at most 30 days. Press <kbd>Tab</kbd> to reach Remember me and press <kbd>Space</kbd>. Native uses Windows Credential Manager or Linux Secret Service.

:::caution[Local login file]
On headless Linux or SSH, choose Save locally only on a trusted account. The token is **unencrypted**. Anyone who reads it could sign in. <kbd>Esc</kbd> cancels.
:::

Sign out with <kbd>L</kbd> in the realm directory to forget this login.

### Native storage options

Set `TERMYRA_CREDENTIAL_STORE` in your shell before launching. Choose a storage mode.

| Mode | Where the login is kept |
| --- | --- |
| `auto` | Prefers a system login, then a previously approved Linux file. Offers file storage if system storage is unavailable. |
| `system` | Platform store only |
| `file` | Linux files only, with confirmation |
| `disabled` | Skips saved logins |

If locked, unlock the system store and restart to restore that login. Changing stores does not transfer tokens. Sign out everywhere to revoke other logins.

Files live in `$XDG_STATE_HOME/termyra/credentials/` (default `~/.local/state/termyra/credentials/`). Termyra directories use 0700 and files use 0600. Each HTTPS origin has its own token. A connection or certificate failure leaves a saved login intact. A rejected refresh clears it. If saving fails, check the warning before exiting and sign in again if necessary.

## Connecting to a server

The native client starts at [Official Termyra](https://termyra.voidmoose.net). Each installation has its own accounts. Browsers always use the hosting site.

1. Before login press <kbd>S</kbd>, even offline. Use arrows and <kbd>Enter</kbd> to select and remember a server.
2. To add a server press <kbd>A</kbd>. Use <kbd>Enter</kbd> to move through name, HTTPS origin and optional CA path, then save and connect. <kbd>Esc</kbd> cancels.
3. **Check the actual address and trust label before typing secrets.** Anyone can choose a similar name.

Use <kbd>E</kbd> to edit a profile or <kbd>D</kbd> then <kbd>Y</kbd> to remove it. Sign out before removal. Removing the profile leaves vault entries in place. You can also revoke all sessions through Account.

### Command line and private certificates

`termyra --server https://game.example.org` overrides `ACCOUNT_ORIGIN`, which overrides the saved preference. Add `--save-server` to remember it.

1. For private TLS ask the administrator for the public root from `just ca`. Compare the output of `openssl x509 -in root.crt -noout -fingerprint -sha256` with the fingerprint supplied over a separate trusted channel.
2. Use `termyra --server https://game.lan:9443 --ca root.crt --save-server` or set `ACCOUNT_CA` with `ACCOUNT_ORIGIN`. Keep the file available.
3. If verification fails, check the name, clock and certificate with the operator. Never bypass verification.

Names, origins and CA paths live in `termyra/connection.json` under `APPDATA` or `XDG_CONFIG_HOME` (default `~/.config`). Remembered logins are separate for each normalized origin and custom CA file digest. After changing a CA, sign in again.

If a realm reports incompatibility, check `termyra --version` and use the client release recommended by that installation, or reload its browser client.

## Check versions

Use `/version` in the tavern, exploration or combat to see the client build and available realm, accounts, gameplay and content versions. <kbd>V</kbd> works at the title and in the tavern or combat outside text entry. <kbd>Esc</kbd> closes the popup without spending an action. Unknown means the information is unavailable. If asked to update, refresh the browser or install the newer native client.

[Create your first character](/termyra/playing/characters/) or [follow the walkthrough](/termyra/first-adventure/).
