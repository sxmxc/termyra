# Configuration

### Environment variables

[.env.example](../.env.example) lists Compose settings. Keep only one ignored root .env. Quote literal passwords containing URL punctuation or dollar signs with single quotes. Compose passes PGPASSWORD separately. Native tooling encodes credentials into the connection URL. Avoid printing resolved Compose configurations.

| Scope | Variables and defaults |
| --- | --- |
| Secrets | POSTGRES_PASSWORD for bootstrap. ACCOUNTS_DB_PASSWORD, NORMAL_DB_PASSWORD and HARDCORE_DB_PASSWORD for the respective roles. NORMAL_SERVICE_KEY and HARDCORE_SERVICE_KEY are distinct 64-hex credentials shared only with accounts. All six required after setup. |
| Public | PUBLIC_ORIGIN defaults to https://localhost:8443 without a trailing slash. Match HTTPS_PORT (8443, use 443 for a default HTTPS origin). HTTP_PORT defaults to 8088. EDGE_BIND defaults to 127.0.0.1. TLS_ISSUER defaults to internal. GAME_TITLE is an optional runtime label served through /api/v1/title and used by the local CLI launcher. |
| Directory | [directory.json](../config/directory.json) maps up to nine service slugs to names and paths. Each matching realm file owns identity, ruleset and slots. NORMAL_PUBLIC_URL and HARDCORE_PUBLIC_URL optionally override derived WSS URLs. Compose Caddy derives its CSP from these URLs. Native Caddy needs the corresponding space-separated WSS origins in REALM_CONNECT_SOURCES. Configure the external edge to strip credentials and enforce the browser origin. |
| Base mail | SMTP_HOST, SMTP_FROM, SMTP_USERNAME and SMTP_PASSWORD required. SMTP_PORT defaults to 587. The development overlay uses mailpit:1025 instead. |
| Development | DB_PORT, MAIL_SMTP_PORT and MAIL_UI_PORT default to 55432, 1025 and 8025 on loopback. Automated checks select disposable ports. |
| Internal | Compose sets PRIVATE_BRIDGE=1 for private application listeners. Native ACCOUNT_LISTEN, NORMAL_LISTEN and HARDCORE_LISTEN default to IPv4 loopback ports 8090, 8080 and 8081. WEB_UPSTREAM defaults to 127.0.0.1:8091. Caddy ACCOUNT_UPSTREAM, NORMAL_UPSTREAM and HARDCORE_UPSTREAM default to those addresses. Set ACCOUNT_INTERNAL_URL for realms and each service prefix plus _INTERNAL_URL for accounts. Cross-host services require HTTPS. BROWSER_ORIGIN defaults to PUBLIC_ORIGIN. |

Setup reconciles missing settings, renames PUBLIC_HOST, PUBLIC_BIND and VITE_GAME_TITLE, and removes recognized Compose selectors and redundant CSP lists. A protected .env.backup-* is created before replacement. Restrict the project directory and backups to the operator, including Windows ACLs. Check mode reads only and rejects duplicates, unknown variables, invalid origins, conflicting ports and incomplete credentials. Setup checks for the project's data volume before generating credentials. Restore missing secrets from backup on an existing installation. Use one literal per line without interpolation. Credentials and their backups are ignored.

To add a realm, choose a service slug such as west. Add config/realms/west.json with its unique realm ID, existing ruleset and slots. Reference west in config/directory.json. Supply distinct WEST_DB_PASSWORD and WEST_SERVICE_KEY in .env on existing deployments. Explicitly configure the Compose service, its private database login, and WEST_INTERNAL_URL and WEST_SERVICE_KEY on accounts. For local routing add the matching Caddy path and upstream. For a separate public host pass WEST_PUBLIC_URL to accounts and caddy instead. Use TLS outside the trusted bridge. Run setup and rebuild after changing tracked files. Service slugs map to database and secret names independently of the ruleset. Native launchers default to consecutive ports from 8080 in directory order, with per-service listener overrides.

Direct server and diagnostic settings follow.

| Variable | Purpose | Default | Required |
| --- | --- | --- | --- |
| LISTEN_ADDR | Native realm IPv4 loopback address and nonzero port | 127.0.0.1:8080 | Optional |
| SERVER_ADDR / VITE_SERVER_ADDR | CLI / Vite target in the same format, set before launch or web build | 127.0.0.1:8080 | Explicit SERVER_ADDR selects diagnostics |
| ALLOWED_ORIGINS | Exact HTTPS origins or comma-separated diagnostic HTTP origins on localhost or 127.0.0.1 with explicit non-default ports, no spaces | http://localhost:5173,http://127.0.0.1:5173 | Optional |
| `REALM_CONFIG` | Path to the server's realm JSON file | `config/realms/normal.json` | Optional |
| `POSTGRES_PASSWORD` | Initializes the Compose database and supplies the local URL helper | Random value in `.env` on first setup | Required by Compose and by the helper when no URL is exported |
| `DATABASE_URL` | PostgreSQL connection URL for the server and SQLx tests | The diagnostic launcher constructs a URL for user and database `game` on `127.0.0.1:55432` | Required in the environment for direct server and database test commands. Optional with Node scripts. |

Only the diagnostic launcher accepts an exported `DATABASE_URL`. Stateful verification rejects it. Check the target before running migrations or tests. Never commit credentials. Set `REALM_CONFIG` in the server process environment when overriding the default.

### Realm examples and rulesets

| File | Persistent ID | Ruleset | Intended death behavior |
| --- | --- | --- | --- |
| [normal.json](../config/realms/normal.json) | `local-normal` | `normal_v1` | Recoverable death |
| [hardcore.json](../config/realms/hardcore.json) | `local-hardcore` | `hardcore_v1` | Permanent death, memorial archival and slot release |

