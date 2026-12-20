# Engineering handoff

The owner accepted the opening P6 mechanics at 38cab74. Focused corrections and verification satisfy the owner’s conditions for mechanical and player experience acceptance. P6 remains open. Preserve the [prior approvals](../TODO.md#closed-work), independent P4 and P5 evaluations and owner reference packs.

## Compatibility

Pair native and browser client 0.10.1 with realm 0.9.1 for gameplay 23, inspection 15 and inventory 22. Accounts remains 0.3.0. Realm 0.9.0 databases with creation 1, play 12 and save 3 accept this [ordinary update](deployment.md#independent-updates). Play 11 remains incompatible. Keep matching backups and software together.

## Next work

Agree on combat and progression depth with the owner before implementation. Adventure and economic depth, continuity and longer-term engagement follow in [P6](roadmap.md#p6--rpg-depth-and-player-experience). Campaign structure and setting remain undecided.

## Open verification

The isolated journeys covered both clients, restart, recovery and the nine-realm browser resize. The latest upgrade and Quit checks used disposable Linux processes with private file storage. Windows Credential Manager, Secret Service and hosted CI were not rerun. GitHub Pages is active. The new installation page awaits publication. The Linux Pagefind 1.6.0 binary needs CPU emulation on this Xeon E5-2650 v2. Remove the temporary css-what override once Astro’s SVGO and css-select dependencies resolve a patched version (8.1.0 or newer) on their own. Keep [external release checks](../TODO.md#release-prerequisites) separate.
