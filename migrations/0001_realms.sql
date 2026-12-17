CREATE TABLE realms (
    id text PRIMARY KEY CHECK (id ~ '^[a-z0-9-]{1,48}$'),
    ruleset text NOT NULL CHECK (ruleset IN ('normal_v1', 'hardcore_v1'))
);
