-- Only a settlement that changes definitions has a release boundary.
-- The first such row also identifies the definitions for earlier revisions.
ALTER TABLE play_history
    ADD COLUMN previous_release bytea,
    ADD COLUMN next_release bytea,
    ADD FOREIGN KEY (realm, previous_release) REFERENCES play_releases(realm, digest),
    ADD FOREIGN KEY (realm, next_release) REFERENCES play_releases(realm, digest),
    ADD CHECK ((previous_release IS NULL) = (next_release IS NULL));
