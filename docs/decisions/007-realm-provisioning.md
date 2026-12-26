# ADR 007 · Private service identity and dynamic realms

Accepted under P4-INFRA. Supersedes the static directory, fixed ingress routes and private HTTP assumptions of [ADR 003](003-accounts.md) and [ADR 005](005-deployment.md) at migration. Preserve their account isolation, public origin, admission and image boundaries.

## Initial directory

Ashenfall uses local-normal, normal_v1, termyra_normal and /realms/normal/ws. Blackmarsh uses local-hardcore, hardcore_v1, termyra_hardcore and /realms/hardcore/ws. Both start with five slots. Slugs are stable DNS labels independent of display names and rulesets.

Keep identities, database owners, credentials and the public CA with compatible backups. The [deployment workflow](../src/content/docs/hosting/self-hosting.md) uses registration and leases.

## Target and ordering

1. Provision a deployment CA outside application images. Only operator tooling holds signing authority. Separate per-service certificates bind verified DNS or IP names. Explicit internal roots protect private links. Ingress owns public certificates. Supply verified TLS to web, account and realm upstreams and require PostgreSQL hostname verification and hostssl. Require client certificates on private realm exchanges. Keep liveness local and delivery through verified STARTTLS outside the optional development inbox.
2. Provision immutable realm bindings, endpoint overrides and administrative state in the accounts database. Only provisioning can enroll a service. A verified certificate must match that exact binding. Store a separate fenced instance lease with readiness, population and deadline. Heartbeats cannot resurrect expired ownership. Expiry stops admission and loss of authority bounds existing sessions. Keep grant digests, single-use redemption, owner checks and renewable player leases independent of registration.
3. Derive the public endpoint from the trusted origin and slug unless explicitly overridden. Serve bounded directory pages from PostgreSQL. Preserve selection by ID. Route directly from optional ingress to realm services using restricted DNS names and a fixed port. Expose only the exact WebSocket path, strip credentials and preserve Origin. Accounts brokers access and never forwards play.
4. Deploy each realm independently on the shared image. Allocate restricted roles, dedicated databases and private state outside build output. Drain before shutdown. Stop and upgrade retain data. Support external ingress and remote services with explicit names and trust.
5. Rehearse a backed-up populated upgrade and rollback before touching a working stack. Confirm a live battle survives adding, stopping and renewing another realm. Notify the owner before interruption. Keep static routing retired.

This increases the operator's backup and renewal responsibilities. Loss of signing state requires explicit recovery. A partial deployment must fail closed without replacing any established root or weakening transport.
