# Engineering guide for the terminal RPG

## Environment Independence

The development environment must accommodate the application architecture. The application architecture must not be constrained by the agent's development environment.

Follow [ADR 004](docs/decisions/004-environment-independence.md) throughout. Distinguish product and architecture decisions from deployment settings, test prerequisites and execution limits. Investigate blockers, adapt isolated tooling, seek representative evidence, continue independent work and disclose gaps. Never reduce functionality, weaken security or change production architecture for sandbox permissions, dependencies, resources or platform restrictions.

Review remote clients, independent services, changed names and ports, other operating systems and operation without test infrastructure or development dependencies. Separate bind, service DNS, proxy and public addresses. Use ordinary bridge networking. Keep Mailpit optional and verify realm failures independently. Localhost is one deployment choice.

## What we are building

Players use a native terminal or a browser to explore private, seeded text adventures and meet other players in a realm community. Keep the game title configurable. Favor understandable choices, reliable outcomes and keyboard access on both clients.

One account spans official realms. After authentication the player selects an independent realm, then selects or creates a persistent character with an explicit class. Each character belongs to that realm and initially has at most one active solo adventure. The server's rule-based game master combines authored content, procedural generation and player commands. Disconnected or suspended adventures make no progress.

No character transfers, cross-realm trading, shared inventories or shared progression. No synchronous group adventures, continuous shared-world simulation or external AI services. A successful protocol handshake grants no account access.

## Which sources govern a change?

Follow higher-level operating instructions and the user's explicit request first. Within the repository, use each source for its own question.

| Question | Source and authority |
| --- | --- |
| How do I work here? | This guide applies throughout. Read every ancestor AGENTS.md down to each file you touch. The nearest guide refines local procedures. Cross-component changes follow all affected guides. |
| What must players experience? | [Approved requirements](docs/product/requirements.md) govern product behavior. [Mechanics](docs/product/mechanics.md) are proposals pending explicit approval. |
| Which designs are settled? | Accepted [decisions](docs/decisions/) govern architecture until explicitly superseded. [System documentation](docs/architecture/system.md) describes implementation and labels future boundaries. |
| What comes next? | [Roadmap](docs/roadmap.md) sets milestone order. [Backlog](TODO.md) owns task state, dependencies and acceptance. [Handoff](docs/handoff.md) is a snapshot to verify. |
| What actually happens? | Inspect source, configuration, tests and runtime evidence. Code can contain defects and tests can encode wrong assumptions. Neither overrides approved behavior. |

Correct stale descriptions against verified behavior. If code violates a clear requirement, treat it as a defect. If binding sources conflict or a choice would change product behavior, security, architecture or scope beyond authorization, surface the conflict and ask for the specific decision. Continue independent work. Never settle a conflict by silently changing a requirement or test.

## Start every session

1. Read this guide and applicable scoped instructions. Recheck scope when adding files.
2. Read the current handoff.
3. Review the active roadmap milestone and backlog dependencies.
4. Run `git status --short --branch`, `git diff` and `git diff --cached`.
5. Identify user edits and untracked work. Preserve them and isolate your changes.
6. Read relevant product requirements, decisions and architecture. Consult proposals only for related design work.
7. Trace the affected implementation, callers, tests and verification scripts.
8. Check important handoff claims against the checkout. Reproduce suspected defects or run a targeted baseline where useful.
9. State the objective, observable acceptance criteria, failure cases and prerequisites.
10. Choose a bounded plan and checks. Do not resume a handoff task automatically.

## Select and deliver one verifiable increment

