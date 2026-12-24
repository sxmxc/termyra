# Daily development

Termyra is in pre-stable development. Breaking changes are permitted. Replace obsolete implementations directly. Backward compatibility, historical data migrations, deprecated aliases and compatibility adapters require an explicit product requirement or owner request. Current-version persistence, security, integrity and recovery remain mandatory. The owner will establish a supported migration and compatibility policy before stable release.

From the root run `just` for discovery and `just --show rebuild` to inspect a recipe. Install OpenSSL 3, Node 24+, rustup, a linker, Docker Compose with Linux containers and !reset, and just. See [browser-only setup](src/content/docs/hosting/self-hosting.md#secure-local-stack) for the smaller play-only installation.

Run `rustup toolchain install --no-self-update` in the repository root. Local Cargo commands and CI use the Rust version, rustfmt and Clippy specified in [rust-toolchain.toml](../rust-toolchain.toml). This leaves your global default unchanged. Install the WASM target with `rustup target add wasm32-unknown-unknown` before linting. When updating the pin, run `just check` and `just lint` on the new toolchain.

## Container workflow

Configure `.env`, then run `just setup`, `just up` and `just status`. Start a native session with `just cli` or open the configured HTTPS origin.

1. Configure `.env` using [.env.example](../.env.example) or accept defaults. Use `just setup` initially and after settings changes. It preserves identities, provisions databases and starts the selected local dependencies. Use `just doctor` to diagnose configuration and prerequisites.
2. After a reboot run `just doctor`, `just up`, `just status`. Up waits for container health, builds absent application images and reconciles configuration. Use `just ca` to obtain the public trust root and `just cli` for native play. Use [player instructions](https://sxmxc.github.io/termyra/playing/) for browser and mail.
3. Use `just logs accounts` or `just realm logs normal`. Omit the service for core services. Ctrl+C stops following. Check db health with `just db-status`. Fix the first failing service. Restore a protected configuration backup on validation failure and resolve port conflicts before retrying. Never rotate passwords by editing .env alone.
4. `just restart` reuses existing containers. Check status until healthy. `just build` updates tags only. `just rebuild` builds and replaces web, accounts and all directory realms, waits and verifies running images. Limit interruption with `just rebuild accounts`, `just rebuild web` or `just rebuild realms`. The latter builds once and forces replacement of every vacant configured realm even after a cached build. It stops before building if a realm has connected players. Active connections to replaced services can drop.
5. `just down` explicitly removes the configured containers and network. Database and CA volumes remain. Store backups separately. See [operations](deployment.md) for recovery.

Use `just start web` or `just stop web` for individual core services. `just realm create frosthold normal_v1` creates an independent deployment. Refresh the realm list in either client. Inspect `just realm status frosthold` and `just realm logs frosthold`. For planned maintenance drain, wait for players, then stop, upgrade or restart that deployment. See the [lifecycle commands](../scripts/README.md#core-services-and-independent-realms). Keep .runtime and the internal CA pin with your backups. Enable [scheduled renewal](src/content/docs/hosting/certificates.md#maintenance).

## Iterative workflow

Use a trusted private development host. The browser upstream serves compiled static assets. Keep access limited to developers and use internal TLS. Choose this workflow instead of running competing service processes on the same ports. To switch deliberately from containers run `just down`, then `just setup`. Leave db running with a loopback DB_PORT. Keep Mailpit running if selected. For browser development install host tools once with `node scripts/web.mjs setup`. Install Caddy 2.11 on the host.

Run each in its own terminal with the same listener overrides, if any.

```sh
just dev-accounts
just dev-realm normal
just dev-realm hardcore
just dev-web
just dev
```

The last command expands the current bindings into native loopback routes for Caddy. Restart that native proxy after adding a binding. The container proxy discovers new routes automatically. The private static server listens on 127.0.0.1:8091 by default. Open PUBLIC_ORIGIN over HTTPS for accounts and WSS. Caddy verifies upstream TLS. Native Caddy has its own storage. Locate the data directory with `caddy environ` privately, verify pki/authorities/local/root.crt and trust it in the browser. For the CLI use [just cli with a custom origin and CA](../scripts/README.md#just-cli) or `node scripts/dev.mjs cli --server https://localhost:8443 --ca path/to/root.crt` with actual origin and public root. The Compose CA command applies only to container ingress.

Ctrl+C stops a foreground process. Restart affected native services after source changes and reconnect after realm restarts.

For SSH, run commands on the service host. Tunnel HTTPS and mail with `ssh -L 8443:127.0.0.1:8443 -L 8025:127.0.0.1:8025 user@host` for a localhost origin at those ports. For a separate workstation on a private network use the [remote procedure](src/content/docs/hosting/networking.md#remote-deployment), matching browser and CLI origin, DNS, binding, certificate and advertised WSS endpoints. Keep db, mail and the static upstream private. Use [configuration](src/content/docs/hosting/configuration.md) for listener, upstream and service URL overrides. Use protected authenticated links across hosts.

## Change impact

Generate only where indicated. Commands below use just unless prefixed with another executable. Select relevant cases from [verification](testing/checks.md).

| Edit | Iterative | Container action | Evidence |
| --- | --- | --- | --- |
| Shared client or browser adapter | build-web and reload | rebuild web | test cli and verify wasm |
| CSS or HTML | build-web and reload | rebuild web | inspect affected width and zoom, keyboard focus |
| CLI Rust | cli or explicit native target | local Cargo rebuild only | test cli FILTER, affected PTY interaction |
| Account Rust | restart dev-accounts | rebuild accounts | test accounts FILTER, test-integration accounts FILTER for storage |
| Realm Rust | restart dev-realm normal | rebuild realms | test-integration server FILTER, or cargo test --locked -p termyra-server closed_configuration |
| Shared model or protocol | test protocol for wire edits, restart consumers | rebuild affected apps, realms before clients | check, test protocol FILTER, affected decoders and compatibility |
| Engine Rust | test engine then restart realms | rebuild realms | deterministic and rejected commands |
| Character JSON | test content then restart realms | rebuild realms | validate tree and pinned releases per [authoring](../content/README.md) |
| New realm | provision a binding, then restart the native proxy | realm create SLUG RULESET | check registry, verified upgrade and both clients |
| Existing identity | restore the original binding or plan an explicit migration | drain and back up before changes | verify account registry, database ownership and saved ruleset |
| Ordered migrations | db-backup then db-migrate, restart owner | rebuild owner after upgrade rehearsal | test-integration on clean and current schemas |
| Caddyfile or gateway.sh | restart native proxy for Caddyfile | just up | status, TLS and WSS |
| .env | setup --check via Node, relaunch consumers | up recreates changed environment | doctor and relevant origin or credential checks |
| Dockerfile | no native update | rebuild affected scope | status, image check and relevant deployment probes |
| Compose | review resolved names privately | up, rebuild for build inputs | status, affected isolation or outage probes |
| Account API | generate, restart consumers | rebuild accounts and web, rebuild CLI locally | check and affected clients against HTTP |

Use `just check` while editing and `just verify changed` before handoff. [Preview coverage](testing/checks.md#change-verification) with `just verify changed --dry-run`. Use `just check-full` for unconditional workspace coverage or `just verify ci` to include migration checks. See [command reference](../scripts/README.md).

The [private PKI commands](src/content/docs/hosting/certificates.md) require OpenSSL 3. Keep deployment state outside target and source control.

## Shared client iteration

Use `TERMYRA_CREDENTIAL_STORE=disabled just cli` to skip saved credentials. See [native storage](https://sxmxc.github.io/termyra/accounts/#remember-me) for backend selection. The Linux client journey isolates file storage in a private temporary state directory and disconnects Secret Service. Only enable real system integration on a disposable test account with an isolated keyring. Keep credential tests out of the checkout.

Use `just preview login`, `just preview login-file` and `just preview login-consent` for the native options without connecting. Use `just preview fight-08` for a fixed combat feedback frame.

Run `node scripts/web.mjs setup` once when upgrading a checkout or changing Rust toolchains. It installs the wasm32-unknown-unknown target and a matching wasm-bindgen CLI. Use `node scripts/web.mjs check` to diagnose a missing target or tool. See the [command reference](../scripts/README.md#just-build-web).

Edit the shared views and controllers under apps/client/src/accounts. `just cli` rebuilds and runs the terminal. `just build-clients` builds the release binary and browser assets without launching services. For Compose, run `just rebuild web` and refresh the public root. In the foreground workflow leave `just dev-web` running, use `just build-web` in another terminal and refresh. Browser code is loaded once per page. Return to character selection before switching targets. See [controls](https://sxmxc.github.io/termyra/playing/).

## Termyra visual checks

Use `just check` for formatting and documentation, `just verify wasm` for WASM lint, `just build-web` for the optimized browser artifact and `node scripts/check.mjs --social` for the [three-account journey](testing/checks.md). Run `just verify e2e` for the full account and solo journey. Use `just up` for the fresh development installation after setup. The explicit project default survives a directory rename.

## Scene previews

Native previews require stable Rust, Python 3 and just. Run `just preview tavern` and use the player keys. Resize normally and press Ctrl+C to exit. Fixtures support local navigation. Requests requiring a server have no effect. Never ship the preview feature.

For browser previews install the pinned tool once with `node scripts/web.mjs setup`. The executable lives under Cargo home in termyra/0.2.130/bin. Run `just preview combat browser` and open the printed private URL. Ctrl+C releases the port and temporary site. This leaves apps/web/dist untouched.

For captures follow the [Linux Python setup](testing/checks.md#linux-client-lifecycle). Use the system Python venv package, system Chromium libraries and DejaVu Sans Mono. Playwright keeps Chromium in its user cache. Integrated HTTPS journeys additionally need certutil from libnss3-tools and Caddy 2.11 on PATH. A standalone Caddy binary may live in ~/.local/bin. Add that directory to PATH in the developer shell if needed. Run `just doctor` before diagnosing service failures.

```sh
. .venv/bin/activate
just capture class
just capture board 100 30
just review
```

Open artifacts/review/index.html. Run `python3 tests/preview.py --help` for scene names. Default pairs use native 80×24 and Ratzilla 112×30. Review replaces named captures. Reference images remain linked in docs/design.

Use the [preview selectors](../scripts/README.md#character-sheet-previews) for sheets, combat, equipment and company scenes. For example, `just capture sheet-fever` renders treatment details and `just capture fight-19` renders combat effects.

## Generated output

The optional [wiki](website.md) requires stable Rust, Cargo, a linker, Node 24+ and npm. Use `npm --prefix docs ci` for dependencies, `just docs` for live editing and `just docs-build` for static output. Both just recipes generate the reference before Astro starts. Reserve docs/node_modules, docs/.astro and docs/dist for npm and Astro, and docs/src/content/docs/generated for the Rust example. Game cleanup commands leave these directories alone.

Use `just disk-usage` to locate growth and `just hygiene` to inspect unexpected build files. Keep target exclusive to Cargo. The dist profile and cargo-dist bundles in target/distrib count as build output. Copy bundles elsewhere before a full build cleanup. `just clean` drops incremental caches, `just clean-build` removes all root Cargo output and `just clean-review` removes generated review evidence. Keep the independent report and its three screenshots in artifacts/playtest. Only generated gallery files belong in artifacts/review. None of these commands removes artifacts/playtest, .runtime, .env, backups, .venv, user tools, volumes or the packaged browser site. The public CA copy and foreground Caddyfile live under .runtime. Web packaging uses a private apps/web/dist.next-* staging directory for same-filesystem renames. Hygiene flags any that survive interruption. Avoid cleanup during active builds or captures.

Use private system temporary directories for transient work. For interrupted isolated tests, inspect the reported project ID, working directory, Compose labels, mounts and volume identities against tests/support/isolation.mjs. Inspect generated realm projects too. Only after confirming ownership use Docker Compose down with the exact project and matching files in its private directory, including volumes only for confirmed disposable projects. Remove the owned directory last. Never select resources by prefix alone.

### Inventory review

See [inventory previews](../scripts/README.md#inventory-previews) for fixture export and comparisons.

## Coordinated update and rollback

Schedule maintenance and confirm every realm is vacant. Preserve .env, .runtime, Caddy data, previous images and matching content alongside the database backup. Keep traffic closed during a protocol change.

```sh
just realm list
just db-backup
just setup
just build
just up
just status
```

Check the running versions and every realm before reopening access. Preserve the project name. For incompatible pre-stable gameplay data, [reset selected source databases](src/content/docs/hosting/updates.md#fresh-initialization-for-incompatible-development-builds) only if their loss is acceptable. Otherwise restore the matching pre-upgrade state and application images together. See [recovery](src/content/docs/hosting/backups.md#database-migrations).

## Application versions

The three application Cargo manifests own [SemVer 2.0.0](https://semver.org/spec/v2.0.0.html) versions. Native and browser share client. Internal crates use the workspace default. Assess every shipped application affected by shared changes. Milestones, wire versions, content releases, saves and migrations have separate lifecycles. Only the owner can authorize 1.0. The baseline already covers A9.

| Stage | Release policy |
| --- | --- |
| Development (0.x) | Active development. Use patch for compatible fixes and minor for features or breaking changes. Document incompatibilities and recovery explicitly. |
| Alpha | Early playable testing. Expect substantial adjustments. Disclose breaking changes and any incompatible development data. |
| Beta | Intended feature scope complete. Focus on gameplay quality, stability, balance and defects. Preserve compatible progress wherever possible. Exceptional incompatibilities require explicit owner approval. |
| Release candidate | Intended final release. Only release-blocking corrections, no new features. Verify installation, upgrades, recovery and distribution. |
| Stable (1.0 onward) | Generally available and supported. Publish compatibility and upgrade expectations. Preserve supported player progress through the published upgrade paths. |

Public commitments include documented client and server combinations, public API behavior for supported consumers, operator commands and configuration, and supported upgrades and recovery for accounts, realm identities, characters and saved progress. After 1.0 use patch for compatible corrections, minor for compatible features and content, and major for incompatible changes to those commitments. A coordinated internal protocol revision can preserve the supported upgrade contract. Assess that contract independently of protocol, save, content and migration numbers.

Any major, minor or patch target can use any subset of alpha, beta and rc. Start a new target with an exact version. Prefer numbered identifiers starting at .1. Bare `-alpha`, `-beta` and `-rc` are valid. Use lowercase, no leading zeroes or build metadata. Registry tags allow 128 characters. Realm registration allows 48 characters including any development suffix, so leave room for `.dev+g0123456789ab-dirty` on development builds.

```sh
just bump all 1.0.0-alpha.1 --dry-run
just bump all 1.0.0-alpha.1
just bump all prerelease
just bump all beta
just bump all rc
just bump all stable
just bump all patch
just bump all 1.1.0-alpha.1
just bump all beta
just bump all stable
just bump server 1.1.1-rc.1
```

Each line illustrates a separate preparation decision. Preview any step with `--dry-run`. Relative steps preserve independent targets, including for `just bump client,server prerelease`. Use `prerelease` to increment the current channel, `beta` or `rc` to advance to .1, and `stable` to remove the suffix. Numeric increments require stable inputs. Exact targets can synchronize applications, skipping those already there. Downgrades, entirely unchanged selections or any invalid component reject the whole plan.

1. Run `just version`, identify affected applications, verify changes and obtain required approvals. Preview with `just bump client,server minor --dry-run`. The first invocation installs the pinned [bump tool](../scripts/README.md#just-bump-client-patch) outside the repository. Even previews run against a temporary Cargo workspace.
2. During authorized release preparation choose one increment, for example `just bump client patch`, `just bump client,server minor`, `just bump accounts patch` or `just bump all patch`. Review `git diff -- apps/*/Cargo.toml Cargo.lock` for selected versions only. Run `cargo metadata --locked --no-deps --format-version=1`. Commit the reviewed release preparation separately. The disposable tool checks run with `node --test tests/versions.test.mjs`.
3. Require a clean, reviewed main revision with matching versions and passing checks. Clean matching tags identify releases in release-derived Cargo profiles (including dist) and explicit image metadata. Local debug builds stay development versions. Embedded Git status refreshes when package inputs or watched Git references change. Use `just version` or `just status` for live status. Historical short tags remain readable. Use the namespaced tags below for all new publications.

### Distribution and publication

Install the pinned cargo-dist 0.34.0. Only the client is distributed by dist. Use `dist generate` after config changes, repeat to verify stability, then `dist generate --check`, `dist plan` and `dist plan --tag termyra-client-vVERSION`. Replace VERSION with the full client manifest version. Use `dist build --artifacts=local --target=x86_64-unknown-linux-gnu` on Linux x86_64. Preserve existing target/distrib outputs first. The generated termyra-client-release.yml belongs to dist. Keep tag-namespace set to termyra-client and review generated triggers on upgrades. Precise builds compile the client package. The optional workspace source tarball is disabled to exclude deployment inputs and owner artwork. GitHub can provide its own source snapshots.

Before any public release confirm code and asset distribution rights, dependency notices, repository access, runner availability for all targets and permission for Actions to write Releases and GHCR packages with GITHUB_TOKEN. Protect main, workflow edits and release tag patterns. Review [GitHub package access](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry) and [multi-platform builds](https://docs.docker.com/build/ci/github-actions/multi-platform/). Check the selected revision is on origin/main. No publication occurs from bumping a version.

**Owner publication only.** Push the reviewed commit to main through the usual review process. Fetch tags with `git fetch origin --tags`. Confirm the Git remote, Docker context and Compose project, then preview the release.

```sh
just version
just release --dry-run
just release
```

The default selects all three applications. For a coordinated subset use `just release client,server`. For one application use `just release server` or pin the expected manifest version with `just release server 0.12.0`. Append `--dry-run` to any selection to check it without changes. Use `--no-build` for publication alone.

The command checks clean main against live origin/main and checks selected Cargo.lock entries. It requests an atomic push of only missing annotated tags. It never pushes a branch or moves a release tag. A previously released version keeps its original commit, even when main has advanced. Bump affected versions before releasing changed code. If a push fails, run the preview again to check which tags reached origin. A retry reuses matching tags and pushes only the missing ones.

Local Docker builds start after the push and run independently of Actions. Each uses its tagged source in a temporary checkout, so unchanged applications keep their original release identity. BuildKit reuses dependency layers across revisions. The application build consumes the selected source and release metadata. Allow time and disk space for a cold build on the first run. The command verifies image version, revision and title. It updates local project image tags without replacing running containers. Repeating the command after a build failure rebuilds the selected images. It does not restart GitHub jobs. A later `just build` builds the current checkout again and can replace a release image with a development image. See [release commands](../scripts/README.md#just-release) and [independent updates](src/content/docs/hosting/updates.md#independent-updates).

[Application images](../.github/workflows/images.yml) builds each service on native AMD64 and ARM64 runners. The web job compiles one WASM bundle on the build host for both Nginx images. Docker builds use pinned cargo-chef to cache locked dependencies separately from application code and release metadata. Only the build stages need that tool. Each service compiles its own executable. The tag workflow exports intermediate layers to mutable GHCR cache tags named buildcache-amd64, buildcache-arm64 or buildcache-web in the corresponding package. These layers can contain source. Keep secrets out of the build context. Cache tags are disposable and must never be used as application versions.

Build jobs push by digest and pass their digest files to the publication job. It checks the complete Linux platform list before assigning the version tag and verifies the resulting index. If a job fails before publication, retry the failed jobs while digest artifacts are available or rerun the full workflow. If the version exists, inspect it before any further action. The workflow refuses to replace it.

The client tag starts native distribution and the web image. The other tags each publish one service image. Use `node scripts/distribution.mjs image termyra-server-vVERSION` with the full server manifest version to preview the exact match, Dockerfile and image. Use namespaced tags such as `termyra-client-v1.0.0-alpha.1`, `termyra-server-v1.0.0-beta.2` and `termyra-accounts-v1.0.0-rc.1`. The generated native workflow uses cargo-dist’s prerelease flag. Pages selects only verified stable installer pairs. Image publication uses only the exact application version. The bundle workflow reads prerelease status from the validated versions in release.json and always disables latest. See [GitHub release behavior](https://docs.github.com/en/rest/releases/releases) and [OCI tag constraints](https://github.com/opencontainers/distribution-spec/blob/main/spec.md#pulling-manifests).

Wait for successful jobs. Link all packages to sxmxc/termyra, grant this repository Actions access and set each package public for anonymous pulls. Confirm both Linux architectures, source revision, labels and client checksums. Check compatibility including protocol versions, database migrations and matching content before selecting a bundle revision. Never reuse a tag for different bits. Retry only failed jobs on the original revision after transient failures. If an artifact exists, compare its digest and identity before proceeding. For any correction requiring different published contents, prepare a new affected version. Withhold the bundle until all components are available.

For a local preflight on clean main with all release tags fetched, Node 24+, just, GNU tar and skopeo, run `node scripts/distribution.mjs package`. It checks the image index, architecture-specific labels and tag commits, then writes target/server-package/termyra-server-REVISION-HASH.tar.gz and its .sha256. Each ID uses 12 hex digits of the Git revision and 12 of the archive checksum. For isolated rehearsal only, `package --local PREFIX` uses locally built PREFIX-accounts:trial, PREFIX-realm:trial and PREFIX-web:trial with the same OCI metadata. These archives require those local IDs and must never be published.

After owner approval run `gh workflow run server-package.yml --ref main -f prerelease=false` or use **Actions → Self-hosting archive → Run workflow** on main. It checks anonymous GHCR reads, pins image digests and publishes a separate bundle-REVISION-HASH release. The [release notes](../.github/bundle-notes.jq) show component versions, architectures and source commits from the archived release.json. Expand the details for protocol versions and image digests. An included prerelease forces prerelease status. It builds no images. Verify the uploaded checksum and [installation instructions](src/content/docs/hosting/self-hosting.md#self-hosting-archive). Retry a failed verification after fixing access. If a release was partially created, inspect and recover the matching assets without replacing published files. Deployment needs separate approval.
