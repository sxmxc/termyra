CREATE TABLE realms (
    id text PRIMARY KEY CHECK (id ~ '^[a-z0-9-]{1,48}$'),
    ruleset text NOT NULL CHECK (ruleset IN ('normal_v1', 'hardcore_v1'))
);

-- One immutable catalogue per realm.
CREATE TABLE creation_releases (
    realm text NOT NULL REFERENCES realms(id),
    digest bytea NOT NULL,
    definitions jsonb NOT NULL,
    PRIMARY KEY (realm, digest),
    UNIQUE (realm),
    CHECK (digest = sha256(convert_to(definitions::text, 'UTF8')))
);

CREATE TABLE characters (
    realm text NOT NULL REFERENCES realms(id),
    id bigint GENERATED ALWAYS AS IDENTITY,
    owner bigint NOT NULL CHECK (owner > 0),
    name text NOT NULL CHECK (length(name) BETWEEN 3 AND 24),
    name_key text COLLATE "C" GENERATED ALWAYS AS (lower(name COLLATE "C")) STORED,
    release bytea NOT NULL,
    creation jsonb NOT NULL,
    status text NOT NULL DEFAULT 'active' CHECK (status IN ('active','deleted','retired','deceased')),
    reserved_until timestamptz,
    holds_name boolean NOT NULL DEFAULT true,
    adventure_id bigint,
    session_epoch bigint NOT NULL DEFAULT 0 CHECK (session_epoch >= 0),
    PRIMARY KEY (realm, id),
    UNIQUE (realm, owner, id),
    FOREIGN KEY (realm, release) REFERENCES creation_releases(realm, digest),
    CHECK ((status = 'active') = (reserved_until IS NULL)),
    CHECK (status <> 'active' OR holds_name),
    CHECK (status = 'active' OR adventure_id IS NULL),
    CHECK (creation->'draft'->>'name' IS NOT DISTINCT FROM name)
);
CREATE UNIQUE INDEX held_names ON characters(realm,name_key) WHERE holds_name;

CREATE TABLE companies (
    realm text NOT NULL,
    founder bigint NOT NULL,
    PRIMARY KEY (realm, founder),
    FOREIGN KEY (realm, founder) REFERENCES characters(realm, id)
);

CREATE TABLE owned_items (
    realm text NOT NULL,
    id bigint GENERATED ALWAYS AS IDENTITY,
    character_id bigint NOT NULL,
    item text NOT NULL,
    creation_index integer CHECK (creation_index >= 0),
    PRIMARY KEY (realm, id),
    UNIQUE (realm, character_id, creation_index),
    FOREIGN KEY (realm, character_id) REFERENCES characters(realm, id)
);

-- A retained receipt is also the lifecycle history. Its result is the immutable ID.
CREATE TABLE character_history (
    realm text NOT NULL,
    owner bigint NOT NULL,
    request_id uuid NOT NULL,
    character_id bigint NOT NULL,
    action jsonb NOT NULL,
    recorded_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (realm, owner, request_id),
    FOREIGN KEY (realm, owner, character_id) REFERENCES characters(realm, owner, id)
);
CREATE INDEX character_events ON character_history(realm, character_id, recorded_at);

CREATE FUNCTION guard_character() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF (NEW.realm, NEW.id, NEW.owner, NEW.name, NEW.release, NEW.creation)
       IS DISTINCT FROM (OLD.realm, OLD.id, OLD.owner, OLD.name, OLD.release, OLD.creation)
       OR (OLD.status IN ('retired','deceased') AND NEW.status <> OLD.status)
       OR (OLD.status = 'deleted' AND NEW.status NOT IN ('active','deleted'))
       OR (OLD.adventure_id IS NOT NULL AND NEW.status IN ('retired','deleted'))
       OR (NEW.status = 'deceased' AND NOT EXISTS
           (SELECT FROM realms WHERE id=NEW.realm AND ruleset='hardcore_v1')) THEN
        RAISE EXCEPTION 'invalid character transition';
    END IF;
    RETURN NEW;
END
$$;
CREATE TRIGGER protect_character BEFORE UPDATE ON characters
FOR EACH ROW EXECUTE FUNCTION guard_character();

CREATE FUNCTION invalidate_character_session() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.status IS DISTINCT FROM OLD.status THEN
        NEW.session_epoch := OLD.session_epoch + 1;
    END IF;
    RETURN NEW;
