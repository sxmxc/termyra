# Character content loader

Own discovery, source schemas, provenance and validation outside simulation. Check content/AGENTS.md and content/README.md before changing the format. Use deterministic, bounded reads at startup. Never let filesystem order, filenames or deployment paths decide gameplay. Test invalid input against the real loader, preserve actionable source locations and keep released snapshots independent of current files. Run cargo test --locked -p termyra-content and select affected server integration cases only when the boundary changes.
