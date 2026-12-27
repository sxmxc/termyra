set windows-shell := ["cmd.exe", "/D", "/C"]

[private]
default:
    @echo "Start    setup   doctor   up   status   logs   down"
    @echo "Manage   build   rebuild [web|accounts|realms|gateway]   restart   cli   db-backup"
    @echo "Develop  dev   check   test   docs   docs-build   clean"
    @echo "Review   preview SCENE   capture SCENE   review"
    @echo "Release  version   bump   release --dry-run"
    @echo "More     just --list   just realm   just pki   just test --help"

# Reconcile .env and provision the configured installation
[group('environment')]
setup:
    node scripts/setup.mjs

# Inspect prerequisites, settings, ports and health
[group('environment')]
doctor:
    node scripts/stack.mjs doctor

# Apply settings, obtain missing images and wait for readiness
[group('environment')]
up:
    node scripts/stack.mjs up

# Stop all configured containers and preserve volumes
[group('environment')]
down:
    node scripts/stack.mjs down

# Restart existing containers without rebuilding
[group('environment')]
restart service='':
    node scripts/stack.mjs restart {{if service =~ '^[a-z]*$' { service } else { error('Invalid service') }}}

# Compare configured and published ports, health and application versions
[group('environment')]
status:
    node scripts/stack.mjs status

# Follow the last 100 lines for all or one service
[group('environment')]
logs service='':
    node scripts/stack.mjs logs {{if service =~ '^[a-zA-Z0-9_:.-]*$' { service } else { error('Invalid service') }}}

# Run native HTTPS/WSS ingress for iterative development
[group('development')]
dev:
    node scripts/dev.mjs proxy

# Build and serve the browser assets privately over TLS
[group('development')]
dev-web:
    node scripts/dev.mjs web

# Run the native account service
[group('development')]
dev-accounts:
    node scripts/dev.mjs accounts

# Connect the terminal client
[group('environment')]
cli:
    node scripts/dev.mjs cli

# Export the bundled Caddy public root to .runtime/gateway-root.crt
[group('environment')]
ca:
    node scripts/stack.mjs ca

# Run a configured realm natively
[group('development')]
dev-realm service:
    node scripts/dev.mjs --realm {{if service =~ '^[a-z][a-z0-9-]*$' { service } else { error('Invalid service') }}}

# Build application images without replacing services
[group('images')]
build:
    node scripts/stack.mjs build

# Update application images or recreate gateway from its pinned image
[group('images')]
rebuild scope='':
    node scripts/stack.mjs rebuild {{if scope =~ '^[a-zA-Z0-9_:.-]*$' { scope } else { error('Invalid scope') }}}

# Issue a 48-hour invitation or revoke it by numeric ID
[group('environment')]
account operation id='':
    @node scripts/stack.mjs {{if operation =~ '^(invite|revoke)$' { operation } else { error('Expected invite or revoke ID') }}} {{if id =~ '^[0-9]*$' { id } else { error('Expected invitation ID') }}}

# Inspect database connections
[group('database')]
db-status:
    node scripts/stack.mjs db-status

# Write a private cluster SQL dump under backups
[group('database')]
db-backup:
    node scripts/stack.mjs db-backup

# Reset selected source installation databases after confirmation and backup
[group('database')]
db-reset target='':
    node scripts/db-reset.mjs {{quote(target)}}

# Apply embedded migrations with native Cargo tools and loopback database access
[group('database')]
db-migrate:
    node scripts/dev.mjs migrate

# Check tooling, docs, formatting and generated contracts without services
[group('verification')]
check:
    node scripts/check.mjs --fast

# Measure generated boards or matched battles offline
[group('verification')]
analyze mode='--help' count='' offer='':
    node scripts/analyze.mjs {{quote(mode)}} {{quote(count)}} {{quote(offer)}}

# Service-free Rust tests including previews. Select rpg, dungeon-master, game, content, cli, protocol, accounts or transport
[group('verification')]
test package='' filter='':
    node scripts/check.mjs --unit {{if package =~ '^[a-z-]*$' { package } else { error('Invalid package') }}} {{if filter =~ '^([a-zA-Z0-9_][a-zA-Z0-9_:.-]*)?$' { filter } else { error('Invalid filter') }}}

# Service-backed Rust tests on disposable databases
[group('verification')]
test-integration package='' filter='':
    node scripts/check.mjs --integration {{if package =~ '^[a-z-]*$' { package } else { error('Invalid package') }}} {{if filter =~ '^([a-zA-Z0-9_][a-zA-Z0-9_:.-]*)?$' { filter } else { error('Invalid filter') }}}

