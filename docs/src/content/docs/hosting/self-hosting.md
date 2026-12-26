---
title: Install a server
slug: self-hosting
---

For a published server package, follow the archive instructions below. From a source checkout skip to [Secure local stack](#secure-local-stack). If this host already runs Termyra, follow [Updates](/termyra/updates/) instead. A fresh setup in a second directory can still select the existing Docker project.

## Self-hosting archive

### Prerequisites

- Linux on amd64 or arm64
- just, Node 24+, OpenSSL 3, GNU tar and sha256sum
- Docker Engine with Compose supporting `!reset` and platform inspection
- Access to pull images from GHCR and Docker Hub

### Verify and extract the archive

1. Choose a private directory and check whether the Docker context already has a project named `termyra`. For a second installation set a unique shell `COMPOSE_PROJECT_NAME` consistently and choose separate ports.
2. Download the matching `termyra-server-<revision>-<hash>.tar.gz` and `.sha256` from [GitHub Releases](https://github.com/sxmxc/termyra/releases) when published. Verify the owner, revision and versions. Obtain the checksum through a trusted channel. It detects corruption.

> **Stop on any error.** Only copy the example for a new installation.

Start in the private download directory. Check that no file, directory or symlink named `termyra-server` is there. Replace the example filename with the downloaded name.

```sh
archive=termyra-server-REVISION-HASH.tar.gz
test ! -e termyra-server && test ! -L termyra-server &&
sha256sum -c "$archive.sha256" &&
(umask 022 && tar -xzf "$archive") &&
cd termyra-server &&
test ! -e .env && test ! -L .env &&
(umask 077 && cp .env.example .env) &&
vi .env
```

Keep the parent directory private. The container needs to read the packaged PostgreSQL access rules. The separate copy step restricts .env to its owner.

### Configure and start

Choose how players will connect and how they’ll receive verification codes before starting. Use [networking](/termyra/networking/) and [configuration](/termyra/configuration/) to check the settings.

| Connection | Configuration |
| --- | --- |
| Loopback | Local defaults |
| Private HTTPS | LAN example in `.env.example` |
| Direct Caddy ACME | Public domain example |
| Existing public proxy | [Trusted upstream settings](/termyra/networking/#one-upstream-behind-a-public-proxy) |

Set `DB_PORT=off` when native database access is unnecessary. The application images in `release.json` are pinned by digest. They carry migrations, current content, services and browser assets. No source checkout, host compiler or official account is needed.

```sh
just setup &&
just up &&
just status &&
just realm list
```

> **Internal TLS.** Run `just ca` and verify the public root fingerprint independently before distributing it.

### Admit the first players

Set the [registration policy and mail delivery](/termyra/configuration/#account-email) before sharing the URL. Apply changes with `just setup` then `just up`. Use the [administration guide](/termyra/commands/) to invite players, add a realm or investigate an unavailable service.

## Secure local stack

Install just, Node 24+, OpenSSL 3 and Docker Compose with Linux containers and `!reset` support. Configure `.env` or use local defaults.

1. Run `just setup` to prepare the installation.
2. Run `just up` to start services.
3. Check `just status` and `just realm list` before connecting.

In a source checkout, setup preserves existing secrets and identities and uses the installed application images for migrations, building missing backend images as needed. Each service applies any remaining migrations before serving. Container builds supply Rust and WASM tooling.

For direct access leave GATEWAY_TRUSTED_PROXIES empty. For private HTTPS trust the verified public root from `just ca`. For public ACME use a reachable domain, the contact email in TLS_ISSUER and suitable ports. SMTP_MODE defaults to Mailpit. For authenticated delivery set SMTP_MODE=starttls and the [relay settings](/termyra/configuration/#account-email). DB_PORT=off disables loopback database publication independently of mail.

For compatible source updates run `just build` before setup when installed images contain older code or migrators. After settings changes use `just setup` and `just up`. Keep the same Docker context and project. Startup reconciles published ports, Gateway, Accounts, web and every managed realm. `just restart` keeps current settings and images. `just down` preserves volumes. Inspect `just logs` and `just status` even with invalid pending configuration. For coordinated updates use the [upgrade sequence](/termyra/updates/).

## Termyra installation identity

Compose defaults to `termyra` regardless of checkout name. Explicit COMPOSE_PROJECT_NAME overrides still apply. Default volumes are `termyra_data` and `termyra_ca`. Generated projects use `termyra-r-<slug>`. Fresh PostgreSQL roles and databases use `termyra_accounts` and `termyra_<slug>` with dashes normalized to underscores. Preserve .env, .runtime, both trust domains and backups together.

For incompatible development schemas see [fresh initialization](/termyra/updates/#fresh-initialization-for-incompatible-development-builds). Restore backups only with matching software, identifiers and trust material.

## After startup

Give staff the [in-game moderation and administration guide](/termyra/moderation/). They can review reports without shell access.

Check the public HTTPS address from a player’s network. Verify a test account can receive mail and join each enabled realm. For local defaults, open [the game](https://localhost:8443/) and the loopback [Mailpit inbox](http://127.0.0.1:8025/). Never expose that inbox to players.

- [Set registration and email delivery](/termyra/configuration/#account-email)
- <span id="one-upstream-behind-a-public-proxy"></span>[Route remote connections](/termyra/networking/)
- <span id="troubleshooting"></span>[Manage services and troubleshoot startup](/termyra/commands/)
- <span id="database-migrations"></span>[Back up the installation](/termyra/backups/) before [updating](/termyra/updates/).
- <span id="packaged-upgrades"></span>Check [archive upgrade steps](/termyra/updates/#packaged-upgrades) and <span id="independent-updates"></span>[which applications can update independently](/termyra/updates/#independent-updates).
- <span id="fresh-initialization-for-incompatible-development-builds"></span>Read about data loss before resetting an [incompatible development build](/termyra/updates/#fresh-initialization-for-incompatible-development-builds).
