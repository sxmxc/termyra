set windows-shell := ["cmd.exe", "/D", "/C"]

[private]
default:
    @just --list

# Provision development databases, migrate and install web dependencies
[group('environment')]
setup:
    node scripts/setup.mjs

# Inspect prerequisites, settings, ports and health
[group('environment')]
doctor:
    node scripts/stack.mjs doctor

# Start the development stack and wait for readiness
[group('environment')]
up:
    node scripts/stack.mjs up

# Stop development containers and preserve volumes
[group('environment')]
down:
    node scripts/stack.mjs down

# Restart existing containers without rebuilding
[group('environment')]
restart:
    node scripts/stack.mjs restart

# Show development containers, ports and health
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

# Run private Vite with hot reload
[group('development')]
dev-web:
    node scripts/dev.mjs web

# Run the native account service
[group('development')]
dev-accounts:
    node scripts/dev.mjs accounts

# Connect the terminal client
[group('development')]
cli:
    node scripts/dev.mjs cli

# Copy the Compose public CA to target
[group('development')]
ca:
    node scripts/dev.mjs ca

# Run a configured realm natively
[group('development')]
dev-realm service:
    node scripts/dev.mjs --realm {{if service =~ '^[a-z][a-z0-9-]*$' { service } else { error('Invalid service') }}}

# Build application images without replacing services
[group('images')]
build:
    node scripts/stack.mjs build

# Update all apps or web, accounts or realms and verify image IDs
[group('images')]
rebuild scope='':
    node scripts/stack.mjs rebuild {{if scope =~ '^[a-zA-Z0-9_:.-]*$' { scope } else { error('Invalid scope') }}}

# Inspect database connections
[group('database')]
db-status:
    node scripts/stack.mjs db-status

# Write a private cluster SQL dump under backups
[group('database')]
db-backup:
    node scripts/stack.mjs db-backup

# Apply embedded migrations to all development databases
[group('database')]
db-migrate:
    node scripts/dev.mjs migrate

# Check tooling, docs, formatting and generated contracts without services
[group('verification')]
check:
    node scripts/check.mjs --fast

# Run routine tooling, Rust and web tests
[group('verification')]
test:
    node --test tests/config.test.mjs tests/tooling.test.mjs tests/pki.test.mjs
    just test-rust
    just test-web

# Run service-free Rust packages with an optional name filter
[group('verification')]
test-rust filter='':
    cargo test --locked -p engine -p game-content -p cli -p protocol -p account-service {{if filter =~ '^[a-zA-Z0-9_:.-]*$' { filter } else { error('Invalid filter') }}}

# Filter engine tests
[group('verification')]
test-engine filter='':
    cargo test --locked -p engine {{if filter =~ '^[a-zA-Z0-9_:.-]*$' { filter } else { error('Invalid filter') }}}

# Filter game-content tests
[group('verification')]
test-content filter='':
    cargo test --locked -p game-content {{if filter =~ '^[a-zA-Z0-9_:.-]*$' { filter } else { error('Invalid filter') }}}

# Filter cli tests
[group('verification')]
test-cli filter='':
    cargo test --locked -p cli {{if filter =~ '^[a-zA-Z0-9_:.-]*$' { filter } else { error('Invalid filter') }}}

# Filter account-service tests
[group('verification')]
test-accounts filter='':
    cargo test --locked -p account-service {{if filter =~ '^[a-zA-Z0-9_:.-]*$' { filter } else { error('Invalid filter') }}}

# Filter protocol tests
[group('verification')]
test-protocol filter='':
    cargo test --locked -p protocol {{if filter =~ '^[a-zA-Z0-9_:.-]*$' { filter } else { error('Invalid filter') }}}

# Filter server tests on disposable PostgreSQL
[group('verification')]
test-server filter='':
    node scripts/check.mjs --integration server {{if filter =~ '^[a-zA-Z0-9_:.-]*$' { filter } else { error('Invalid filter') }}}

# Filter browser component tests by name
[group('verification')]
test-web pattern='.*':
    node --test --test-name-pattern="{{if pattern =~ '^[a-zA-Z0-9_ .*|^-]+$' { pattern } else { error('Invalid pattern') }}}" "apps/web/test/*.test.mjs"

