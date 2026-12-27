# Termyra engineering guide

Termyra is pre-stable. Approved product decisions supersede conflicting earlier architectural assumptions. Before adding code, decide whether to extend, simplify, replace or remove what exists. Keep each abstraction tied to a current consumer. A replacement removes superseded code, configuration, content, tests and documentation together. Historical save compatibility begins at stable 1.0.0. Before then, validate and recover current saves, reject incompatible builds with explicit reset guidance and protect existing installations. Never reset automatically.

## Environment Independence

The development environment must accommodate the application architecture. The application architecture must not be constrained by the agent's development environment.

Follow [ADR 004](docs/decisions/004-environment-independence.md) throughout. Distinguish product and architecture decisions from deployment settings, test prerequisites and execution limits. Investigate blockers, adapt isolated tooling, seek representative evidence, continue independent work and disclose gaps. Never reduce functionality, weaken security or change production architecture for sandbox permissions, dependencies, resources or platform restrictions.

Review remote clients, independent services, changed names and ports, other operating systems and operation without test infrastructure or development dependencies. Separate bind, service DNS, proxy and public addresses. Use ordinary bridge networking. Keep Mailpit optional and verify realm failures independently. Localhost is one deployment choice.

## What we are building

Players use a native terminal or a browser to explore private, seeded text adventures and meet other players in a realm community. Keep the game title configurable. Favor understandable choices, reliable outcomes and keyboard access on both clients.

One account spans official realms. After authentication the player selects an independent realm, then selects or creates a persistent character with an explicit class. Each character belongs to that realm and initially has at most one active solo adventure. The [RPG engine](docs/src/content/docs/development/rpg-engine.md) resolves actions. The [Dungeon Master](docs/src/content/docs/authoring/dungeon-master.md) composes places and responds to play. Keep both independent of the setting. Termyra’s current catalogue illustrates what authors can build. Its size, scenarios and combinations of rules do not define the engine. Disconnected or suspended adventures make no progress.

No character transfers, cross-realm trading, shared inventories or shared progression. No synchronous group adventures, continuous shared-world simulation or external AI services. A successful protocol handshake grants no account access.

## Which sources govern a change?

Follow higher-level operating instructions and the user's explicit request first. Within the repository, use each source for its own question.

