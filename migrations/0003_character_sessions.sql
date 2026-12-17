-- Each entry replaces every older capability, including after a process crash.
ALTER TABLE characters ADD COLUMN session_epoch bigint NOT NULL DEFAULT 0 CHECK (session_epoch >= 0);
CREATE FUNCTION invalidate_character_session() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.status IS DISTINCT FROM OLD.status THEN
        NEW.session_epoch := OLD.session_epoch + 1;
    END IF;
    RETURN NEW;
END
$$;
CREATE TRIGGER fence_lifecycle BEFORE UPDATE OF status ON characters
FOR EACH ROW EXECUTE FUNCTION invalidate_character_session();
