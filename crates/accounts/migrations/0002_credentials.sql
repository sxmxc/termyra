-- Legacy identities without credentials cannot authenticate.
CREATE TABLE credentials (
    account_id bigint PRIMARY KEY REFERENCES accounts(id),
    password_hash text NOT NULL CHECK (password_hash LIKE '$argon2id$%'),
    verified_at timestamptz,
    verification_digest bytea UNIQUE CHECK (octet_length(verification_digest) = 32),
    verification_expires timestamptz,
    CHECK ((verified_at IS NULL AND verification_digest IS NOT NULL AND verification_expires IS NOT NULL)
        OR (verified_at IS NOT NULL AND verification_digest IS NULL AND verification_expires IS NULL))
);
