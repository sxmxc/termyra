-- Conversion and the new strict constraint share the same migration transaction.
ALTER TABLE play_states
    DROP CONSTRAINT IF EXISTS play_states_state_check,
    ADD CONSTRAINT play_states_state_check CHECK (
        state->>'version' IS NOT DISTINCT FROM '16' AND
        jsonb_typeof(state#>'{hero,training}') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state#>'{hero,mastery}') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state#>'{hero,initial}') IS NOT DISTINCT FROM 'array' AND
        jsonb_typeof(state#>'{story,opening}') IS NOT DISTINCT FROM 'boolean' AND
        jsonb_typeof(state#>'{story,claims}') IS NOT DISTINCT FROM 'array' AND
        jsonb_typeof(state#>'{story,credits}') IS NOT DISTINCT FROM 'array' AND
        NOT (state ? 'home') AND
        jsonb_typeof(state->'record') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'story') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'inventory') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'company') IS NOT DISTINCT FROM 'object'
    );

-- Resume compares a live generated expedition with its last admission or
-- conversion checkpoint. Bound the lookup independently of turns played.
CREATE INDEX play_history_checkpoints ON play_history(realm, character_id, revision)
    WHERE initial_state IS NOT NULL;
