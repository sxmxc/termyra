# Engineering handoff

The owner accepted P7-01 through P7-07 and closed P7 after the [independent evaluation](testing/checks.md#p7-independent-evaluation) and V28 source review. Preserve the [prior approvals](../TODO.md#closed-work), independent playtest archives, owner reference packs and connected gallery at `artifacts/review/people/daylight-index.html`.

## Compatibility

Pair source builds on gameplay 32, inspection 19 and inventory 25. Accounts remains 0.3.0. Use play 25, creation 1 and save 13. Existing play 25 realms take the [in-place update](deployment.md#independent-updates). The corrected crossing choice repins the catalogue on startup. Preserve the pre-update backup for rollback. The development changes from play 24 require [separate fresh realm data](deployment.md#fresh-initialization-for-incompatible-development-builds) for this catalogue. Preserve matching backups and software. Remove retired starting_location settings.

## Next work

[P8](roadmap.md#p8--release-readiness) is next. Use [P13-01](../TODO.md#p8--content-expansion-hardening-and-release-preparation) for content, balance and usability, including connected evaluation through level 20. Keep [campaign designs](design/narrative/README.md) outside Starlight.

## Open verification

Controlled builds cover 135 path improvements and both advanced directions. They do not measure how readily players find and use these options. The [advancement review](product/mechanics.md#advancement) includes a strong level-20 party. See the [diagnostic profiles](../scripts/README.md#just-analyze) for the sample weighting.

The [signed-out menu](engineering/interface.md#signed-out-menu) awaits owner review on both clients. Its update from 0.19.0 needs no realm initialization. The isolated journeys covered both clients, treatment, restart and recovery on Linux. Windows Credential Manager and Secret Service remain unverified. The revised [Verify jobs](testing/checks.md#choose-by-impact), native ARM64 image builds and registry cache reuse still need hosted evidence. GitHub Pages is active. The new installation page awaits publication. The Linux Pagefind 1.6.0 binary needs CPU emulation on this Xeon E5-2650 v2. Remove the temporary css-what override once Astro’s SVGO and css-select dependencies resolve a patched version (8.1.0 or newer) on their own. Keep [external release checks](../TODO.md#release-prerequisites) separate.