1. **Prioritize.** Handle the explicit request first. Otherwise choose the highest-priority unblocked item in milestone order. Verify prerequisites. Split large items into independently testable outcomes with stable IDs.
2. **Design.** Identify the authority, state transitions, trust boundaries and affected clients. Make routine implementation choices autonomously. Seek clarification before adding new mechanics, infrastructure or consequential dependencies outside the agreed design.
3. **Implement.** Deliver a working path through the affected layers. Avoid speculative scaffolding. Fix defects required for acceptance and record unrelated findings separately.
4. **Test.** Exercise success, rejection, interruption and retry where applicable. Investigate failures, distinguish baseline issues from regressions, fix causes and rerun affected checks.
5. **Review.** Apply the environment independence review proportionally and identify test assumptions leaking into runtime behavior. Compare actual behavior with acceptance criteria. Inspect compatibility, security, data integrity and both client experiences. Finish with the completion workflow below.

For blocked work, record the blocker, evidence and condition for resuming in TODO.md. Continue useful independent work within scope. For debt, name the affected path, consequence, remedy and verification. Explain temporary compromises and their removal condition. Avoid unexplained TODOs, production bypasses, disabled checks and speculative rewrites. Characterize existing behavior before risky refactors.

## Production-oriented incremental development

Build the intended game in working increments. Implement missing foundations or record the dependency. Never ship guest bypasses, fake services, temporary persistence, demonstration protocols, hardcoded adventures or client adjudication. Keep test doubles and neutral fixtures isolated from production paths.

Implement original game content and systems under the owner’s creative direction. Provide tools, schemas, validation and documentation so the owner can independently extend content within existing mechanics. Route authored and seeded layouts through the same construction, validation and runtime contracts. Keep immutable definitions separate from mutable state. Follow [ADR 002](docs/decisions/002-content.md).

## Repository map and boundaries

| Location | Ownership and placement |
| --- | --- |
| [Accounts](crates/accounts/AGENTS.md) | Global account services and private SMTP delivery. |
| [Server](apps/server/AGENTS.md) | Tokio/Axum HTTP and WebSockets, realm startup, SQLx and tracing. Tests in apps/server/src/tests.rs. |
| [CLI](apps/cli/AGENTS.md) | Ratatui/Crossterm input, connection and rendering. Inline Rust tests in apps/cli/src/main.rs. |
| [Web](apps/web/AGENTS.md) | Ratzilla platform integration and independent static image. Shared player code lives in apps/cli. |
| [Protocol](crates/protocol/AGENTS.md) | Rust wire models and tests used directly on both targets. |
| [Realm examples](config/realms/) and [migrations](migrations/) | Operator settings and ordered PostgreSQL schema changes. [Compose](compose.yaml) defines application services. [Development overrides](compose.dev.yaml) add Mailpit and loopback database access. |
| [Scripts](scripts/) and [CI](.github/workflows/check.yml) | Node setup, launch and verification from the root Cargo workspace. scripts/web.mjs packages the browser build. |

- **Authority.** Clients capture input, manage preferences and connections, and render events. Never calculate authoritative combat, rewards or permissions in a client. Keep presentation out of domain logic.
- **Accounts and realms.** Global account code owns authentication, directory and realm authorization. Realm code owns characters, adventures, rules and social state. Keep these responsibilities separate in separate account and realm databases. Never send account passwords to realms. Derive owner from the authenticated session and realm from trusted server configuration.
- **Persistence.** Map records explicitly to domain and public types. Never expose database rows directly or use wire types as default database models. Keep SQL at the server boundary.
- **Engine.** Use a headless Rust library accepting validated commands and returning state and structured events. No SQLx, Axum, sockets, files, authentication, rendering, system clock or mutable globals. Keep chat and presence outside simulation.
- **Content.** Keep authored definitions and validation separate from generation and rules. Load and version content outside the engine. Pass validated data into simulation.

Start with cohesive modules. Split when responsibilities change independently or a dependency boundary needs enforcement. Add a crate only with meaningful behavior and tests. Give substantial new components scoped instructions when introduced.

## Configuration ownership

Treat configuration as an operator interface. Keep .env.example accurate and migrate existing development configuration when its schema evolves. Preserve secrets, backups, user choices and deployment data. Verify read-only validation and repeated setup. Separate private implementation details from public settings and base deployment from optional development services. Keep realm identities independent of gameplay rulesets. Adding realms must require configuration only, without application source changes.

