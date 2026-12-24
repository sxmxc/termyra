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
