---
title: Install a server
slug: self-hosting
---

For a source checkout start at [Secure local stack](#secure-local-stack). For a packaged installation verify the archive below. Both use [the same settings](/termyra/configuration/). Back up the installation before changing versions.

## Self-hosting archive

After publication, download the matching `termyra-server-<revision>-<hash>.tar.gz` and `.sha256` from [GitHub Releases](https://github.com/sxmxc/termyra/releases). Check the release owner, revision and version combination. The checksum detects corruption. Obtain it through a trusted channel. Linux amd64 and arm64 require just, Node 24+, OpenSSL 3, GNU tar, sha256sum and Docker Engine with Compose supporting !reset and platform inspection. Allow anonymous pulls from GHCR and Docker Hub. Use a private directory and a dedicated Docker project. Check for an existing project named termyra first. Set a unique shell COMPOSE_PROJECT_NAME consistently for a second installation.

Replace the example filename with the downloaded name.

```sh
umask 077
archive=termyra-server-REVISION-HASH.tar.gz
sha256sum -c "$archive.sha256" &&
tar -xzf "$archive"
cd termyra-server
cp .env.example .env
vi .env
just setup
just up
just status
just realm list
```

Use the local defaults for loopback, the LAN example in .env.example for private HTTPS, the public domain example for direct Caddy ACME, or [trusted upstream settings](/termyra/networking/#one-upstream-behind-a-public-proxy). Set DB_PORT=off when native database access is unnecessary. The application images in release.json are pinned by digest. They carry migrations, current content, services and browser assets. No source checkout, host compiler or official account is needed. For internal TLS run `just ca` and verify the public root fingerprint independently before distributing it.

Set REGISTRATION_MODE to open, invite or closed. Apply edits with `just setup` and `just up`. Run `just account invite` and send the one-use code privately. Use `just account revoke 42` with its numeric ID. See [private email and recovery](/termyra/configuration/#account-email). Add a realm with `just realm create west normal_v1`. Use `just pki status`, `just logs accounts` and `just realm status west` for maintenance.

## Secure local stack

Install just, Node 24+, OpenSSL 3 and Docker Compose with Linux containers and `!reset` support. Configure `.env` or use local defaults. Run `just setup`, `just up`, then `just status`. In a source checkout, setup preserves existing secrets and identities and uses the installed application images for migrations, building missing backend images as needed. Each service applies any remaining migrations before serving. Container builds supply Rust and WASM tooling.

For direct access leave EDGE_TRUSTED_PROXIES empty. For private HTTPS trust the verified public root from `just ca`. For public ACME use a reachable domain, the contact email in TLS_ISSUER and suitable ports. SMTP_MODE defaults to Mailpit. For authenticated delivery set SMTP_MODE=starttls and the [relay settings](/termyra/configuration/#account-email). DB_PORT=off disables loopback database publication independently of mail.

For compatible source updates run `just build` before setup when installed images contain older code or migrators. After settings changes use `just setup` and `just up`. Keep the same Docker context and project. Startup reconciles published ports, Caddy, Accounts, web and every managed realm. `just restart` keeps current settings and images. `just down` preserves volumes. Inspect `just logs` and `just status` even with invalid pending configuration. For coordinated updates use the [upgrade sequence](/termyra/updates/).

## Termyra installation identity

Compose defaults to `termyra` regardless of checkout name. Explicit COMPOSE_PROJECT_NAME overrides still apply. Default volumes are `termyra_data` and `termyra_ca`. Generated projects use `termyra-r-<slug>`. Fresh PostgreSQL roles and databases use `termyra_accounts` and `termyra_<slug>` with dashes normalized to underscores. Preserve .env, .runtime, both trust domains and backups together.

For incompatible development schemas see [fresh initialization](/termyra/updates/#fresh-initialization-for-incompatible-development-builds). Restore backups only with matching software, identifiers and trust material.


## After startup

Check the public HTTPS address from a player’s network. Verify a test account can receive mail and join each enabled realm. For local defaults, open [the game](https://localhost:8443/) and the loopback [Mailpit inbox](http://127.0.0.1:8025/). Never expose that inbox to players.

- [Set registration and email delivery](/termyra/configuration/#account-email)
- <span id="one-upstream-behind-a-public-proxy"></span>[Route remote connections](/termyra/networking/)
- <span id="troubleshooting"></span>[Manage services and troubleshoot startup](/termyra/commands/)
- <span id="database-migrations"></span>[Back up the installation](/termyra/backups/) before [updating](/termyra/updates/).
- <span id="packaged-upgrades"></span>Check [archive upgrade steps](/termyra/updates/#packaged-upgrades) and <span id="independent-updates"></span>[which applications can update independently](/termyra/updates/#independent-updates).
- <span id="fresh-initialization-for-incompatible-development-builds"></span>Read about data loss before resetting an [incompatible development build](/termyra/updates/#fresh-initialization-for-incompatible-development-builds).