## Development tooling

Keep one ignored root .env and a tracked .env.example. Scope credentials to the consuming service in native and Compose launches. Preserve and verify existing values during migrations. Keep game configuration in versioned files. Avoid new root configuration files.

Review existing setup, dev and check commands before extending tooling. Keep commands stable and documented, helpers in scripts/lib and test implementations outside scripts. Keep component tests with their owners. Reuse tests/e2e/system and tests/support for cross-service flows instead of adding one-off runners. Justify new tooling languages. Put captures and generated build artifacts under ignored target, except reviewed Rust account requests.

## Deployment independence and environment constraints

The development environment must accommodate the application
architecture. The application architecture must not be constrained
by the agent's development environment.

This is a permanent project-wide engineering requirement.

The application must remain suitable for deployment and operation
outside the environment in which it was developed.

Development agents must distinguish between:

- Product requirements.
- Architectural requirements.
- Deployment configuration.
- Local development conveniences.
- Automated testing requirements.
- Limitations of the current execution environment.

A limitation of the current development or execution environment
does not establish a product or architectural requirement.

### Environment independence

Do not assume:

- Clients and servers run on the same machine.
- Application services run on the same machine.
- Development occurs on localhost.
- A particular operating system is available.
- A graphical environment is available.
- A particular filesystem layout exists.
- A particular shell is installed.
- Services use predetermined ports.
- Development dependencies exist in production.
- The agent's permissions represent deployment permissions.
- The agent's network restrictions represent production networking.
- The agent's available resources represent production capacity.

### Handling environment limitations

When an execution environment prevents implementation or
verification of an approved requirement:

1. Identify the actual limitation.
2. Determine whether it affects the product or only the current
   development environment.
3. Adapt development tooling, test fixtures or isolated test
   infrastructure where appropriate.
4. Preserve the intended application architecture.
5. Verify through an alternative representative environment
   where possible.
6. Continue independent work.
7. Report any remaining verification gap explicitly.

Never silently weaken, replace or redefine an approved requirement
to accommodate environment limitations.

### Prohibited architectural workarounds

Do not:

- Hardcode localhost to satisfy local connectivity tests.
- Couple independent services through shared network namespaces
  solely for testing convenience.
- Introduce production dependencies on development utilities.
- Disable TLS certificate verification to make tests pass.
- Relax authentication or authorization for development convenience.
- Replace required persistence with temporary in-memory storage.
- Embed machine-specific filesystem paths.
- Introduce application behavior solely to accommodate test harnesses.
- Require production deployment to replicate the CI environment.
- Restrict supported platforms to those available to the agent.
- Change application contracts to avoid testing difficulties.
- Reduce required functionality because runtime verification is
  unavailable.

Development-specific tooling, fixtures and configuration must remain
isolated from normal product behavior.

### Architectural exception policy

If an environment limitation exposes a genuine architectural problem,
document the problem, explain the trade-offs and propose a resolution.

Do not independently introduce a consequential architectural
compromise solely to unblock local implementation or verification.

An unverified requirement must remain explicitly unverified.

A passing test achieved by violating an architectural requirement
does not constitute successful verification.

## Environment independence review

For changes affecting runtime behavior, infrastructure, networking,
deployment, configuration or platform compatibility, evaluate:

- Would this implementation work on a different machine?
- Would it work if the client and server were on separate networks?
- Would it work if the service hostname changed?
- Would it work with a different configured port?
- Would it work without development-only dependencies?
- Would it work outside the agent's current execution environment?
- Have any testing requirements leaked into application behavior?
- Have any security requirements been weakened for convenience?
- Have any machine-specific assumptions been introduced?
- Does the implementation preserve the approved deployment model?

Address discovered violations before marking the task complete.

Apply relevant questions proportionally to the change.

