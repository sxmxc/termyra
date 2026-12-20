-- Play 14 stores resolved origin modifiers and persistent conditions.
-- Existing save 3 rows must fail validation atomically, never be reinterpreted.
ALTER TABLE play_states
    DROP CONSTRAINT play_states_state_check,
    ADD CONSTRAINT play_states_state_check CHECK (
        state->>'version' IS NOT DISTINCT FROM '4' AND
        jsonb_typeof(state->'inventory') IS NOT DISTINCT FROM 'object' AND
        jsonb_typeof(state->'company') IS NOT DISTINCT FROM 'object'
    );