END
$$;
CREATE TRIGGER fence_lifecycle BEFORE UPDATE OF status ON characters
FOR EACH ROW EXECUTE FUNCTION invalidate_character_session();

-- A character has exactly one current private context. Never recreate it on reconnect.
CREATE TABLE play_releases (
    realm text NOT NULL REFERENCES realms(id),
    digest bytea NOT NULL,
    definitions jsonb NOT NULL,
    PRIMARY KEY (realm, digest),
    UNIQUE (realm),
    CHECK (digest = sha256(convert_to(definitions::text, 'UTF8')))
);
CREATE TABLE play_states (
    realm text NOT NULL,
    owner bigint NOT NULL,
    character_id bigint NOT NULL,
    release bytea NOT NULL,
    revision bigint NOT NULL CHECK (revision >= 0),
    state jsonb NOT NULL CHECK (
        state->'version' IS NOT DISTINCT FROM '19'::jsonb AND
        state->'release' IS NOT DISTINCT FROM '33'::jsonb AND
        jsonb_typeof(state#>'{hero,training}') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state#>'{hero,mastery}') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state#>'{hero,initial}') IS NOT DISTINCT FROM 'array' AND
        jsonb_typeof(state#>'{story,opening}') IS NOT DISTINCT FROM 'boolean' AND
        jsonb_typeof(state#>'{story,claims}') IS NOT DISTINCT FROM 'array' AND
        jsonb_typeof(state#>'{story,credits}') IS NOT DISTINCT FROM 'array' AND
        NOT (state ? 'home') AND NOT (state ? 'pack') AND
        jsonb_typeof(state#>'{inventory,stacks}') IS NOT DISTINCT FROM 'array' AND
        jsonb_typeof(state->'record') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'story') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'inventory') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'company') IS NOT DISTINCT FROM 'object'
    ),
    events jsonb NOT NULL,
    unchanged_sightings smallint[] NOT NULL DEFAULT '{}',
    PRIMARY KEY (realm, character_id),
    FOREIGN KEY (realm, owner, character_id) REFERENCES characters(realm, owner, id),
    FOREIGN KEY (realm, release) REFERENCES play_releases(realm, digest)
);
CREATE TABLE play_history (
    realm text NOT NULL,
    owner bigint NOT NULL,
    character_id bigint NOT NULL,
    revision bigint NOT NULL CHECK (revision >= 0),
    command jsonb NOT NULL,
    events jsonb NOT NULL,
    initial_state jsonb,
    PRIMARY KEY (realm, character_id, revision),
    FOREIGN KEY (realm, owner, character_id) REFERENCES characters(realm, owner, id)
);

CREATE TABLE social_preferences (
    realm text NOT NULL REFERENCES realms(id),
    owner bigint NOT NULL CHECK (owner > 0),
    enabled boolean NOT NULL DEFAULT true,
    realm_chat boolean NOT NULL DEFAULT true,
    whispers boolean NOT NULL DEFAULT true,
    PRIMARY KEY (realm, owner)
);

CREATE TABLE social_blocks (
    realm text NOT NULL,
    owner bigint NOT NULL,
    subject bigint NOT NULL CHECK (subject > 0 AND subject <> owner),
    identity_snapshot jsonb NOT NULL CHECK (jsonb_typeof(identity_snapshot) = 'object'),
    PRIMARY KEY (realm, owner, subject),
    FOREIGN KEY (realm, owner) REFERENCES social_preferences(realm, owner) ON DELETE CASCADE
);

CREATE TABLE social_reports (
    realm text NOT NULL REFERENCES realms(id),
    id bigint GENERATED ALWAYS AS IDENTITY,
    reporter bigint NOT NULL CHECK (reporter > 0),
    subject bigint NOT NULL CHECK (subject > 0 AND subject <> reporter),
    identity_snapshot jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    reason smallint NOT NULL CHECK (reason BETWEEN 0 AND 6),
    explanation text NOT NULL CHECK (octet_length(explanation) <= 320),
    message_id text,
    evidence jsonb,
    disposition text CHECK (disposition IN ('resolved','dismissed')),
    closed_at timestamptz,
    CHECK ((disposition IS NULL) = (closed_at IS NULL)),
    PRIMARY KEY (realm, id),
    UNIQUE (realm, reporter, message_id)
);
CREATE INDEX report_rate ON social_reports(realm, reporter, created_at);
CREATE INDEX open_reports ON social_reports(realm, id) WHERE closed_at IS NULL;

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
