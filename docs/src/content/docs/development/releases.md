---
title: Releases and versioning
---

A release begins with one decision per application. Which users need new software? Changing a combat rule may require only a new realm server. Changing the actions a player can send may require both the server and clients.

## Application versions

| Selector | Version source | Published software |
| --- | --- | --- |
| `client` | `apps/client/Cargo.toml` | Native installers and the browser image |
| `server` | `apps/server/Cargo.toml` | The realm image shared by all realm instances |
| `accounts` | `apps/accounts/Cargo.toml` | The Accounts image |

Use [SemVer 2.0.0](https://semver.org/spec/v2.0.0.html) for application versions. Internal crates use the workspace default. Assess every shipped application affected by shared changes. Milestones, wire versions, content releases, saves and migrations have separate lifecycles. Only the owner can authorize stable 1.0.0.

The owner accepted the independent AI evaluation of Alpha.1. The [release roadmap](https://github.com/sxmxc/termyra/blob/main/docs/roadmap.md#p8-04--alpha-beta-and-stable-release) records the findings. [P8-04](https://github.com/sxmxc/termyra/blob/main/TODO.md#p8-04--alpha-beta-and-stable-release) remains open.

The coordinated local target for both clients, the realm server and Accounts is `1.0.0-alpha.4`. Pair gameplay 37, inventory 26 and inspection 22 across clients and realms. The realm uses play release 33, save format 19 and a fresh schema starting at migration 0023. Earlier development saves require matching software or an explicit decision to start fresh. Check [service updates and saved games](/termyra/updates/#independent-updates) before replacing a component.

| Stage | Release policy |
| --- | --- |
| 1.0.0-alpha.1 | Integrated baseline and independent evaluation complete. Major feature scope is frozen. |
| 1.0.0-alpha.2 | Accepted implementation baseline for correctness, continuity and recovery. |
| 1.0.0-alpha.3 | Released with independent exploration, weighted composition and responsive inhabitants. |
| 1.0.0-alpha.4 | Separate the [RPG engine](/termyra/development/rpg-engine/) and [Dungeon Master](/termyra/authoring/dungeon-master/) libraries from Termyra’s game rules. Coordinate the incompatible realm and client update. |
| Remaining alpha | Refine combat balance, the economy, equipment, progression, companions and sustained play. |
| Remaining alpha | Deliver professional desktop-first design on both clients. Preserve compact layouts, keyboard access and accessibility. Review rendered comparisons and verify the alpha changes in independent play before beta. |
| 1.0.0-beta.x | Freeze features and content. Verify security, reliability, operations, fresh initialization, compatible updates, recovery and distribution on supported platforms. |
| Stable 1.0.0 | Complete release prerequisites, publish compatibility and upgrade commitments and preserve supported player progress. Stable publication needs explicit owner approval. |

Public commitments include documented client and server combinations, public API behavior for supported consumers, operator commands and configuration, and supported upgrades and recovery for accounts, realm identities, characters and saved progress. After 1.0 use patch for compatible corrections, minor for compatible features and content, and major for incompatible changes to those commitments. A coordinated internal protocol revision can preserve the supported upgrade contract. Assess that contract independently of protocol, save, content and migration numbers.

## Prepare a numbered prerelease

Run `just version` first. Use an exact version to start a new target. The plan for 1.0.0 goes from alpha through beta directly to stable. The tooling also supports `rc` for other release plans. Prefer numbered identifiers starting at .1. Bare `-alpha`, `-beta` and `-rc` are valid. Use lowercase, no leading zeroes or build metadata. Registry tags allow 128 characters. Realm registration allows 48 characters including any development suffix, so leave room for `.dev+g0123456789ab-dirty` on development builds.

Each row shows an independent preview. Use the actual version reported for your application when choosing the next step.

| Current server | Command | Proposed server |
| --- | --- | --- |
| 0.31.0 | `just bump all 1.0.0-alpha.1 --dry-run` | 1.0.0-alpha.1 |
| 1.0.0-alpha.3 | `just bump all 1.0.0-alpha.4 --dry-run` | 1.0.0-alpha.4 |
| 1.0.0-alpha.5 | `just bump server beta --dry-run` | 1.0.0-beta.1 |
| 1.0.0-beta.1 | `just bump server stable --dry-run` | 1.0.0 |
| 1.0.0 | `just bump server patch --dry-run` | 1.0.1 |

Here `stable` removes the suffix. Numeric increments require inputs without prerelease suffixes. Relative steps advance each selected application independently. For example, `just bump client,server prerelease --dry-run` requires both applications to be on prereleases. Exact targets can synchronize applications, skipping those already there. A downgrade, an entirely unchanged selection or any invalid component rejects the whole plan.

## Prepare the version commit

1. Run `just version`, identify affected applications, verify changes and obtain required approvals. Preview with `just bump client,server prerelease --dry-run`. The first invocation installs the pinned [bump tool](/termyra/development/commands/#just-bump-client-prerelease) outside the repository. Even previews run against a temporary Cargo workspace.
2. During authorized release preparation apply the reviewed command without `--dry-run`. Review `git diff -- apps/*/Cargo.toml Cargo.lock` for selected versions only. Run `cargo metadata --locked --no-deps --format-version=1`. Commit the reviewed release preparation separately. The disposable tool checks run with `node --test tests/versions.test.mjs`.
3. Require a clean, reviewed main revision with matching versions and passing checks. Clean matching tags identify releases in release-derived Cargo profiles (including dist) and explicit image metadata. Local debug builds stay development versions. Embedded Git status refreshes when package inputs or watched Git references change. Use `just version` or `just status` for live status. Historical short tags remain readable. Use the namespaced tags below for all new publications.

## Distribution and publication

### Check the native installers

Install the pinned cargo-dist 0.34.0. Only the client is distributed by dist. Use `dist generate` after config changes, repeat to verify stability, then `dist generate --check`, `dist plan` and `dist plan --tag termyra-client-vVERSION`. Replace VERSION with the full client manifest version. Use `dist build --artifacts=local --target=x86_64-unknown-linux-gnu` on Linux x86_64. Preserve existing target/distrib outputs first. The generated termyra-client-release.yml belongs to dist. Keep tag-namespace set to termyra-client and review generated triggers on upgrades. Precise builds compile the client package. The optional workspace source tarball is disabled to exclude deployment inputs and owner artwork. GitHub can provide its own source snapshots.

Before any public release confirm code and asset distribution rights, dependency notices, repository access, runner availability for all targets and permission for Actions to write Releases and GHCR packages with GITHUB_TOKEN. Protect main, workflow edits and release tag patterns. Review [GitHub package access](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry) and [multi-platform builds](https://docs.docker.com/build/ci/github-actions/multi-platform/). Check the selected revision is on origin/main. No publication occurs from bumping a version.

### Publish application tags

**Owner publication only.** Push the reviewed commit to main through the usual review process. Fetch tags with `git fetch origin --tags`. Confirm the Git remote, Docker context and Compose project, then preview the release.

```sh
just version
just release --dry-run
```

Review the proposed tags before running `just release` to publish. The default selects all three applications. For a coordinated subset use `just release client,server`. For one application use `just release server` or pin the expected manifest version with `just release server 1.0.0-alpha.1`. Append `--dry-run` to any selection to check it without changes. Use `--no-build` for publication alone.

The command checks clean main against live origin/main and checks selected Cargo.lock entries. It requests an atomic push of only missing annotated tags. It never pushes a branch or moves a release tag. A previously released version keeps its original commit, even when main has advanced. Bump affected versions before releasing changed code. If a push fails, run the preview again to check which tags reached origin. A retry reuses matching tags and pushes only the missing ones.

Local Docker builds start after the push and run independently of Actions. Each uses its tagged source in a temporary checkout, so unchanged applications keep their original release identity. BuildKit reuses dependency layers across revisions. The application build consumes the selected source and release metadata. Allow time and disk space for a cold build on the first run. The command verifies image version, revision and title. It updates local project image tags without replacing running containers. Repeating the command after a build failure rebuilds the selected images. It does not restart GitHub jobs. A later `just build` builds the current checkout again and can replace a release image with a development image. See [release commands](/termyra/development/commands/#just-release) and [independent updates](/termyra/updates/#independent-updates).

### Verify images and documentation

The [Application images workflow](https://github.com/sxmxc/termyra/blob/main/.github/workflows/images.yml) builds each service on native AMD64 and ARM64 runners. The web job compiles one WASM bundle on the build host for both Nginx images. Docker builds use pinned cargo-chef to cache locked dependencies separately from application code and release metadata. Only the build stages need that tool. Each service compiles its own executable. The tag workflow exports intermediate layers to mutable GHCR cache tags named buildcache-amd64, buildcache-arm64 or buildcache-web in the corresponding package. These layers can contain source. Keep secrets out of the build context. Cache tags are disposable and must never be used as application versions.

Build jobs push by digest and pass their digest files to the publication job. It checks the complete Linux platform list before assigning the version tag and verifies the resulting index. If a job fails before publication, retry the failed jobs while digest artifacts are available or rerun the full workflow. If the version exists, inspect it before any further action. The workflow refuses to replace it.

The client tag starts native distribution and the web image. The other tags each publish one service image. Use `node scripts/distribution.mjs image termyra-server-vVERSION` with the full server manifest version to preview the exact match, Dockerfile and image. Use namespaced tags such as `termyra-client-v1.0.0-alpha.1`, `termyra-server-v1.0.0-beta.2` and `termyra-accounts-v1.0.0`. The generated native workflow uses cargo-dist’s prerelease flag. [GitHub Pages](/termyra/website/#publication) publishes documentation from main independently of server packages. It selects only verified stable installer pairs. Image publication uses only the exact application version. The bundle workflow reads prerelease status from the validated versions in release.json and always disables latest. See [GitHub release behavior](https://docs.github.com/en/rest/releases/releases) and [OCI tag constraints](https://github.com/opencontainers/distribution-spec/blob/main/spec.md#pulling-manifests).

Wait for successful jobs. Link all packages to sxmxc/termyra, grant this repository Actions access and set each package public for anonymous pulls. Confirm both Linux architectures, source revision, labels and client checksums. Check compatibility including protocol versions, database migrations and matching content before selecting a bundle revision. Never reuse a tag for different bits. Retry only failed jobs on the original revision after transient failures. If an artifact exists, compare its digest and identity before proceeding. For any correction requiring different published contents, prepare a new affected version. Withhold the bundle until all components are available.

### Package the server archive

The archive contains operator tools, configuration, image references and the [hosting guides](/termyra/self-hosting/) from the packaged revision. Extract a test copy into a private empty directory and open `termyra-server/docs/deployment.md`. Follow its local links, including the certificate guide in `pki.md`. Reading these files requires no network connection. A fresh installation still needs access to the specified images.

For a local preflight on clean main with all release tags fetched, Node 24+, just, GNU tar and skopeo, run `node scripts/distribution.mjs package`. It checks the image index, architecture-specific labels and tag commits, then writes target/server-package/termyra-server-REVISION-HASH.tar.gz and its .sha256. Each ID uses 12 hex digits of the Git revision and 12 of the archive checksum. For isolated rehearsal only, `package --local PREFIX` uses locally built PREFIX-accounts:trial, PREFIX-realm:trial and PREFIX-web:trial with the same OCI metadata. These archives require those local IDs and must never be published.

After owner approval run `gh workflow run server-package.yml --ref main -f prerelease=false` or use **Actions → Self-hosting archive → Run workflow** on main. It checks anonymous GHCR reads, pins image digests and publishes a separate bundle-REVISION-HASH release. The [release notes](https://github.com/sxmxc/termyra/blob/main/.github/bundle-notes.jq) show component versions, architectures and source commits from the archived release.json. Expand the details for protocol versions and image digests. An included prerelease forces prerelease status. It builds no images. Verify the uploaded checksum and [installation instructions](/termyra/self-hosting/#self-hosting-archive). Retry a failed verification after fixing access. If a release was partially created, inspect and recover the matching assets without replacing published files. Deployment needs separate approval.

## Coordinated update and rollback

For a published server archive follow [packaged upgrades](/termyra/updates/#packaged-upgrades). For a compatible source update, rehearse these steps on a restored copy before scheduling maintenance.

1. Confirm [compatibility](/termyra/updates/#independent-updates). Record enabled realms, close traffic, drain those realms and wait for zero players. Preserve the previous images and matching content.
2. Take a [coordinated backup](/termyra/backups/#database-migrations) with the old installation. Include both volumes, `.env` and `.runtime`. Verify the snapshot before changing software.
3. Install the reviewed source while retaining the project name and configuration. Run `just build` **before** `just setup` so migrations use the new images. Then run `just up`.
4. Check `just status`, `just realm list` and the certificate fingerprints. Enable only the realms previously enabled. Verify login and saved progress before reopening traffic.

If a check fails, keep access closed. [Restore the matching software and data](/termyra/backups/#verify-recovery-and-roll-back) together. For incompatible pre-stable versions, preserve the existing installation and use [separate fresh realm data](/termyra/updates/#fresh-initialization-for-incompatible-development-builds).