# Run isolated Rust tests for workspace, server or accounts
[group('verification')]
test-integration package='' filter='':
    node scripts/check.mjs --integration {{if package =~ '^[a-zA-Z0-9_:.-]*$' { package } else { error('Invalid package') }}} {{if filter =~ '^[a-zA-Z0-9_:.-]*$' { filter } else { error('Invalid filter') }}}

# Drive real Linux clients on disposable services
[group('verification')]
test-e2e:
    node scripts/check.mjs --e2e

# Build isolated images and exercise remote outages
[group('verification')]
test-deployment:
    node scripts/check.mjs --deployment

# Run static, component, build and isolated workspace checks
[group('verification')]
check-full:
    node scripts/check.mjs

# Run Linux journeys and capture the comparison gallery
[group('verification')]
review:
    node scripts/check.mjs --review

# Check Rust and browser code
[group('verification')]
lint:
    cargo clippy --workspace --all-targets --locked -- -D warnings
    npm --prefix apps/web run lint

# Apply Rust formatting and browser Biome fixes
[group('verification')]
fmt:
    cargo fmt --all
    npm --prefix apps/web run format

# Check Rust and browser formatting without edits
[group('verification')]
fmt-check:
    cargo fmt --all --check
    npm --prefix apps/web run fmt-check

# Write account request types from OpenAPI
[group('artifacts')]
generate-accounts:
    node scripts/lib/account-types.mjs

# Write browser declarations from Rust
[group('artifacts')]
generate-protocol:
    cargo run --locked -p protocol --example types

# Regenerate both contracts
[group('artifacts')]
generate:
    just generate-accounts
    just generate-protocol

# Remove Cargo incremental caches only
[group('artifacts')]
clean:
    node scripts/stack.mjs clean

# Initialize the private service trust domain
[group('pki')]
pki-init:
    node scripts/pki.mjs init

# Inspect service identity and expiration
[group('pki')]
pki-status service='':
    node scripts/pki.mjs status {{if service =~ '^[a-z0-9-]*$' { service } else { error('Invalid service') }}}

# Check chain, service identity and key
[group('pki')]
pki-verify service='' live='':
    node scripts/pki.mjs verify {{if service =~ '^[a-z0-9-]*$' { service } else { error('Invalid service') }}} {{if live =~ '^(--live)?$' { live } else { error('Invalid flag') }}}

# Renew service certificates due within 30 days
[group('pki')]
pki-renew service='' force='':
    node scripts/pki.mjs renew {{if service =~ '^[a-z0-9-]*$' { service } else { error('Invalid service') }}} {{if force =~ '^(--force)?$' { force } else { error('Invalid flag') }}}

# Print only the public internal CA certificate
[group('pki')]
pki-export-ca:
    @node scripts/pki.mjs export-ca

[group('environment')]
start name:
    node scripts/stack.mjs start {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('environment')]
stop name:
    node scripts/stack.mjs stop {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-list:
    node scripts/realm.mjs list

[group('realm')]
realm-create name ruleset:
    node scripts/realm.mjs create {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}} {{if ruleset =~ '^[a-z][a-z0-9_-]*$' { ruleset } else { error('Invalid argument') }}}

[group('realm')]
realm-start name:
    node scripts/realm.mjs start {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-stop name:
    node scripts/realm.mjs stop {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-restart name:
    node scripts/realm.mjs restart {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-status name:
    node scripts/realm.mjs status {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-logs name:
    node scripts/realm.mjs logs {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-drain name:
    node scripts/realm.mjs drain {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-enable name:
    node scripts/realm.mjs enable {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-disable name:
    node scripts/realm.mjs disable {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-backup name:
    node scripts/realm.mjs backup {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('realm')]
realm-upgrade name:
    node scripts/realm.mjs upgrade {{if name =~ '^[a-z][a-z0-9_-]*$' { name } else { error('Invalid argument') }}}

[group('evaluation')]
ratzilla-build:
    node scripts/ratzilla.mjs build

[group('evaluation')]
ratzilla:
    node scripts/ratzilla.mjs up

[group('evaluation')]
ratzilla-cli:
    node scripts/ratzilla.mjs cli

[group('evaluation')]
ratzilla-down:
    node scripts/ratzilla.mjs down
