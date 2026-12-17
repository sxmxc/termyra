# Headless RPG engine

Keep operations deterministic and independent of transport, files, storage, authentication, time and rendering. Take explicit inputs for variation. Keep actor mechanics separate from player identity, immutable definitions and mutable owned instances. Content IDs are data. Add mechanical primitives only for approved behavior. Validate before publishing a registry and before applying a command. Test every roster combination, rejection without mutation and compatibility with existing versions. Run cargo test --locked -p engine from the workspace root.
