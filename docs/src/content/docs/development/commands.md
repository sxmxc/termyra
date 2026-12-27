---
title: Developer command reference
---

Run from the repository root. [justfile](https://github.com/sxmxc/termyra/blob/main/justfile) is the operator and developer command list. Use `just --list`, `just --show test-integration` or `just --dry-run rebuild realms`. Node entry points accept `--help` before setup. Examples assume OpenSSL 3, Node 24+, stable Rust and a linker where Cargo appears, and Docker Compose with Linux containers for stack operations. No deployed process runs just.

## Recipe index

[Environment](#environment) · [Development](#development) · [Launch the CLI](#just-cli) · [Images](#images) · [Database](#database) · [Verification](#verification) · [Artifacts](#artifacts) · [Direct commands](#operator-and-developer-commands)

Each heading is a runnable example unless an argument is required. Brackets in usage text mark optional arguments. Run foreground commands in separate terminals and stop them with Ctrl+C.

## Environment

Check the Docker context and project name before changing services. Configure the installation through the root `.env`.

### just account invite

With Accounts running, issue a single-use 48-hour invitation. Share its secret privately. Use `just account revoke 42` with the printed numeric ID. Registration policy comes from [configuration](/termyra/configuration/#account-email).

### just setup

Run `just setup` before first startup and after editing settings. It preserves credentials and certificate identities, provisions PostgreSQL and starts Mailpit when selected. See [installation](/termyra/self-hosting/#secure-local-stack).

### just doctor

Reports optional host WASM prerequisites through `node scripts/web.mjs check`. The Docker web build installs its own toolchain.

Run before setup or when startup fails. Node inspects tools, settings, exported names, ports and available services. Missing prerequisites can cause a nonzero exit. It does not repair settings or start services.

### just up

After setup, build missing application images, apply Compose changes and wait for readiness. Startup can apply migrations. Use [rebuild](#just-rebuild) for source edits when images already exist.

### just down

Remove the configured containers and network. Named database and CA volumes and the root settings survive. Treat the development inbox as disposable.

### just restart

Use `just restart gateway` for one core service. With no argument restart the core and registered local deployments and wait for readiness. This interrupts connections and reuses the existing images and container configuration. Use `just status` to check readiness afterwards.

### just version

Run `node scripts/version.mjs` for the read-only source revision, application versions, protocols and content release. Requires Node only. Git adds revision and dirty state when available.

### just bump client prerelease

Use `just bump client,server prerelease --dry-run` to preview, then omit the flag to apply. Select client, server, accounts, a comma list or all. Choose patch, minor or major on stable inputs. An exact version such as `just bump all 1.0.0-beta.1 --dry-run` selects a new target. Use `prerelease` to increment the suffix, `beta` or `rc` to advance, and `stable` to promote without changing the numeric target. Every operation supports `--dry-run`. See `node scripts/version.mjs --help` and the [release workflow](/termyra/development/releases/#application-versions). Bumping requires Cargo with workspace dependencies cached. First use installs only cargo-edit 0.13.7 set-version with its locked dependencies under CARGO_HOME/termyra. Both modes stage changes privately. Only apply writes selected manifests and Cargo.lock. No automatic build, deployment or commit.

### just release

Owner publication from a clean, reviewed main at origin/main. Run `just release --dry-run` to see new and existing tags and local image targets. Run `just release` for all applications, `just release client,server` for a subset or `just release accounts 1.0.0-alpha.1` to check a single expected version. Omit the version to use the same Cargo.toml values as `just version`. An explicit version never edits files. Append `--dry-run` to preview or `--no-build` to push tags only.

Requires Node 24+, Git with origin access and fetched release tags, a Git identity and permission to push tags for new releases. Local builds also require Docker with Linux containers. The client tag starts native distribution and the web image workflow. The server and accounts tags each start their own image publication. Existing tags are reused at their original revisions. The command builds and verifies the selected local images without restarting services. Check Actions separately for publication success. See [publication and recovery](/termyra/development/releases/#application-versions).

### just status

List running and stopped containers, published ports and health. Compare the checkout or package with version and revision labels recorded on each running application and realm container. Missing labels or absent containers show unknown. This is a read-only inspection of the configured project.

### just logs

`just logs [service]` prints the last 100 lines and follows new output. Omit the service for core logs or use a Compose service name, for example `just logs accounts` or `just realm logs normal`. Ctrl+C stops following and leaves services running.

## Development

### just docs

Use stable Rust, Cargo, a linker, Node 24+ and npm. Install optional website dependencies with `npm --prefix docs ci`. Start the live guide at [localhost](http://localhost:4321/termyra/) using `just docs` or `just docs-dev`. Each start generates the reference from the Rust catalogue. Restart after changing game content or Rust.

### just docs-build

Run `just docs-build` to regenerate reference Markdown, the static site, Pagefind index and sitemap in docs/dist. The build checks that the search and sitemap files exist before reporting success. Use `npm --prefix docs run preview` to test search. See [site maintenance](/termyra/website/).

### just cli

With Node, Rust, a terminal and reachable HTTPS ingress, run `just cli` to build and launch the native client. Direct local development uses `PUBLIC_ORIGIN` and automatically copies the Compose public root for internal TLS when no CA override is set. Quit from the main menu or press Ctrl+C.

For a remote service or native Caddy, set `ACCOUNT_ORIGIN` to its HTTPS origin. Set `ACCOUNT_CA` to the verified public PEM file for a private CA. An explicit origin or indirect gateway skips the Compose copy. See [public proxy settings](/termyra/networking/#one-upstream-behind-a-public-proxy). The stack includes compose.http.yaml only for a bundled gateway with HTTP enabled. Status compares configured and published gateway ports without printing trusted addresses. For example, in a POSIX shell run

```sh
ACCOUNT_ORIGIN=https://game.example.org ACCOUNT_CA=/path/to/root.crt just cli
```

In PowerShell, set the variables in the current session before launching.

```powershell
$env:ACCOUNT_ORIGIN = "https://game.example.org"
$env:ACCOUNT_CA = "C:\certs\root.crt"
just cli
```

The shell variable `TERMYRA_CREDENTIAL_STORE` accepts `auto` (default), `system`, `file` (Linux only) or `disabled`. See [Remember me](/termyra/accounts/#remember-me) before opting into local storage. Set `TERMYRA_REDUCED_MOTION=1` to skip combat highlights.

The recipe takes no arguments. For explicit flags use `node scripts/dev.mjs cli --server https://game.example.org --ca /path/to/root.crt`. Add `--save-server` to save the endpoint for direct client launches.

### just ca

With bundled Caddy running, export its public root to `.runtime/gateway-root.crt`. Previous exports remain valid for saved paths. Verify the fingerprint before trusting it. This leaves system trust settings alone.

### just dev

Run host Caddy with the repository routes and configured upstreams. Requires Caddy and available ingress ports. It serves HTTPS and WSS and uses its own certificate storage. Follow the [native workflow](/termyra/development/setup/) to start the upstreams.

### just dev-web

Build the optimized client and serve apps/web/dist privately over TLS using the web identity on WEB_UPSTREAM (default 127.0.0.1:8091). Run the native proxy and open PUBLIC_ORIGIN. Ctrl+C stops the preview.

### just dev-accounts

With Rust, configured databases and SMTP available, start the native account service. Startup can migrate the account database. Keep it running for authentication and realm access.

### just dev-realm

`just dev-realm SERVICE` requires a configured realm service slug, Rust and the provisioned databases. Run `just dev-realm normal` or `just dev-realm hardcore` in separate terminals. Startup can migrate realm data and register bindings.

## Images

### just build

Build and tag all application images in the configured Docker context. Realms share an image. Running containers keep their current image IDs.

### just rebuild

`just rebuild gateway` recreates only the pinned Caddy container and waits for health. It interrupts active sockets. For application changes, `just rebuild [scope]` builds and replaces selected application containers, waits for readiness and verifies their image IDs. Start dependencies first. Choose `web`, `accounts` or `realms`, or omit the scope for all applications. `just rebuild realms` requires vacant realms and forces replacement even when the platform image is unchanged. It leaves the database and ingress running. Ordinary startup can reuse an equivalent container. If image IDs differ, the running platform manifest must match the one selected from the rebuilt index.

## Database

These commands target persistent installation data. Start the configured database first except for reset.

### just db-status

Query PostgreSQL connection counts by database without changing records.

### just db-backup

Use the verified running database to write a private cluster dump under `backups/<timestamp>.sql`. Only successful nonempty dumps receive the final name. Run before setup even if application settings are incomplete.

### just db-reset

Source only. Run without a target for usage and local slugs. Select a slug for one realm, `realms` for every local realm or `all` to also delete Accounts. Each selected database loses every record, including social and moderation data. Requires stopped targets, current images, typed confirmation and an automatic private backup. Follow [reset and recovery](/termyra/updates/#fresh-initialization-for-incompatible-development-builds).

### just db-migrate

With Rust and the configured database reachable from the host, run embedded account and realm migrations and exit. Back up valuable data first. This can change schemas and records.

## Verification

The service-free commands use local tools and may populate caches or temporary fixtures. Rust commands require Cargo and a linker. Browser builds use the WASM target and wasm-bindgen tool installed by setup. For isolated suites use local Docker with database and Compose selectors unset. See [test prerequisites and scenarios](/termyra/development/testing/).

### just check

Check Markdown links, public recipes, the configuration template, binding versions, OpenAPI drift, browser module syntax and Rust formatting. Requires Git, Node and rustfmt. Gameplay tests run separately.

### just analyze

Run offline with Git, Node and locked Cargo release tests. `just analyze adventures` samples seeds 0–9999. It checks the ordinary board and a separate departure for each destination. Use `just analyze adventures 20` for the first 20 boards or `just analyze adventures 42 1` for seed 42 and offer ID 1. Use the ID from the record when replaying an independent departure.

Rank seeds by SHA-256 of `v19/` plus decimal seed. Rank modulo 20 selects level 1–20 and consecutive blocks of 20 cycle party sizes 1–4. Ranks below 1000 and explicit replays use up to 200 commands per strategy. Posted routes pursue the contract, prioritize force or continue exploring after completion. Independent routes compare a short visit, intervention and scavenging. These strategies have map knowledge. A blocked search leaves solvability open.

Layout counts compare full patrols in room index order, including duplicate escorts but ignoring order, levels and variants. A fixed repeat counts a repeated lone lead. For a request the subject measures cover named placements. On independent visits they cover all placed entities. Distance uses the farthest subject by shortest open path, counting the fewest patrols on such a path. Immediate means at most one step. Restricted records an access or support relationship. The tradeoff count records competing actions such as forcing or picking a lock, or presenting evidence instead of rolling for persuasion. It excludes aliases, examination and differences in action order. These measures cannot predict a player’s route.

`just analyze combat` stages the first generated group’s lead and the first elite in the family list separately on the first walkable step. Seeds 0–31, levels 1, 10 and 20 and party sizes 1, 2 and 4 use a human mage, first recruits, starting equipment and projected advancement with fixture funding and XP. Additional samples cover levels 3, 5, 7, 11, 14, 15 and 17 with path and mastery variants. Each pair attacks the weakest foe by maximum ordinary damage, with one strategy preferring all-foe attacks against groups. Stop at victory, wipe or 200 decisions. Counts use submitted actions and enemy intent records. Damage and healing arrays list amounts recorded against foes then allies. Cost is gross ability points.

The contract and extended runs replay the same prefix, including collecting accessible loot. The extended route pursues caches, deeper rooms and encounters after completion. The founder equips the first usable conditional find and defends on opening turns with a Brace item when targeted. It uses an available healing item below half founder health and stops below one third or at capacity. Both use Normal death saves. The paired difference includes completed immediate returns with settled exploration outcomes. Unfinished routes appear separately. Costs and rewards compare final founder health, points, items used, wounds, gold and XP separately from verb sequences and settlement status.

Combat adds seeds 0–3 for each other class. The path follows seed modulo three. Alternate builds rotate eligible specialization techniques by company size and take the second advanced direction. Each level 20 sample also runs the contrasting build under the same seed. This measures controlled policies, without assuming optimal play. Only the mastery and solo opening breakdowns include these additional rows. Mage supplies half the sample. The tactical strategy considers rescue, healing, defense and interruption and compares useful damage across single and multiple targets. Survivors of the first group also face follow-up elite fights without rest. Starting and arranged profiles share contact. The latter assigns all four resolved trigger bonuses to the founder directly. Follow-up cohorts depend on survival. Net HP loss compares party totals from the first decision to settlement. Recorded incoming damage also includes opening actions.

Every run creates a private directory under target/diagnostics with manifest.json, summary.md, aggregate.json, records.jsonl and failures.jsonl (all unsuccessful rows, including defeats). The aggregate stores counts and numeric sums with sample sizes. Structure groups the required and alternative conditions, access and relationships. Population uses sorted entity IDs. Sequences use interaction verbs and outcomes. Compare the separate posted and independent totals, quiet visits and site coverage. Preserve integer precision for 64-bit seeds. Archive results before cleaning Cargo output.

<details data-pagefind-ignore>
<summary>Spoilers — How the diagnostic seeds exercise campaign decisions</summary>

Adventure counts also evaluate five matched Harrowden states and the Warlock’s paid substitute outcome per seed when no single offer is selected. They record source availability, request IDs, repetitions and failed construction. The first 100 ranked boards also trace each posting. These counters stay separate from ordinary results. Ranks below 1000 compare separate First Cart boards for ore freight (quest 11 outcome 4) and public landing (outcome 1), then settled freight with a crossing outcome cycling by seed. Only the artificial stress counters reproduce the V31 freight and settled samples combining both incompatible promises and a Rogue delivery line on a Mage. Compare those counters separately and exclude them from playable collision rates. Count duplicate assignments across all entries separately for each state. The conditions here are diagnostic inputs. The campaign tests reach them through play.

</details>

### just test

Run service-free Rust behavior tests including shared preview tests. Choose a package and optional Cargo name filter, for example `just test content generate_and_reconstruct` or `just test cli exploration_tests`. Use `just test rpg` for mechanical resolution, `just test dungeon-master` for world composition and reactions, and `just test game` for Termyra policy. The other selectors are content, cli, protocol, accounts (the termyra-accounts executable) and transport. Use test-integration accounts for storage and email.

### just verify

Run `just verify changed` to check committed and working changes. Use `just verify changed origin/main --dry-run` to inspect a plan without executing it. The [change matrix](/termyra/development/testing/#change-verification) explains prerequisites, fallback and hosted checks.

Use `just verify --help` for modes. Choose tools for Node configuration, PKI and safety tests or wasm for adapter syntax and WASM Clippy. Use build-web for optimized packaging. Neither lint nor packaging launches Chromium.

For [Linux journey prerequisites](/termyra/development/testing/), use `just verify people` for the production Tin Bell cast, campaign decisions and connected gallery at artifacts/review/people/index.html. Use `just verify story` for private dialogue and an explicit expedition with disposable content. Open artifacts/review/story/index.html. Select gameplay for focused cross-client play, characters for creation and roster management, auth for account, session and narrow browser directory checks, or social for three-account communication. Use e2e for the broader authenticated journey and review for that journey with captures.

Use `just verify ci` for static checks and locked workspace and WASM Clippy. Install the target with `rustup target add wasm32-unknown-unknown`. Run **System tests** manually in Actions for the complete suite.

### just test-integration

`just test-integration [package] [filter]` runs locked Rust workspace tests with disposable PostgreSQL and Mailpit via Node and Docker. Choose `server` or `accounts` before supplying a substring, for example `just test-integration accounts mailpit`. Omitting both runs the whole workspace. The runner cleans up the fixtures.

### just check-full

Run static checks, workspace and WASM Clippy, browser syntax and build checks, then a locked debug build, migrations and workspace tests with disposable database and mail services. Requires the fast-check tools, Clippy and Docker. Writes build output under `target` and `apps/web/dist`. Run client journeys and deployment separately when affected.

### just test-deployment

Build isolated Compose images and exercise remote entry and independent outages in a temporary Linux project. Requires Node, OpenSSL 3, Docker, Chromium, certutil and the Python test environment. The runner removes its project after the probes. Docker build caches can remain.

### just review

Render all development fixtures with the same prerequisites as [capture](#just-capture). Open artifacts/review/index.html. No account or services required.

### just lint

Run native workspace and WASM Clippy with warnings denied.

### just fmt

Format Rust sources in place. Review edits before committing.

Pass `just fmt --check` to check formatting without edits.

## Artifacts

### just build-cli

Build the optimized native executable with locked Cargo dependencies in target/release. No services required.

### just generate

Regenerate Rust account requests from the OpenAPI contract. Use `just check` for comparison only.

### just clean

Use Node to remove only `target/debug/incremental` and `target/release/incremental`. Subsequent Rust builds may take longer. Binaries, Docker resources, configuration and backups remain in place.

## Operator and developer commands

| Path and audience | Preferred just recipes | Direct use, prerequisites and effects |
| --- | --- | --- |
| scripts/analyze.mjs · developer | analyze | Offline measurements. See [usage](#just-analyze). |
| scripts/setup.mjs · operator | setup | Node and Docker. Reconcile .env with protected backups and provision database roles, schemas and selected mail service. |
| scripts/lib/operator-docs.mjs · packaging | internal | Prepare the public hosting articles for offline reading in the archive. |
| scripts/distribution.mjs · maintainer | image TAG, package | Validate an exact image tag or verify public manifests and assemble the runtime archive. See [publication](/termyra/development/releases/#application-versions). |
| scripts/lib/gateway.mjs | internal | Verify and export the gateway public root. |
| scripts/release.mjs · maintainer | release | Preview or push application tags and verify local release images. See [just release](#just-release). |
| scripts/version.mjs · developer | version, bump | Read source or stage release increments with Cargo and pinned cargo-edit. |
| scripts/lib/versions.mjs | internal | Read manifests, source metadata and validated component build arguments. |
| scripts/realm.mjs · operator | realm | Manage configured realm identities and their independent containers. |
| scripts/db-reset.mjs · source operator | db-reset [SLUG or realms or all] | Yes. Starts PostgreSQL if necessary, backs up and recreates selected databases. |
| scripts/stack.mjs · operator | doctor, up, down, restart, status, logs, build, rebuild, db-status, db-backup, clean | Yes. Node and configured Compose except doctor and clean. Explicit operator changes and data exports described below. |
| scripts/dev.mjs · developer | dev, dev-web, dev-accounts, dev-realm, cli, ca, db-migrate | Yes. Native Cargo processes, private HTTPS static preview, host Caddy or Docker CA copy. Startup may migrate and register bindings. |
| scripts/check.mjs · developer and CI | check, test, verify, check-full, test-integration, test-deployment | Yes. Node dispatches static checks or owns disposable Docker fixtures. No running game needed. |
| scripts/lib/verification.mjs | internal | Compare Git trees and select local and hosted checks. |
| scripts/lib/account-types.mjs · API maintainer | generate | Yes. Node compares or writes Rust requests used on both targets from OpenAPI. |
| scripts/web.mjs · developer and CI | build-web | Install or validate WASM tooling and package the static site. |
| scripts/lib/config.mjs · launchers | internal | Import only. Loads directory and bindings, parses .env, constructs scoped URLs and strips credentials. |
| scripts/lib/environment.mjs · setup and doctor | internal | Import only. Validates settings, checks volume ownership and fills missing current settings. |
| scripts/lib/provision.mjs · setup | internal | Import only. Uses Docker psql for SCRAM roles, ownership, connectivity and isolation. Runs embedded migrations through service containers during setup. |
| scripts/lib/run.mjs · Node entry points | internal | Import only. Foreground command exit handling and optimized application image builds. |
| scripts/lib/native.mjs | internal | Derive private listeners and routes for native development. |
| scripts/lib/pki.mjs | internal | Validate identities and manage private TLS material for the PKI commands. |
| scripts/lib/realm.mjs | internal | Manage realm manifests, resources and authenticated registration. |
| scripts/lib/renew.mjs | internal | Coordinate private identity renewal and service reload. |
| scripts/lib/route.mjs | internal | Check public reachability and socket upgrades. |
| scripts/lib/runtime.mjs | internal | Load trusted runtime bindings and materialize operator configuration. |
| config/docker/gateway.sh · ingress | container entry point | Private sh inside Caddy. Derives SNI and CSP from deployment settings. |
| apps/server/build.rs, apps/accounts/build.rs, apps/client/build.rs and apps/build_info.rs · Cargo | automatic | Embed build identity and track service migrations. No manual invocation. |

`scripts/setup.mjs` supports read-only validation with `--check`. The same .env determines mail delivery and port publication for setup, startup and rebuilds.

See [daily operations](/termyra/development/setup/) for stack examples.

`node scripts/dev.mjs [COMMAND]` defaults to cli. cli accepts --server HTTPS, --ca PEM and --save-server. ca copies .runtime/gateway-root.crt. accounts or a directory slug runs a service. Append migrate to exit after migration. --realm SERVICE restricts selection to realms. migrate alone migrates all configured databases. web launches a private static preview and proxy runs native Caddy. Example `just dev-realm hardcore`. Use Ctrl+C to end foreground sessions.

`node scripts/check.mjs` defaults to check-full. See `just verify --help` and [verification](#verification). Unset Docker, Compose and database selectors for stateful tests. The [workflow](https://github.com/sxmxc/termyra/blob/main/.github/workflows/tests.yml) supplies Linux dependencies.

`node scripts/lib/account-types.mjs [--check]` writes Rust by default. Pass --check to compare without writing. Native Rust services build with `cargo build --workspace --locked`.

## Internal verification utilities

| Path under tests | Caller and role |
| --- | --- |
| static.test.mjs | Links, recipe references, template and browser ABI |
| config.test.mjs, tooling.test.mjs, pki.test.mjs | Temporary config validation, help, argument, ownership and trust tests |
| support/isolation.mjs | check.mjs only, validates Docker targets, creates private database/mail fixture and removes it in finally |
| e2e/system/lifecycle.py | --e2e diagnostic peer, PTY, Chromium, probe timings and cleanup |
| e2e/system/__main__.py | --e2e authenticated listeners and temporary CA |
| e2e/system/registration.py, sessions.py | Synthetic mail, account races, reset, revocation and process restarts |
| e2e/system/secure.py, characters.py | Verified client journeys, keyboard, interruption and optional screenshots |
| e2e/system/deployment.py, remote.mjs | --deployment Linux Compose owner and container-only Node probe receiving synthetic input over stdin |
| support/runtime.py, gallery.py | Linux supervised children and PTYs, optional review HTML and screenshots |

These are internal fixtures. Use the owning check command for setup, credential scoping and cleanup. No separate Python or PowerShell launcher is required for routine checks.

## Internal certificates

Use Node 24+ and OpenSSL 3 in an operator-only checkout. See [certificate operations](/termyra/certificates/). Run `node scripts/pki.mjs --help` for direct usage.

### just pki

Use `just pki` for help.

### just pki init

Initialize the protected deployment CA and initial service certificates. Preserve existing state on subsequent runs.

### just pki status

List verified identities and remaining lifetimes. Optionally supply one identity such as `realm-normal`.

### just pki verify

Validate chain, names, lifetime, purposes and matching keys. Use `just pki verify --live` or `just pki verify realm-normal --live` for listener fingerprint checks from the private Compose network.

### just pki renew

Publish replacements within 30 days of expiry and recreate affected services. Use `just pki renew realm-normal --force` to replace a specific identity immediately. See the activation and scheduling procedure before use.

### just pki export-ca

Write the internal public trust certificate to stdout. Reserve this for private proxy and application hosts. Players use `just ca`.

## Core services and independent realms

Core operations use bundled Caddy. Mailpit, database publication and HTTP publication follow independent .env settings. Use `just --list` for command discovery.

### just start

Start a single core service, for example `just start web`. Its dependencies must be running.

### just stop

Stop one core service, for example `just stop web`. Stopping accounts or PostgreSQL affects every realm.

### just realm

Use `just realm` for help.

Use [realm staff and maintenance](/termyra/commands/#realm-staff-and-maintenance) for grant, revoke, roles, admin-password, reports, report, resolve, dismiss, warn, silence, unsilence, ban, unban, restrictions, history, kick, announce, shutdown, shutdown-cancel and cleanup. The installation selects the bound realm service and sends private operator input on stdin.

### just realm list

List the registry, availability, last reported population, capacity and version.

### just realm create

Run `just realm create frosthold normal_v1` or use `hardcore_v1` with a different slug. A lowercase DNS label up to 48 characters becomes the permanent identity. Repeat the identical command to resume interrupted provisioning. Keep the private .runtime directory with the cluster.

### just realm status

Inspect one registration with `just realm status frosthold`.

### just realm logs

Follow the last 100 lines with `just realm logs frosthold`.

### just realm drain

Use `just realm drain frosthold` to close new admissions while current players finish.

### just realm disable

Use `just realm disable frosthold` to deny admissions and lease renewal.

### just realm enable

Restore admission with `just realm enable frosthold`. Wait for registration if previously disabled.

### just realm stop

Use `just realm stop frosthold` after draining. The database and permanent binding remain.

### just realm start

Use `just realm start frosthold` to start the deployment. Administrative state persists.

### just realm restart

Use `just realm restart frosthold` to stop and start the selected realm.

### just realm backup

Write a private PostgreSQL custom dump with `just realm backup frosthold`. Back up the registry, settings and private service state separately.

### just realm upgrade

Build the replacement image with `just build`, then use `just realm upgrade frosthold` after backup and drain. Upgrade forces container replacement. Re-enable the realm once healthy.

### just build-web

Run `node scripts/web.mjs build` from the repository root with Node 24+, stable Rust and rustup. The locked browser profile emits termyra_web.wasm. Matching wasm-bindgen emits web bindings. The packager hashes the module, scripts and stylesheet and replaces apps/web/dist. A running native preview serves the new files immediately. Compose users run `just rebuild web` to rebuild and replace only that service.

`node scripts/web.mjs setup` installs the target for the active toolchain and installs wasm-bindgen-cli 0.2.130 in $CARGO_HOME/termyra/0.2.130 if missing. Cold installs need network access and a linker. WASM_BINDGEN may point to an existing matching executable. `node scripts/web.mjs check` validates prerequisites without installation. No default command. Retry setup after correcting the toolchain, network or executable override. Build errors leave the last packaged site available until packaging succeeds.

### just build-clients

Run build-cli and build-web in sequence. No arguments. Neither launches services.

## Private helpers

`node scripts/lib/static.mjs 8091` serves the packaged files on IPv4 loopback until interrupted. Supply exactly one TCP port and provision the TLS identity under .runtime/services/web first. Use `just dev-web` to build and select the port automatically. Fix a busy port or missing identity before retrying.

The configuration, environment, native, provision, realm, renew, route, runtime, PKI and process helpers under scripts/lib are imported by the launchers. Use their documented commands for changes to persistent state. Tests use tests/support/isolation.mjs for supervised disposable resources and tests/e2e/system/remote.mjs for private network probes with fixture input on standard input. Run them through the corresponding verification recipes.

## Termyra comparisons

Use `just verify gameplay` for live exploration and settlement. The deterministic gallery uses the same shared UI without authentication. Refresh its generated scenes from the root with `cargo run --locked -q -p termyra-server --features preview --example exploration > tests/support/exploration.json` after changing the projection or definitions. The exporter populates cleared trails on seeded graphs and runs actual checks. Review the resulting changes before committing.

### just clean-build

Deletes the root target directory after checking only that build tree. Ignores external Cargo path overrides. Removes binaries and caches for all profiles. Rebuild before launching binaries directly.

### just clean-review

Deletes the generated artifacts/review tree, including individual captures. Preserves artifacts/playtest. Keep personal files elsewhere. Refuses symlinked roots.

### just disk-usage

Reports generated directory sizes and the largest build categories in MiB without saving an inventory.

### just hygiene

Recognizes server archives and checksums under target/server-package, the dist profile, client bundles, installers, source archive and checksums under target/distrib. Inspects Cargo output for unexpected files and copied projects, checks generated review files including numbered mixed-case reference images, recognizes the independent playtest report and altar, brace and wheel screenshots and flags scratch files in runtime and Python roots. Inspect reported paths manually. These four recipes use scripts/lib/workspace.mjs via the corresponding scripts/stack.mjs subcommands and require Node only.

### just preview

Run `just preview SCENE [browser]`. Native requires Python 3 and stable Rust. Ctrl+C exits. Browser builds development WASM via scripts/web.mjs preview into a private temporary site, prints its loopback URL and stops on Ctrl+C. No account or network operations are executed by fixtures. See [exploration selectors](/termyra/development/setup/#scene-previews) for entry, checks, secret passages, completion, chat and maps.

### just capture

Use `just capture foundation` for paired Tavern and Company layouts from 80×24 to 200×60, including crowded People, feedback and a narrow browser view. Run `just capture SCENE [WIDTH HEIGHT]` with activated Python test dependencies, Chromium and WASM tools. Replaces the scene pair and updates artifacts/review/index.html. Defaults to 80×24 and 112×30. See tests/preview.py --help for scene names. Use just review to refresh all scenes.

Use `just preview login-file` and `just preview login-consent` for the native file option and its confirmation. Both also support `just capture` and appear in the gallery.

### Character sheet previews

Use `just capture sheet-fever` to inspect Fever and its treatment. Use `just capture fight-19` for combat conditions. The full review also checks the Fever inspector at 100×30, narrow browser width and 150% browser zoom.

Use `just preview sheet`, `just preview sheet browser` or `just capture sheet`. Use sheet-01 through sheet-06 for tabs, sheet-07 through sheet-12 for dialogs and sheet-13 through sheet-16 for depletion, Burn, all skills and rest. The canonical `just review` gallery pairs these with Termyra-Sheet-Pack.zip and adds size, theme, Warrior and Mage checks.

### Combat previews

Use `just preview combat` for interactive inspection and `just capture fight-04` for one target selection. The gallery pairs fight-01 through fight-22 with the optional local Termyra-Combat-Pack.zip under docs/design/gameplay/references. If the archive has been moved, previously extracted references in the gallery are labeled accordingly. It also includes fight-four, fight-split, fight-chief, fight-borer, fight-cover, fight-elite, fight-company and the narrow browser view fight-narrow. Run `just review` to refresh the complete gallery. Reference artwork remains outside shipping packages.

Refresh the starting scenes after content or projection changes with `cargo run --locked -q -p termyra-server --features preview --example combat > tests/support/combat.json`. Inspect the diff. The exporter arranges legal encounters and sample history. Preview code selects panels and sets up edge cases such as exhausted resources and loss of control.

### Inventory previews

Use `just preview inventory`, `just preview equipment browser`, `just preview compare` or `just capture inventory`. Numbered states inventory-01 through inventory-24 correspond to the owner pack in `just review`. See [fixture generation](/termyra/development/setup/#inventory-review).

### Company previews

Use `just preview company-02`, `just capture company-23` or `just review` and open artifacts/review/index.html#company. The gallery reads 40 pairs from the local Termyra-Company-Pack.zip. Additional company-41 through company-46 pairs show veteran attributes, capstone, catch-up, harness, Mythic board and abandonment without reference images. Field scenes company-47 through company-56 show a witness, danger, blocked rescue, loot, comparison, journal and both Force confirmations, companion treatment and a trap save at #field. Run gallery capture separately from non-preview native builds because both use target/debug/termyra. The gallery uses Git revision 8a83388 for earlier cell grids when the original extracted studies are absent. Refresh the development fixture with `cargo run --locked -q -p termyra-server --features preview --example company > tests/support/company.json` and inspect the diff. The exporter uses realm projections with arranged injuries, gear, XP and combat states.
