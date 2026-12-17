-- A character has exactly one current private context. Never recreate it on reconnect.
CREATE TABLE play_releases (
    realm text NOT NULL REFERENCES realms(id),
    digest bytea NOT NULL,
    definitions jsonb NOT NULL,
    PRIMARY KEY (realm, digest),
    CHECK (digest = sha256(convert_to(definitions::text, 'UTF8')))
);
CREATE TABLE play_states (
    realm text NOT NULL,
    owner bigint NOT NULL,
    character_id bigint NOT NULL,
    release bytea NOT NULL,
    revision bigint NOT NULL CHECK (revision >= 0),
    state jsonb NOT NULL,
    events jsonb NOT NULL,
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
