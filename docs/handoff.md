# Termyra shared interface review

TERM-01 awaits owner review of the [approved scenes](design/gameplay/README.md) alongside the generated artifacts/review/index.html. Run `just review` with the [preview prerequisites](development.md#scene-previews) to regenerate the gallery. Use a single capture for isolated changes.

## Current state

Both targets use the shared Ratatui character, tavern and solo flows. Character reads negotiate saved roster readiness and class ability information via v7 with v3 fallback. Play remains v6. Deploy compatible realms before clients. Keep the current development environment, Normal and Hardcore projects, volumes, backups and both trust domains intact. No running service was replaced for this work.

## Evidence and limits

- The focused gameplay journey passed creation, expedition, settlement and subsequent native management. The separate social journey passed three-account delivery, isolation and combat over the real transports. Both used disposable services. Later login spacing and gallery file handling were checked independently. The broader authentication and deployment suites were outside this increment. Prior P4-INFRA evidence is inherited.
- Preview checks cover multiple sizes, modal input, action selection, tabs and long resources. Captures cover 31 states per client including 16 paired references. Native screenshots reconstruct Crossterm cells using pyte and an explicit palette. Physical terminal color schemes and Windows remain unverified.
- The game provides a solo crypt and a limited set of playable actions. Previews cannot verify server mutations. Review the live content differences, tab navigation and compact layouts with the owner before proceeding to P4-A6 exploration and discovered topology. Checkpoint 2 predates this redesign. Keep A6–14 open and seek separate approval for additional mechanics.