Do not introduce unnecessary architecture solely to satisfy
hypothetical deployment scenarios outside the approved product scope.

## Implementation standards

- Name domain concepts and units precisely. Keep functions focused on one operation. Split code when unrelated state, branching or effects obscure invariants or independent testing. Use judgment rather than length quotas.
- Model valid states explicitly. Validate configuration once, reject unknown fields and explain limits. Document public contracts, failure modes and non-obvious invariants. Remove dead paths, unused options, duplicate logic and wrappers without a purpose.
- **Rust.** Borrow when practical, justify hot-path clones and allocations, use distinct identifiers where mix-ups matter, and match enums exhaustively. Use typed domain errors when callers must distinguish outcomes. Propagate recoverable errors with context. Avoid panics, unchecked unwraps and silent failures. Use rustfmt and Clippy on affected Rust surfaces. Never suppress lints broadly. Justify narrow exceptions. Workspace unsafe code is forbidden. Any proposed exception needs a demonstrated need, reviewed safety invariant and verification before changing policy.
- **Browser adapter.** Use safe DOM APIs, semantic controls and deterministic listener cleanup. Follow [ADR 008](docs/decisions/008-unified-client.md) for shared Rust screens and platform boundaries.
- **Dependencies.** Inspect manifests and existing capabilities first. Check maintenance, license, security, toolchain compatibility and cost. Explain consequential additions. Keep Cargo.lock and wasm-bindgen tool versions synchronized. Remove obsolete dependencies and avoid unrelated upgrades or large frameworks for small tasks.

## Client experience and interaction quality

The world is fantasy. The interface is a terminal. Follow the
[player interface standards](docs/engineering/interface.md) for the compact
header, active workspace and contextual footer. Use alignment and interaction
to establish hierarchy. Keep mnemonics uppercase, preserve ordinary typing and
show only authoritative identity and connection state. Artwork is optional. Keep developer diagnostics separate.

Ship core behavior on both clients with consistent terminology. Use native
terminal conventions and semantic browser controls where each fits best.

Make the following qualities easy to verify in each view.

- Information density appropriate to a terminal RPG.
- Clear visual hierarchy.
- Consistent spacing and alignment.
- Predictable keyboard navigation.
- Immediate and understandable feedback.
- Discoverability of available actions.
- Preservation of drafts, focus and scroll position during updates and resizing.
- Distinct status, output and input areas with visible focus and readable contrast.
- Textual cues for information conveyed by color.
- Minimal unnecessary interaction.
- Readable narrative and mechanical information.
- Efficient navigation between frequently used features.

Give every screen a clear purpose and show only working actions. Avoid these patterns.

- Generic SaaS or administrative dashboards.
- Marketing-style landing pages.
- Excessively rounded containers.
- Oversized controls.
- Unnecessary explanatory subtitles.
- Repeating information across multiple interface regions.
- Decorative technical information.
- Excessive borders and panels.
- Artificial loading sequences.
- Fake activity and placeholder statistics.
- Unnecessary confirmation prompts.
- Design decisions justified solely by visual novelty.

Evaluate interface changes at runtime.

For significant changes, exercise the keyboard flow in the running client.
Where practical, capture and inspect representative browser screenshots or
terminal output at common and narrow sizes.

Verify that the interface remains usable when content is unusually
long, empty, unavailable, loading or interrupted.

## Security and durable state

Read [security and persistence](docs/engineering/security.md) when changing trust boundaries, configuration, storage or logging.

- **Network boundaries.** Treat network data as hostile. Validate type, length, state and origin. Bound rates and resources. Reject terminal controls and unsafe HTML. Return safe errors. Never commit or log credentials, tokens or raw private messages. Limit host publication of unauthenticated development services to loopback. Use explicit private listeners within trusted service networks.
- **Realm rules.** Persist stable identity and a named version. Normal supports recovery. Hardcore death is permanent with memorial archival and slot release. Reject unknown versions and contradictory flags. Require explicit migration for incompatible changes. Pin each adventure to its ruleset version.
- **Storage.** Use versioned migrations, parameterized SQL, constraints and disposable test databases. Preserve existing data. Never discard a volume or reset a schema to bypass migration failures.
- **With accounts and gameplay.** Require protected transport, established password hashing, session expiry and revocation. Authorize every operation by realm and owner. Serialize concurrent mutations, reject replay and apply progression, rewards and history exactly once in a transaction. Commit before acknowledging durability.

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

