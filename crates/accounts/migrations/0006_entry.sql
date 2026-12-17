CREATE TABLE realm_grants (
    digest bytea PRIMARY KEY CHECK(octet_length(digest)=32),
    session_id bigint NOT NULL REFERENCES sessions ON DELETE CASCADE,
    realm text NOT NULL,
    leased boolean NOT NULL DEFAULT false,
    expires_at timestamptz NOT NULL
);
CREATE INDEX grants_expiry ON realm_grants(expires_at);
CREATE INDEX grants_session ON realm_grants(session_id);
