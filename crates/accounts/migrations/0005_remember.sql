ALTER TABLE sessions ADD COLUMN remember_digest bytea UNIQUE
    CHECK(octet_length(remember_digest)=32),
    ADD COLUMN remember_until timestamptz,
    ADD CONSTRAINT paired_remember CHECK ((remember_digest IS NULL) = (remember_until IS NULL));
CREATE TABLE spent_logins (
    digest bytea PRIMARY KEY CHECK (octet_length(digest)=32),
    session_id bigint NOT NULL REFERENCES sessions ON DELETE CASCADE
);
CREATE INDEX spent_owner ON spent_logins(session_id);
