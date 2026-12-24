CREATE TABLE realm_staff (
    realm text REFERENCES realms(id),
    owner bigint CHECK(owner>0),
    username text NOT NULL,
    role text NOT NULL CHECK(role IN ('moderator','administrator')),
    verifier text CHECK(role='administrator' OR verifier IS NULL),
    generation uuid NOT NULL DEFAULT gen_random_uuid(),
    next_attempt timestamptz,
    PRIMARY KEY(realm,owner)
);
CREATE TABLE realm_actions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    realm text NOT NULL REFERENCES realms(id),
    operator bigint,
    origin text NOT NULL CHECK(origin IN ('installation','client')),
    operation text NOT NULL,
    subject bigint,
    username text,
    reason text NOT NULL CHECK(octet_length(reason)<=320),
    report bigint,
    issued timestamptz NOT NULL DEFAULT clock_timestamp(),
    duration_seconds integer CHECK(duration_seconds>0),
    -- NULL denotes an active indefinite restriction or scheduled operation.
    concluded timestamptz DEFAULT clock_timestamp()
);
CREATE INDEX realm_action_retention ON realm_actions(realm,concluded);
CREATE INDEX realm_action_subject ON realm_actions(realm,subject,operation);
CREATE TABLE realm_maintenance (
    realm text PRIMARY KEY REFERENCES realms(id),
    draining boolean NOT NULL DEFAULT false,
    shutdown_at timestamptz,
    reason text,
    stopped boolean NOT NULL DEFAULT false,
    CHECK ((shutdown_at IS NULL) = (reason IS NULL))
);

-- Only the realm can associate public identities with authorized account IDs.
CREATE TABLE realm_identities (
    realm text REFERENCES realms(id),
    owner bigint CHECK(owner>0),
    username text NOT NULL,
    PRIMARY KEY(realm,owner)
);
CREATE UNIQUE INDEX public_identity ON realm_identities(realm,lower(username));