# Check changed files, tooling, WASM or a real journey. See just verify --help
[group('verification')]
verify scope='--help' option='' flag='':
    node scripts/check.mjs {{if scope == '--help' { '--help' } else if scope =~ '^(changed|tools|wasm|story|people|gameplay|characters|social|auth|e2e|review|ci)$' { '--' + scope } else { error('Invalid verification selection') }}} {{if option =~ '^[a-zA-Z0-9_./@~-]*$' { option } else { error('Invalid comparison revision') }}} {{if flag =~ '^(--dry-run)?$' { flag } else { error('Expected --dry-run') }}}

# Build isolated images and exercise remote outages
[group('verification')]
test-deployment:
    node scripts/check.mjs --deployment

# Run static, component, build and isolated workspace checks
[group('verification')]
check-full:
    node scripts/check.mjs

# Compare all deterministic native and browser scenes
[group('verification')]
review:
    python3 -B tests/preview.py review

# Lint workspace and WASM
[group('verification')]
lint:
    node scripts/check.mjs --lint

# Format Rust or pass --check for read-only verification
[group('verification')]
fmt flag='':
    cargo fmt --all {{if flag =~ '^(--check)?$' { flag } else { error('Invalid flag') }}}

# Regenerate account requests
[group('artifacts')]
generate:
    node scripts/lib/account-types.mjs

# Remove Cargo incremental caches only
[group('artifacts')]
clean:
    node scripts/stack.mjs clean

# Internal trust operations. Run without arguments for help
[group('pki')]
pki action='--help' service='' flag='':
    @node scripts/pki.mjs {{if action =~ '^[a-z-]+$' { action } else { error('Invalid action') }}} {{if service =~ '^([a-z][a-z0-9-]*|--live)?$' { service } else { error('Invalid service') }}} {{if flag =~ '^(--live|--force)?$' { flag } else { error('Invalid flag') }}}

[group('environment')]
start name:
    node scripts/stack.mjs start {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('environment')]
stop name:
    node scripts/stack.mjs stop {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

# Independent realm operations. Run without arguments for help
[group('realm')]
realm action='--help' slug='' *options:
    node scripts/realm.mjs {{if action =~ '^[a-z-]+$' { action } else { error('Invalid action') }}} {{if slug =~ '^([a-z][a-z0-9-]*)?$' { slug } else { error('Invalid slug') }}} {{quote(options)}}

[group('artifacts')]
build-web:
    node scripts/web.mjs build

[group('artifacts')]
build-cli:
    cargo build --locked -p termyra-client --release

[group('artifacts')]
build-clients: build-cli build-web

[group('artifacts')]
clean-build:
    node scripts/stack.mjs clean-build

[group('artifacts')]
clean-review:
    node scripts/stack.mjs clean-review

[group('artifacts')]
disk-usage:
    node scripts/stack.mjs disk-usage

[group('artifacts')]
hygiene:
    node scripts/stack.mjs hygiene

[group('artifacts')]
preview scene *options:
    python3 -B tests/preview.py preview {{quote(scene)}} {{quote(options)}}

[group('artifacts')]
capture scene *options:
    python3 -B tests/preview.py capture {{quote(scene)}} {{quote(options)}}

# Show checkout versions, revision and protocol contracts
[group('development')]
version:
    node scripts/version.mjs

# Preview or apply component SemVer changes
[group('development')]
bump components step option='':
    node scripts/version.mjs {{if components =~ '^[a-z,]+$' {components} else {error('Invalid components')}}} {{if step =~ '^[a-z0-9][a-z0-9.-]*$' {step} else {error('Invalid version or increment')}}} {{if option =~ '^(--dry-run)?$' {option} else {error('Expected --dry-run')}}}

# Publish application tags from clean main and build the selected local images
[group('development')]
release service='' version='' option='':
    node scripts/release.mjs {{if service =~ '^([a-z,]+|--dry-run|--no-build|--help)?$' {service} else {error('Expected client, server, accounts or all')}}} {{if version =~ '^([0-9][a-zA-Z0-9.-]*|--dry-run|--no-build)?$' {version} else {error('Expected a version')}}} {{if option =~ '^(--dry-run|--no-build)?$' {option} else {error('Expected --dry-run or --no-build')}}}

# Start the documentation site with live reload
[group('documentation')]
docs:
    npm --prefix docs run dev

# Build the static guides, reference and search index
[group('documentation')]
docs-build:
    npm --prefix docs run build

# Start the live documentation site
[group('documentation')]
docs-dev: docs
