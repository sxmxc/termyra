# Engineering handoff

The owner accepted the opening P6 mechanics at 38cab74. Corrections and focused verification close the mechanical portion under that authorization. P6 remains open. Preserve the [prior approvals](../TODO.md#closed-work), independent P4 and P5 evaluations and owner reference packs.

## Compatibility

Pair native and browser client 0.9.0 with realm 0.8.0 for gameplay 23, inspection 15 and inventory 21. Accounts remains 0.3.0. Creation 1, play 11 and save 3 require [fresh realm databases](deployment.md#fresh-initialization-for-incompatible-development-builds) for earlier realm builds. Keep matching backups and software together.

## Next work

Agree on [campaign design](roadmap.md#p6--living-campaign-and-rpg-depth) before implementation. Define the setting, central narrative, structure, named recurring characters, important decisions, companion involvement and lasting consequences. Decide how the authored story connects with procedural adventures and the Director.

## Open verification

The isolated journeys covered both clients, restart, recovery and the nine-realm browser resize. The hosted CI rerun and personal gameplay and visual review remain open. GitHub Pages is active. The new installation page awaits publication. The Linux Pagefind 1.6.0 binary needs CPU emulation on this Xeon E5-2650 v2. Remove the temporary css-what override once Astro’s SVGO and css-select dependencies resolve a patched version (8.1.0 or newer) on their own. Keep [external release checks](../TODO.md#release-prerequisites) separate.
