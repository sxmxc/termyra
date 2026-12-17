-- A schema version can have multiple immutable authored releases.
CREATE TABLE creation_releases (
    realm text NOT NULL REFERENCES realms(id),
    digest bytea NOT NULL,
    definitions jsonb NOT NULL,
    PRIMARY KEY (realm, digest),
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