| Question | Source and authority |
| --- | --- |
| How do I work here? | This guide applies throughout. Read every ancestor AGENTS.md down to each file you touch. The nearest guide refines local procedures. Cross-component changes follow all affected guides. |
| What must players experience? | [Approved requirements](docs/product/requirements.md) govern product behavior. Distinguish [implemented rules](docs/src/content/docs/reference/rules.md) from [tuning analysis](docs/product/mechanics.md). [P5 product direction](docs/product/requirements.md#dynamic-adventures-and-itemization) is complete under the owner’s conditional closure authorization. |
| Which designs are settled? | Accepted [decisions](docs/decisions/) govern architecture subject to approved product decisions. [System documentation](docs/src/content/docs/development/architecture.md) describes implementation and labels future boundaries. |
| What comes next? | [Roadmap](docs/roadmap.md) sets milestone order. [Backlog](TODO.md) owns task state, dependencies and acceptance. [Open verification](TODO.md#release-prerequisites) records evidence gaps. |
| What actually happens? | Inspect source, configuration, tests and runtime evidence. Code can contain defects and tests can encode wrong assumptions. Neither overrides approved behavior. |

Update the owning decision when superseded. In documentation-only work, identify runtime conflicts explicitly without enshrining them as requirements. If code violates a clear requirement, treat it as a defect. If binding sources conflict or a choice would change product behavior, security, architecture or scope beyond authorization, surface the conflict and ask for the specific decision. Continue independent work. Never settle a conflict by silently changing a requirement or test.

## Development workflow

- Read all applicable ancestor and scoped instructions, [release prerequisites](TODO.md#release-prerequisites), active roadmap, dependencies, relevant decisions, requirements and source. Check branch, status, tracked and staged diffs, untracked work and relevant ignored state. Preserve user edits. Do not resume outstanding work automatically.
- Define the bounded outcome, failure cases, prerequisites and evidence. Trace callers and tests. Fix related structural issues and record unrelated debt with the affected path, remedy and verification. Ask before changing approved behavior, security, infrastructure, mechanics or scope.
- Deliver working paths across affected layers. Keep fixtures outside production. Use original content under owner direction, shared validation and versioned definitions per [ADR 002](docs/decisions/002-content.md). Avoid speculative dependencies and workarounds.

## Repository map and boundaries

| Location | Ownership and placement |
| --- | --- |
| [Accounts](apps/accounts/AGENTS.md) | Global account services and private SMTP delivery. |
| [Server](apps/server/AGENTS.md) | Tokio/Axum HTTP and WebSockets, realm startup, SQLx and tracing. Unit tests in src and PostgreSQL integration in apps/server/tests. |
| [Shared client](apps/client/AGENTS.md) | Rust controllers, Ratatui views and inline tests for both targets, Crossterm and native lifecycle, WASM bindings. |
| [Web](apps/web/AGENTS.md) | Ratzilla platform integration and independent static image. Shared player code lives in apps/client. |
| [RPG](crates/rpg/AGENTS.md) | Independent mechanical resolution, combat, inventory and parties. |
| [Dungeon Master](crates/dungeon-master/AGENTS.md) | World composition, spatial generation, interactions, population and responses. Depends on RPG. |
| [Termyra game](crates/game/AGENTS.md) | Authoritative commands and policy, characters, campaigns, progression, equipment, economy, dialogue and settlement. Uses both libraries. |
| [Content loader](crates/content/AGENTS.md) | Rust discovery, validation, compatibility and integration tests in crates/content/tests. |
| [Authored content](content/AGENTS.md) | Identities, narrative, relationships and configurable gameplay data. |
| [Game types](crates/game-types/AGENTS.md) | Shared semantic inputs and facts. |
| [Transport](crates/transport/AGENTS.md) | Verified private connections and peer metadata. |
| [Integration tests](tests/) | Disposable service harnesses, native PTY and browser journeys under tests/e2e/system. |
| [Protocol](crates/protocol/AGENTS.md) | Rust wire models and tests used directly on both targets. |
| [Realm examples](config/realms/) and [migrations](migrations/) | Operator settings and ordered PostgreSQL schema changes. [Compose](compose.yaml) defines application services. Small overrides independently select Mailpit, loopback database access and HTTP publication. |
| [Scripts](scripts/) and [CI](.github/workflows/check.yml) | Node setup, launch and verification from the root Cargo workspace. scripts/web.mjs packages the browser build. |

- **Authority.** Clients capture input, manage preferences and connections, and render events. Never calculate authoritative combat, rewards or permissions in a client. Keep presentation out of domain logic.
- **Accounts and realms.** Global account code owns authentication, directory and realm authorization. Realm code owns characters, adventures, rules and social state. Keep these responsibilities separate in separate account and realm databases. Never send account passwords to realms. Derive owner from the authenticated session and realm from trusted server configuration.
- **Persistence.** Map records explicitly to domain and public types. Never expose database rows directly or use wire types as default database models. Keep SQL at the server boundary.
- **Simulation.** Keep the headless game responsible for accepting commands and returning state and structured events. Neither reusable crate depends on game types, content or services. RPG never depends on the Dungeon Master. No SQLx, Axum, sockets, files, authentication, rendering, system clock or mutable globals. Keep chat and presence outside simulation.
- **Content.** Keep authored definitions and validation separate from generation and rules. Load and version content outside the engine. Pass validated data into simulation. Never branch gameplay logic on rendered English, narrative wording or individual authored IDs.

Start with cohesive modules. Split when responsibilities change independently or a dependency boundary needs enforcement. Add a crate only with meaningful behavior and tests. Give substantial new components scoped instructions when introduced.

## Configuration ownership

Treat configuration as an operator interface. Keep .env.example accurate and document current settings. Preserve secrets, backups, user choices and deployment data. Verify read-only validation and repeated setup. Keep private implementation details out of operator settings. Keep realm identities independent of gameplay rulesets. Adding realms must require configuration only, without application source changes.

## Workspace hygiene

These rules apply to tracked and ignored paths. A clean Git status is insufficient.

- Reserve docs/node_modules, docs/.astro and docs/dist for optional documentation tooling, docs/src/content/docs/generated for reference Markdown, target for Cargo, .runtime for application state and local proxy settings, .venv for declared Python packages, apps/web/dist for packaged assets, artifacts/review for generated comparisons, artifacts/playtest for preserved independent evidence and backups for operator recovery. See [development](docs/src/content/docs/development/setup.md).
- Use private OS temporary directories for scripts, transient logs, test copies, credentials and certificates. Prefer direct output. Never accumulate numbered outputs or install unrelated tools in the checkout. Use scoped cleanup on success, failure and interruption. Inspect ownership before removing leftovers. Never follow symlinks out of managed paths or infer ownership from names.
- Keep reusable commands in scripts, helpers under scripts/lib and test implementations in tests or their component. Reuse tests/support and tests/e2e/system. Keep just out of runtime images.

## Implementation standards

- Name domain concepts and units precisely. Keep functions focused on one operation. Split code when unrelated state, branching or effects obscure invariants or independent testing. Use judgment rather than length quotas.
- Model valid states explicitly. Validate configuration once, reject unknown fields and explain limits. Document public contracts, failure modes and non-obvious invariants. Remove dead paths, unused options, duplicate logic and wrappers without a purpose.
- **Rust.** Borrow when practical, justify hot-path clones and allocations, use distinct identifiers where mix-ups matter, and match enums exhaustively. Use typed domain errors when callers must distinguish outcomes. Propagate recoverable errors with context. Avoid panics, unchecked unwraps and silent failures. Use rustfmt and Clippy on affected Rust surfaces. Never suppress lints broadly. Justify narrow exceptions. Workspace unsafe code is forbidden. Any proposed exception needs a demonstrated need, reviewed safety invariant and verification before changing policy.
- **Browser adapter.** Use safe DOM APIs, semantic controls and deterministic listener cleanup. Follow [ADR 008](docs/decisions/008-unified-client.md) for shared Rust screens and platform boundaries.
- **Dependencies.** Inspect manifests and existing capabilities first. Check maintenance, license, security, toolchain compatibility and cost. Explain consequential additions. Keep Cargo.lock and wasm-bindgen tool versions synchronized. Remove obsolete dependencies and avoid unrelated upgrades or large frameworks for small tasks.

## Clients

Follow [ADR 008](docs/decisions/008-unified-client.md), [interface conventions](docs/src/content/docs/development/client.md) and [approved gameplay design](docs/design/interface.md). Keep reference assets unchanged and outside releases. Share Rust controllers, rendering and semantic actions. Protect typing, visible keyboard focus, drafts, selection, scroll, hierarchy and resize recovery. Keep lifecycle actions behind Manage with safe cancellation. Test real clients where affected. Respect owner approval gates for future mechanics and visual checkpoints.

## Security and durable state

Read [security and persistence](docs/src/content/docs/development/security.md) when changing trust boundaries, configuration, storage or logging.

- **Network boundaries.** Treat network data as hostile. Validate type, length, state and origin. Bound rates and resources. Reject terminal controls and unsafe HTML. Return safe errors. Never commit or log credentials, tokens or raw private messages. Limit host publication of unauthenticated development services to loopback. Use explicit private listeners within trusted service networks.
- **Realm rules.** Persist stable identity and a named version. Normal supports recovery. Hardcore death is permanent with memorial archival and slot release. Reject unknown versions and contradictory flags. Reject incompatible data without modifying it. Pin each adventure to its ruleset version.
- **Storage.** Use versioned migrations, parameterized SQL, constraints and disposable test databases. Preserve existing data. Never discard a volume or reset a schema to bypass migration failures.
- **With accounts and gameplay.** Require protected transport, established password hashing, session expiry and revocation. Authorize every operation by realm and owner. Serialize concurrent mutations, reject replay and apply progression, rewards and history exactly once in a transaction. Commit before acknowledging durability.

## Commit messages

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/) for every new commit. Write a short subject in the form `type: description` or `type(scope): description`. Use `feat` for features, `fix` for bug fixes and a suitable type such as `docs`, `test`, `ci` or `refactor` for other changes. For example, `test(e2e): pace automated expedition turns`.

Mark breaking changes with `!` before the colon or a `BREAKING CHANGE: description` footer. Separate optional bodies and footers with a blank line. Keep application version decisions and release authorization separate from commit formatting.

## Application releases

After authorized changes identify all affected applications, including effects from internal libraries. Assess [SemVer impact](docs/src/content/docs/development/releases.md#application-versions), verify focused paths and obtain required owner approval. Use `just version` and preview `just bump` before applying authorized increments at release preparation or milestone closure. Commit selected manifests with Cargo.lock. Avoid per-checkpoint bumps. Client and browser share one version. Accounts and realms advance independently. Preserve protocol, content, migration and save identities unless each independently needs change. Use the [release handoff](docs/src/content/docs/development/releases.md) for the current coordinated target. Require separate authorization for 1.0, tagging, publication and deployment.

## Protocol evolution

Rust owns versioned semantic JSON. Never send canonical ANSI or hand-edit generated account requests. Check compatibility in both directions. Reject unsupported versions explicitly. Respect byte limits and validate at runtime. For request messages define stable error codes, correlation IDs and retry semantics. Correlation alone cannot prevent duplicate effects.

## Core system invariants

The following invariants must be preserved across all development.

- A character belongs to exactly one realm and account.
- A character cannot simultaneously participate in multiple active
  adventures.
- A realm retains its named ruleset and version unless explicitly migrated.
- A deceased Hardcore character cannot return to active gameplay.
- A disconnected or suspended adventure cannot advance.
- A gameplay mutation applies atomically, including all associated state,
  history and reward changes, or leaves the prior state intact.
- An adventure outcome cannot award rewards more than once.
- A rejected gameplay command cannot partially mutate game state.
- Retrying the same accepted request cannot duplicate its effects.
- Cosmetic randomness cannot alter simulation outcomes.
- Only the server determines authoritative game outcomes.
- Each private adventure is isolated. Commands can affect only the
  adventure authorized for the account, realm and character.
- Social activity cannot advance adventure time.
- A successfully acknowledged durable operation must survive
  process restart.
- Equivalent simulation inputs must produce equivalent outcomes
  under compatible engine, content and ruleset versions.

Add automated tests for each invariant as its system is implemented.
Exercise rejected commands, concurrent retries and restart recovery where
applicable. Compare state before and after rejection, including RNG state.

Treat violations of established invariants as correctness defects.

## Simulation and scale

- Preserve seed, RNG algorithm and state, initial state, ordered commands and compatible engine, content and ruleset versions. Separate cosmetic draws. Test identical headless replay across save and resume.
- Validate dice syntax, bound quantities and sides, and check arithmetic. Explain consequences. Validate generated objectives for solvability and provide alternatives to unavoidable failed checks. Never invent progression or silently change approved balance.
- Scale through independently deployable realms and action-driven simulation. Bound channels, queues, histories, timeouts and tasks. Preserve backpressure. Give each resource an owner, cancellation path and shutdown behavior. Avoid blocking Tokio workers, locks across awaits, global contention, needless database trips and unnecessary per-connection workers.
- Measure before optimizing. Benchmark material changes under representative load. Redis, brokers, Kubernetes and microservice decomposition require demonstrated need and an explicit architecture decision.

## Deployment

Just recipes are the supported operator interface. Resolve one installation from .env and preserve setup, startup, upgrades and targeted rebuilds. Validate only prerequisites for the requested action. Backups and diagnostics must work during unrelated configuration failures. Keep internal steps automatic. Require explicit justification and owner approval for new deployment architecture or operator credentials. Verify changed paths proportionately.

Follow [ADR 005](docs/decisions/005-deployment.md) and [ADR 007](docs/decisions/007-realm-provisioning.md). Keep services independently replaceable, private TLS verified, database names checked and credentials scoped. Separate enrollment from instance and player leases, permanent IDs from slugs and operator signing state from services. Preserve both trust domains, populated databases, backups and .env choices. Verify fresh initialization and compatible restoration in isolation. Notify the owner before interrupting a working installation.

## Verification matrix

Normally use `just check` while editing and `just verify changed` before completion. The latter includes static checks for any nonempty selection. Avoid repeating identical checks on unchanged inputs. Inspect `just verify changed --dry-run` and add direct gameplay, deployment, documentation, security, migration or diagnostic evidence where warranted. Use [comprehensive verification](docs/src/content/docs/development/testing.md#change-verification) for broad changes, releases and explicit requests.

Select the smallest [checks](docs/src/content/docs/development/testing.md) for the changed behavior. T0 static, T1 behavior, T2 boundaries, T3 clients and T4 infrastructure are independent. Reuse existing coverage and test enduring guarantees. Keep one-off diagnostics in private OS temporary directories. Avoid unnecessary dependencies. Use preview, capture and review for the canonical gallery. Gameplay and visual acceptance require owner review.

Never verify against a working installation. Use owned disposable projects for mutations including setup, mail, sessions, migrations, restarts and outages. Validate selectors, endpoints, ports, mounts, images and cleanup ownership before starting. Fail closed on uncertainty. Preserve developer data, credentials, CA, inbox and availability.

Run broad checks once when justified. Record revision, timing and limitations. Rerun only failed or invalidated evidence. Investigate flakes. Preserve CI, security, persistence, isolation and deployment coverage. Exercise real boundaries. Never weaken assertions, mock the subject or claim runtime evidence from a build.

## Documentation maintenance

Follow [wiki maintenance](docs/src/content/docs/website.md). Use ordinary Starlight Markdown for public guides. The hosting articles also ship offline. Keep engineering notes, campaign designs and answers outside the collection. Generate references from the validated Rust catalogue with `just docs-build`. Never edit generated pages or derive mechanics in the wiki. Select screenshots from disposable connected journeys, crop private identifiers and inspect numbered legends at desktop and mobile sizes.

Follow [documentation ownership](docs/README.md). Update the guide that owns the behavior. Keep public instructions in Starlight, internal canon in narrative design and historical decisions in ADRs. Describe player-visible rules and operational consequences there. Link from other guides. Keep implementation history in Git, completed work out of the active backlog and actionable verification gaps in TODO. Avoid per-assignment reports. Preserve approvals and unique evidence.

## Completion

Review architecture, environment independence, security, data integrity, client parity, maintainability and failure recovery. Inspect the full diff, staged changes, new files and ignored outputs. Remove task-owned scratch. Update command help, [script reference](docs/src/content/docs/development/commands.md), setup, development, deployment, configuration, design and player documentation with affected behavior. Run just check for links, formatting and recipe coverage. Update TODO only when outstanding work changes. Report unverified requirements explicitly. Respect branch and commit instructions. Never push or deploy without authorization.

Keep NPC dialogue in [native Dramaturge YAML](docs/src/content/docs/authoring/dialogue.md). Use its graph and runtime directly. Query game facts through host hooks and commit gameplay effects with the accepted command.

## Specialist delegation

Use the configured [specialists](.codex/agents/) proportionately. Handle typos directly. The coordinator owns scope, architecture, shared interfaces, integration, decisions, verification and reporting. Agree on constraints and disjoint writes before parallel work, especially around manifests, protocol and shared types. Specialists trace existing behavior and root causes, follow component guides, reuse authoritative logic, preserve unrelated edits and test outcomes. Return boundary questions to the coordinator without recursive delegation.

| Agent | Responsibility |
| --- | --- |
| `client_developer` | Shared terminal game client and user experience developer. |
| `code_reviewer` | Independent senior engineering reviewer. |
| `content_developer` | Data-driven gameplay content and catalogue developer. |
| `engine_developer` | Gameplay systems and simulation developer. |
| `infrastructure_developer` | Deployment, operations, build and release engineering specialist. |
| `narrative_continuity` | Establish canon and route constraints before writing or audit completed scenes for contradictions. Read only. |
| `narrative_editor` | Independently edit assigned scenes for voice, clarity, choice and reading flow while preserving gameplay. |
| `narrative_reviewer` | Review a playable route independently as a newcomer before investigating its design or implementation. Read only. |
| `narrative_writer` | Author complete playable scenes, dialogue and consequences within an explicitly assigned narrative scope. |
| `playtester` | Independent gameplay, usability and player experience evaluator. |
| `server_developer` | Accounts, realm services, persistence and network application developer. |
| `technical_writer` | Professional technical writer and documentation information designer. |

Assign substantial work to the relevant specialists. Normally include independent code review before completion and real playtesting for substantial player-facing work. Resolve confirmed defects in scope. Keep preferences optional and avoid repeated review gates. Report unavailable roles. Use a read-only parent for enforced review isolation and authorize only disposable evidence for playtesting.

## Narrative work

Aim for a personable, experienced tabletop game master. Ground dark fantasy in ordinary work, companionship, warmth and dry humour. Let distinct people and cultures pursue their own ends amid supernatural discovery, danger and horror. Use clear language that fits the setting. Give the player a history and meaningful choices while leaving personality and judgment open. Judge enjoyment as well as correctness.

Use [narrative design](docs/design/narrative/README.md) for canon and creative direction. Check proposed staging against [authored play](content/play/), [mechanics](docs/src/content/docs/reference/rules.md) and the engine. Compare relevant creation passages, [illustrations](apps/client/assets/illustrations.json), [shared views](apps/client/src/accounts/view/gameplay/) and [public articles](docs/src/content/docs/world/). Surface discrepancies. Neither a defect nor a proposal establishes canon.

For substantial narrative work, delegate in order to the [project agents](.codex/agents/). Use actual named executions and disclose unavailable roles. Never present a self-review as independent.

1. Ask `narrative_continuity` for sourced constraints and route conflicts. Recheck complex branches or staging after edits as needed.
2. Give `narrative_writer` the assigned resources, constraints and approved direction.
3. Have `narrative_editor` read independently and edit the assigned scenes.
4. Give `narrative_reviewer` a fresh context with the playable route and starting state. Withhold explanations and prior findings until after the first impression.

The coordinator owns campaign direction, recurring cast assignments, integration, conflict resolution and verification across chapters. Give reviewers a fresh context and let them choose their own route. Use the full sequence for a campaign rewrite and direct edits for typos. Parallelize independent work only with disjoint writes. Resolve substantive findings and finish when the work is ready.

Codex inherits the parent sandbox. For enforced read-only continuity and review, delegate from `codex --sandbox read-only`. Use `codex --sandbox workspace-write` for authorized writing and editing. In a writable session the no-edit instructions alone cannot enforce isolation.
