---
title: Configuration and email
slug: configuration
---

For a new server start with [installation](/termyra/self-hosting/). On an existing server preserve the database passwords and issuer pin. Editing a password in `.env` alone won’t change the password on the database.

## Apply a change

1. Back up the private files first. Edit one assignment in the installation’s root `.env`. Keep the same Docker context and project.
2. Check the public name and port together. Use [networking](/termyra/networking/) for remote players and [account email](#account-email) for registration.
3. Run `just setup` and stop if validation fails. Fix duplicate keys or missing credentials before continuing. Then run `just up` and verify with `just status`.
4. Test the affected task from a player’s network. A healthy mail process alone doesn’t show that a code arrived.

## Environment variables

`.env.example` lists Compose settings. Keep only one ignored root .env. Quote literal passwords containing URL punctuation or dollar signs with single quotes. Compose passes PGPASSWORD separately. Native tooling encodes credentials into the connection URL. Avoid printing resolved Compose configurations.

| Scope | Variables and defaults |
| --- | --- |
| Secrets | `POSTGRES_PASSWORD` and `ACCOUNTS_DB_PASSWORD` are generated once. Setup pins `INTERNAL_CA_SHA256`. Preserve the private .runtime directory and .env together. |
| Public address | `PUBLIC_ORIGIN` defaults to `https://localhost:8443` without a trailing slash. Match `HTTPS_PORT` (8443, use 443 for a default HTTPS origin). |
| Listener | `GATEWAY_BIND` defaults to `127.0.0.1`. `GATEWAY_HTTPS_PORT` defaults to `HTTPS_PORT`. `HTTP_PORT` defaults to 8088. Set `HTTP_PORT=off` to omit HTTP publication. |
| Issuer | `TLS_ISSUER` defaults to internal. |
| Title | `GAME_TITLE` is an optional runtime label served through `/api/v1/title` and used by the local CLI launcher. |
| Gateway | `GATEWAY_TRUSTED_PROXIES` defaults to empty and accepts up to 32 space-separated IPs or CIDRs with nonzero prefixes. Caddy alone resolves forwarded addresses from configured peers. See [one upstream](/termyra/networking/#one-upstream-behind-a-public-proxy). |
| Directory | The account database owns the permanent registry and process leases. `config/directory.json` supplies initial realms. |
| Registration | `REGISTRATION_MODE` defaults to open. invite requires an invitation. closed blocks creation only. |
| `SMTP_MODE=starttls` | `SMTP_HOST`, `SMTP_FROM`, `SMTP_USERNAME` and `SMTP_PASSWORD` required. `SMTP_PORT` defaults to 587. The default `SMTP_MODE=mailpit` uses mailpit:1025. |
| Loopback | `DB_PORT`, `MAIL_SMTP_PORT` and `MAIL_UI_PORT` default to 55432, 1025 and 8025 on loopback. `DB_PORT=off` keeps the database private to Docker. Mail ports apply only to Mailpit. |
| Internal | `SERVICE_TLS_DIR`, `SERVICE_DNS` and `INTERNAL_CA` select private service credentials. `PRIVATE_BRIDGE` enables private container listeners. `ACCOUNT_INTERNAL_URL` is HTTPS. `ACCOUNT_CONNECT` optionally resolves accounts to a native socket address while verifying its DNS name. |

Setup fills missing values in the current schema. A protected .env.backup-* is created before replacement. Restrict the project directory and backups to the operator, including Windows ACLs. Check mode reads only and rejects duplicates, unknown variables, invalid origins, conflicting ports and incomplete credentials. Setup checks for the project's data volume before generating credentials. Restore missing secrets from backup on an existing installation. Use one literal per line without interpolation. Credentials and their backups are ignored.

Use `just realm create west normal_v1`. New deployments receive a private .runtime/realms/west directory. Keep the ID, routing slug, versioned ruleset, slots, database ownership and endpoint consistent with the registry. Changes to an established binding require migration.

### Direct server and diagnostic settings

| Variable | Purpose and default |
| --- | --- |
| `LISTEN_ADDR` | **Optional.** Native realm IPv4 loopback address and nonzero port. Default value is 127.0.0.1:8080. |
| `SERVER_ADDR` | **Optional.** Diagnostic CLI IPv4 loopback address. Default value is 127.0.0.1:8080. |
| `ALLOWED_ORIGINS` | **Optional.** Exact HTTPS origins or comma-separated diagnostic HTTP origins on localhost or 127.0.0.1 with explicit non-default ports, no spaces. Default value is `http://localhost:5173,http://127.0.0.1:5173`. |
| `REALM_CONFIG` | **Optional.** Path to the server's realm JSON file. Default value is `config/realms/normal.json`. |
| `POSTGRES_PASSWORD` | **Required in Compose.** Bootstrap PostgreSQL credential. Setup generates the credential. |
| `DATABASE_URL` | **Required.** Realm PostgreSQL URL, with PGPASSWORD supplied separately in Compose. Use a dedicated database. |

> **Never commit credentials.** Verification rejects exported database targets. Service startup verifies the database hostname against `INTERNAL_CA`.

## Realm examples and rulesets

| File and persistent ID | Ruleset | Intended death behavior |
| --- | --- | --- |
| `normal.json` · `local-normal` | `normal_v1` | Recoverable death |
| `hardcore.json` · `local-hardcore` | `hardcore_v1` | Permanent death, memorial archival and slot release |

The server enforces the ruleset binding. Storage enforces permanent Hardcore death and timed deletion recovery. Both examples use the same four fields.

```json
{
  "realm": "local-normal",
  "title": "Development server",
  "ruleset": "normal_v1",
  "slots": 5
}
```

- `realm` accepts 1–48 lowercase ASCII letters, digits or hyphens. A new ID registers a separate realm.
- `title` accepts 1–48 printable ASCII characters without leading or trailing spaces.
- `ruleset` must match a supported version. Changing an existing binding requires explicit migration.
- `slots` accepts integers from 1 through 255. The server reads the title and slot count at startup. The realm binding persists its ID and ruleset. Slot limits apply when creating or restoring a character.

Every realm has its own Tin Bell. Remove any starting_location option before startup. Unknown fields fail validation. Native launchers select the corresponding file.

## Account email

### Choose who may register

| `REGISTRATION_MODE` | Who can create an account |
| --- | --- |
| `open` (default) | Anyone who can reach the server |
| `invite` | Players with an unused invitation |
| `closed` | Nobody. Existing sessions, verification, login and password recovery remain available. |

Apply the change before issuing invitations. With Accounts running, use `just account invite` in a private terminal with recording, redirection and CI capture off. The 48-hour secret appears once. Send it privately and keep only the ID for revocation, for example `just account revoke 42`.

Unused codes survive mode changes until expiration or revocation. Accounts stores a digest and redeems the code on successful registration. Players still need to verify their email. If registration succeeded but delivery failed, fix mail and request a verification resend.

### Deliver to real mailboxes

1. Set `SMTP_MODE=starttls`, the relay’s `SMTP_HOST`, `SMTP_PORT` (default 587) and an authorised `SMTP_FROM`.
2. Configure `SMTP_USERNAME` and `SMTP_PASSWORD` privately for Accounts. Keep them out of web and realm settings.
3. Apply the changes. Request a code with a test account, confirm delivery to the intended mailbox and use the newest code. Check spam filtering and relay acceptance if delivery fails.

### Delegate delivery locally

> **Anyone with access to Mailpit can read password resets and take over accounts.**

A trusted small community can use `SMTP_MODE=mailpit` with the loopback-only inbox. Tell members before they join. Restrict host access, verify identity independently and relay only that person's code over an authenticated private channel. This tests or delegates delivery and cannot demonstrate control of an external mailbox. Use authenticated STARTTLS when actual mailbox delivery or privacy from inbox operators matters. Never publish Mailpit.

Open [Mailpit](http://127.0.0.1:8025/) to inspect synthetic messages during manual development. Use disposable addresses only. The inbox is local and unauthenticated. Automated tests use a separate inbox.

### Direct launches

The accounts service reads `SMTP_MODE`, `SMTP_FROM`, `SMTP_HOST` and `SMTP_PORT` from the environment. For a directly launched Accounts service, `SMTP_MODE=local` requires an IPv4 loopback host without credentials. Relay mode (starttls) requires `SMTP_USERNAME` and `SMTP_PASSWORD` from external secret configuration. Keep them out of realm and web environments. The native launcher uses loopback for Mailpit or the configured authenticated relay.

## Consumption and precedence

Setup validates the root settings and preserves original credentials. Compose derives application URLs and mounts only service-specific leaf material. Per-realm credentials in .runtime are used by both native and container launchers. Rebuild images after code changes and run up to apply configuration changes. See [operations](/termyra/self-hosting/).

## Public support contact

Set `SUPPORT_CONTACT` in `.env` to an optional public help address for realm enforcement notices. Use up to 120 printable ASCII characters without a dollar sign. Leave it empty to omit contact information. Apply through the usual realm deployment workflow. Never include private credentials.
