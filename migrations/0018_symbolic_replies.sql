-- Reject prior builds without changing their characters or replay history.
ALTER TABLE play_states
    DROP CONSTRAINT play_states_state_check,
    ADD CONSTRAINT play_states_state_check CHECK (
        state->>'version' IS NOT DISTINCT FROM '14' AND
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
