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
