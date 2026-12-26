-- Conversion and the new strict constraint share the same migration transaction.
ALTER TABLE play_states
    DROP CONSTRAINT IF EXISTS play_states_state_check,
    ADD CONSTRAINT play_states_state_check CHECK (
        state->>'version' IS NOT DISTINCT FROM '15' AND
        jsonb_typeof(state#>'{hero,training}') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state#>'{hero,mastery}') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state#>'{hero,initial}') IS NOT DISTINCT FROM 'array' AND
        jsonb_typeof(state#>'{story,opening}') IS NOT DISTINCT FROM 'boolean' AND
        jsonb_typeof(state#>'{story,claims}') IS NOT DISTINCT FROM 'array' AND
        NOT (state ? 'home') AND
        jsonb_typeof(state->'record') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'story') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'inventory') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'company') IS NOT DISTINCT FROM 'object'
    );
