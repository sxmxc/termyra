ALTER TABLE credentials
 ADD COLUMN reset_digest bytea UNIQUE CHECK (octet_length(reset_digest) = 32),
 ADD COLUMN reset_expires timestamptz,
 ADD CONSTRAINT paired_reset CHECK ((reset_digest IS NULL) = (reset_expires IS NULL));
