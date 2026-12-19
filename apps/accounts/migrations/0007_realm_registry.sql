-- A permanent binding outlives any number of process leases.
CREATE TABLE realm_registry (
    id text PRIMARY KEY CHECK (id ~ '^[a-z0-9-]{1,48}$'),
    slug text UNIQUE NOT NULL CHECK (slug ~ '^[a-z]([a-z0-9-]{0,46}[a-z0-9])?$'),
    display_name text NOT NULL CHECK (display_name ~ '^[ -~]{1,48}$'),
    ruleset text NOT NULL CHECK (ruleset IN ('normal_v1','hardcore_v1')),
    slots smallint NOT NULL CHECK (slots BETWEEN 1 AND 255),
    capacity int NOT NULL CHECK (capacity BETWEEN 1 AND 65535),
    status text NOT NULL DEFAULT 'provisioning'
        CHECK (status IN ('provisioning','enabled','draining','maintenance','disabled')),
    service_dns text UNIQUE NOT NULL CHECK (service_dns = 'realm-' || slug),
    fingerprint bytea UNIQUE NOT NULL CHECK (octet_length(fingerprint)=32),
    public_url text UNIQUE CHECK (public_url LIKE 'wss://%' AND octet_length(public_url)<=240),
    created_at timestamptz NOT NULL DEFAULT now(),
    modified_at timestamptz NOT NULL DEFAULT now()
);
CREATE TABLE realm_instances (
    realm text PRIMARY KEY REFERENCES realm_registry(id),
    instance text NOT NULL UNIQUE CHECK (instance ~ '^[0-9a-f]{32}$'),
    generation bigint NOT NULL DEFAULT 1,
    heartbeat timestamptz NOT NULL,
    deadline timestamptz NOT NULL,
    population int NOT NULL CHECK (population BETWEEN 0 AND 65535),
    version text NOT NULL CHECK (version ~ '^[a-zA-Z0-9.+-]{1,48}$'),
    protocol int NOT NULL,
    content bigint NOT NULL CHECK (content > 0),
    ready boolean NOT NULL
);
CREATE VIEW realm_directory AS
SELECT r.*,i.instance,i.heartbeat,i.deadline,i.population,i.version,i.protocol,i.content,
CASE WHEN r.status <> 'enabled' THEN r.status
     WHEN i.deadline IS NULL OR i.deadline <= statement_timestamp() THEN 'offline'
     WHEN i.heartbeat <= statement_timestamp()-interval '30 seconds' THEN 'stale'
     WHEN NOT i.ready THEN 'starting'
     WHEN i.population >= r.capacity THEN 'full'
     ELSE 'online' END AS availability
FROM realm_registry r LEFT JOIN realm_instances i ON i.realm=r.id;