## Maintainability and continuous improvement

Every implementation task includes responsibility for the quality
of the affected code.

Before extending an existing component, evaluate whether its current
structure can reasonably accommodate the change.

Keep Rust `main.rs` and browser entry points focused
on initialization, composition and lifecycle. Move application logic into
cohesive, independently testable modules as it grows.

Check for these signs of strain before extending code.

- Growing modules with unrelated responsibilities.
- Excessive nesting and branching.
- Repeated domain logic.
- Duplicated validation.
- State transitions obscured by loosely related flags or scattered updates.
- Excessive coupling between components.
- Functions mixing domain logic, persistence and presentation.
- Increasingly complicated initialization and shutdown paths.
- Tests requiring disproportionate setup.
- Public interfaces exposing implementation details.

Address structural problems directly related to the current task
when doing so improves the implementation without introducing
unnecessary scope.

Record unrelated structural problems as actionable technical debt.

Do not repeatedly extend a poorly structured implementation simply
because it already exists.

Avoid artificial file-size and function-length quotas. Evaluate
complexity, cohesion, ownership and testability.

Completion of acceptance criteria does not excuse avoidable
technical debt or poor implementation quality.

## Proportionality

Apply engineering processes proportionally to the change.

Small, localized corrections should not require extensive planning,
new architecture documents or unrelated verification.

Do not introduce documentation, abstractions, configuration options,
dependencies, infrastructure or additional development tooling without
a demonstrated purpose.

Do not spend entire development sessions reorganizing project
documentation when working functionality can be delivered.

Maintain existing documentation as part of development.

Prefer meaningful implementation progress over administrative activity.

## Verification matrix

From the root choose the smallest evidence covering the change under [verification procedures](docs/testing/checks.md). T0 checks edited surfaces, T1 tests behavior, T2 exercises affected boundaries, T3 covers substantial client journeys and T4 proves infrastructure guarantees. These are independent choices. Filter by test name, crate, view and risk. Check generated contracts and affected consumers together. Exercise affected security, migration and failure guarantees. Keep engine and content checks service-free.

Never verify against a working installation. Use owned disposable projects for mutations including setup, mail, sessions, migrations, restarts and outages. Validate selectors, endpoints, ports, mounts, images and cleanup ownership before starting. Fail closed on uncertainty. Preserve developer data, credentials, CA, inbox and availability.

Record which revisions checks cover and timings when available. Batch broad checks once when justified. After a fix rerun failures and invalidated evidence only. Investigate flakes. Skip unchanged suites at commit and handoff. Review relevant dimensions separately from functional tests. Reserve full galleries for explicit review or redesign. Preserve mandatory CI coverage.

Unit tests isolate rules. Integration tests exercise real boundaries. Preserve meaningful integration coverage. Add regression coverage for defects where practical. Never mock the subject, weaken assertions just to pass, remove tests to hide failures or substitute test counts or compilation for observed behavior. Report blocked checks with the command, blocker, remaining uncertainty and checks that did run.

## Documentation and repository care

Keep setup in README, enduring workflow here, local pitfalls in scoped guides and detailed procedures in engineering or testing references. Update requirements only for approved changes, architecture for actual behavior and decisions for consequential trade-offs. Update the roadmap when sequencing changes. Keep current capabilities in README, milestone and task state in the backlog, and temporary limitations and next steps in the handoff.

