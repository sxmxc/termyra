-- Optional for older realms. Bind capability data to the live process.
ALTER TABLE realm_instances ADD COLUMN contracts text CHECK (length(contracts) <= 192);
