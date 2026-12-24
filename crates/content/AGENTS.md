# Creation and play content loader

Own discovery, source schemas, provenance and validation outside simulation. Check content/AGENTS.md and content/README.md before changing the format. Use deterministic, bounded reads at startup. Never let filesystem order, filenames or deployment paths decide gameplay. Compare validated mechanics and persistent references, including availability conferred by narrative material. Validate each category before resolving cross-file links. Exercise compatible additions and rejected changes against a pinned book. Test invalid input against the real loader, preserve actionable source locations and reject incompatible definitions. Run cargo test --locked -p termyra-content and select affected server integration cases only when the boundary changes.

Load [native YAML](../../content/README.md#people-and-dialogue) with Dramaturge. Use its syntax and graph checks before resolving host references. Pin symbolic mechanics independently of wording and load order.