Respect the user's branch and commit workflow. Review ignore rules, lockfiles and generated diffs. Exclude secrets, build output and unrelated formatting. Never discard user work or use destructive Git shortcuts. Do not assume permission to push, publish or deploy.

## Definition of done

- [ ] Relevant environment independence scenarios were reviewed and verified scenarios, gaps, environment limits and architectural concerns reported.

- [ ] The requested outcome works and meets acceptance criteria, including failure paths.
- [ ] Implementation quality and maintainability were reviewed. Responsibilities remain cohesive and the change leaves no avoidable structural debt.
- [ ] Player-facing changes are usable in the running clients, including keyboard navigation, resizing and failure recovery where relevant.
- [ ] Relevant tests and checks pass with no known introduced regression.
- [ ] Security, persistence, protocol compatibility and client parity were reviewed and addressed where applicable.
- [ ] Documentation and backlog reflect reality. The full diff and new files were reviewed.
- [ ] Limitations and remaining work are explicit. Unverified acceptance criteria stay open.

## Finish every session

1. Review the result against the objective and definition of done.
2. Inspect Git status, staged and unstaged diffs and all new untracked files.
3. Reuse valid results and run outstanding applicable checks. Investigate failures, correct and retest.
4. Update affected documentation and decisions.
5. Reconcile TODO.md states and dependencies. Mark only verified work complete.
6. Replace the handoff with current milestone, functionality, evidence, debt, blockers, pending decisions and next task. Distinguish inherited results from this session's checks.
7. Recheck the final changes. Report what changed, actual verification, limitations and the next recommended task concisely.

## Application deployment

Follow [ADR 005](docs/decisions/005-deployment.md) and [ADR 007](docs/decisions/007-realm-provisioning.md). Keep permanent enrollment separate from instance and player leases. Require verified private TLS, authenticated realm calls and verified database names. Protect operator signing state separately from public ingress. Include generated realm projects in disposable cleanup and preserve both trust domains in rollback rehearsals. Independently deployed applications own independent images and release schedules. Keep artifacts separate from ingress, databases and development utilities. Share libraries and build caches, reuse the same image for all instances of an application and verify independent availability, credential isolation, security and portability.

## RPG presentation

For controlled play follow the [canonical gameplay design](docs/design/gameplay/README.md). Use dedicated scene controllers and layouts. Stop for owner approval at each visual checkpoint with paired production evidence from both clients.

For creation and roster management follow the [character interface conventions](docs/engineering/interface.md#roster-and-control) on both clients. Reuse structured sheet sections, expose grant sources and separate unavailable effects. Preserve valid draft choices, distinguish inspection from control and keep lifecycle operations behind Manage with a safe confirmation default. Check selection, overflow, notification meaning and real client captures before closing a player-facing change.

## Workflow documentation

Evaluate documentation impact before completion. In the same increment update [command help and reference](scripts/README.md), [daily workflows](docs/development.md), setup, configuration defaults and example, deployment, migration and verification procedures affected by changes to scripts, arguments, prerequisites, recipes, services, paths, Compose, environment, generated artifacts or automation. Update player controls and architecture boundaries with the behavior. Check links, help, rejected arguments and command previews. Keep just optional for deployment.

## Realm provisioning

Follow [ADR 007](docs/decisions/007-realm-provisioning.md) for P4-INFRA. Preserve permanent IDs separately from slugs and instance leases. Keep signing material out of services and build contexts. Rehearse populated migrations in isolation and notify the owner before interrupting a working installation.

Update documentation in the same assignment for architecture, dependency, tooling, configuration, deployment, workflow and gameplay changes. Check current examples, local links and recipe coverage with `just check`.

## Termyra reference standard

Use [the approved brief](docs/design/gameplay/references/termyra/Termyra-Implementation.md) and its unmodified grids and PNGs for both clients. The owner authorized the visual overhaul and ephemeral social functionality together. Later gameplay mechanics still require approval. Keep reference assets outside releases. Verify the actual native and Ratzilla paths with `node scripts/check.mjs --social`.