The server enforces the ruleset binding. Storage enforces permanent Hardcore death and timed deletion recovery. Roster mutations work. Adventure resolution remains pending. Both examples use the same four fields.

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
- Optional `starting_location` selects a stable tavern ID such as `ferryman`. The default comes from [play content](../content/play/release.json). Set it before first selection. Changing the setting never moves an existing character.

Unknown fields fail validation. Native launchers select the corresponding file.


### Account email

Open [Mailpit](http://127.0.0.1:8025/) to inspect synthetic messages during manual development. Use disposable addresses only. The inbox is local and unauthenticated. Automated tests use a separate inbox.

The accounts library reads SMTP_MODE, SMTP_FROM, SMTP_HOST and SMTP_PORT from the environment via Mailer::from_env. Local mode (local) requires an IPv4 loopback host without credentials. Relay mode (starttls) requires SMTP_USERNAME and SMTP_PASSWORD from external secret configuration. Keep them out of realm and Vite environments. The local account launcher sets these for Mailpit.



## Consumption and precedence

The tables above describe the two shipped instances. A prefix follows its service slug. [Setup validation](../scripts/lib/environment.mjs) rejects unknown or duplicate root settings, conflicting exports and interpolation. Use the template defaults or supply replacements before setup. Changes to Compose environment or publications require container recreation with up. Native processes read settings at launch. Rebuild embedded directory, realm and content files. Changes to passwords require coordinated role rotation and service keys must match at both ends. No secrets belong in public values.

| Settings | Consumer, validation and lifecycle |
| --- | --- |
| PUBLIC_ORIGIN, HTTPS_PORT, HTTP_PORT, EDGE_BIND | Accounts, realms and edge. Canonical lowercase HTTPS host or IPv4 without path, credentials, query, fragment or default port. Use distinct decimal ports 1–65535, excluding 80 and 2018 for HTTPS. IPv4 publish address. Required after setup. |
| TLS_ISSUER | Caddy, internal or contact email with public domain. Private CA keys stay in protected storage. |
| GAME_TITLE, GAME_ABBR | Accounts and CLI. Optional trimmed printable ASCII 1–48, default Adventurer's Gate. Optional alphanumeric 1–6, otherwise derived. See [terminal overrides](engineering/interface.md#presentation). |
| NORMAL_PUBLIC_URL, HARDCORE_PUBLIC_URL | Optional canonical unique WSS endpoints for accounts and CSP. Match directory path on the same authority. No query, credentials or fragment. |
| DB_PORT, MAIL_SMTP_PORT, MAIL_UI_PORT | Development overlay, setup and launchers. Required after development setup. Same port limits. |
| POSTGRES_PASSWORD, *_DB_PASSWORD, *_SERVICE_KEY | Secret. Setup generates distinct random hex. Passwords nonblank. Service keys exactly 64 hex. Compose injects private PGPASSWORD alongside password-free DATABASE_URL or ACCOUNT_DATABASE_URL for the corresponding service only. Native URLs include encoded credentials. POSTGRES_USER and POSTGRES_DB are game in the bundled db. |
| SMTP_MODE, SMTP_HOST, SMTP_PORT, SMTP_FROM, SMTP_USERNAME, SMTP_PASSWORD | Accounts only. Optional mode must match stack. Base requires DNS-style host, mailbox, private username and secret password, valid port. Development forces game@example.test with no auth. Native launcher uses local mode and development port. |
| ACCOUNT_LISTEN, *_LISTEN, LISTEN_ADDR, PRIVATE_BRIDGE | Process or container only. Loopback for native plaintext. Compose explicitly permits private network binds with 1. Realm launcher maps the selected listener to LISTEN_ADDR. |
| REALM_DIRECTORY, REALM_CONFIG, *_INTERNAL_URL, ACCOUNT_INTERNAL_URL, REALM_SERVICE_KEY, BROWSER_ORIGIN, ALLOWED_ORIGINS | Native or container runtime. Accounts reads config/directory.json by default, requires each private URL and service key. Realm launcher sets the selected file, secret and account address. Use protected links beyond trusted networks. Origin overrides must match actual browser requests. |
| EDGE_LISTEN, EDGE_HTTP_PORT, EDGE_HEALTH_PORT, EDGE_SNI, REALM_CONNECT_SOURCES, *_UPSTREAM | Caddy runtime. Native proxy maps bind, HTTP port and hostname from .env, derives additional WSS origins and uses listener defaults unless exported upstream host:port wins. Health defaults to loopback 2018. WEB_UPSTREAM for iterative Vite must be 127.0.0.1 with a nonzero port. Compose uses wildcard private edge bind, HTTP 80 and service DNS. |
| ACCOUNT_ORIGIN, ACCOUNT_CA | CLI only, optional verified HTTPS and PEM path. Explicit flags override environment then saved settings. Local wrapper supplies .env origin and public certificate by default. |
| SERVER_ADDR, VITE_SERVER_ADDR | Diagnostic-only client switches. Vite reads at serve/build time. Never put secrets in VITE_ variables. HTTPS uses same-origin requests. |
| COMPOSE_PROJECT_NAME, DOCKER_CONTEXT, DOCKER_HOST | Docker client selectors outside .env. Keep stable across operator commands. Automated stateful checks reject exports. See [test settings](testing/checks.md). |

Internal values belong in deployment definitions or the launching process, outside the closed .env schema. Direct Compose shell exports can override files. Unset stale values. The project template supplies no application build-time secrets.
