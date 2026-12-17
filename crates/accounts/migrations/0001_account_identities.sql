-- The account database has its own migration history, separate from every realm.
CREATE TABLE accounts (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username text COLLATE "C" NOT NULL
        CHECK (username ~ '^[A-Za-z][A-Za-z0-9_]{2,23}$'
               AND right(username, 1) <> '_' AND position('__' in username) = 0),
    username_key text COLLATE "C" GENERATED ALWAYS AS (lower(username)) STORED
        UNIQUE CHECK (username_key NOT IN
            ('admin', 'administrator', 'moderator', 'system', 'server', 'gamemaster', 'support')),
    email text COLLATE "pg_unicode_fast" NOT NULL
        CHECK (octet_length(email) <= 254 AND position('@' in email) > 1),
    email_key text COLLATE "C" GENERATED ALWAYS AS (lower(email)) STORED UNIQUE
);
