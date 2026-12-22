# Engineering handoff

The owner accepted the opening P6 mechanics at 38cab74. P6 is complete under conditional authorization after focused verification of the V20 corrections. Preserve the [prior approvals](../TODO.md#closed-work), independent P4 and P5 evaluations and owner reference packs.

## Compatibility

Pair source builds on gameplay 32, inspection 19 and inventory 25. Accounts remains 0.3.0. Use play 25, creation 1 and save 13. The development changes from play 24 require [separate fresh realm data](deployment.md#fresh-initialization-for-incompatible-development-builds) for this catalogue. Preserve matching backups and software. Remove retired starting_location settings.

## Next work

The owner accepted P7-01 through P7-04. [P7 implementation](../TODO.md#p7--campaigns-class-identity-and-company-progression) is complete through P7-07, including the V27 corrections. Independent evaluation and final owner acceptance remain pending. The local connected review gallery is at `artifacts/review/people/daylight-index.html`. Keep `just verify story` for the isolated workshop and crossing. Keep [campaign designs](design/narrative/README.md) outside Starlight.

## Open verification

Controlled builds cover 135 path improvements and both advanced directions. They do not measure how readily players find and use these options. The [advancement review](product/mechanics.md#advancement) includes a strong level-20 party. See the [diagnostic profiles](../scripts/README.md#just-analyze) for the sample weighting.

The [signed-out menu](engineering/interface.md#signed-out-menu) awaits owner review on both clients. Its update from 0.19.0 needs no realm initialization. The isolated journeys covered both clients, treatment, restart and recovery on Linux. Windows Credential Manager and Secret Service remain unverified. The revised [Verify jobs](testing/checks.md#choose-by-impact), native ARM64 image builds and registry cache reuse still need hosted evidence. GitHub Pages is active. The new installation page awaits publication. The Linux Pagefind 1.6.0 binary needs CPU emulation on this Xeon E5-2650 v2. Remove the temporary css-what override once Astro’s SVGO and css-select dependencies resolve a patched version (8.1.0 or newer) on their own. Keep [external release checks](../TODO.md#release-prerequisites) separate.
