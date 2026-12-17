# Pre-P4 handoff

P0–P3 are complete. Both clients support accounts, authorized realm entry, creation, inspection, control and lifecycle management. Selection ends at the controlled sheet. No playable location, recruitment, adventure, combat or chat exists. [Roadmap](roadmap.md) and [backlog](../TODO.md) govern delivery.

## Next action

Hold P4 implementation. Begin DESIGN-01 with the owner using [discussion 1](product/mechanics.md#1-dice-and-resolution). Walk a meaningful check, tie, rejected action and alternate path. Continue with RNG and replay, actor statistics, consequences and party compatibility. Record explicit scope, deferrals and approval before P4-01. Do not assume recommendations are approved.

[Gameplay](product/gameplay.md) and [ADR 006](decisions/006-location-and-time.md) replace the mandatory guild landing with a configurable starting tavern and direct resume. Keep the founder as ownership root. P3 capacity checks remain in code. Reconcile reopened companion policy before P6. Decide initial placement for existing characters at P5. Gate paid hiring on currency support and public departure on real terminal settlement. Preserve old content and receipt semantics.

## Command reference and CLI follow-up

The [root guide](../README.md#launch-the-native-cli) links to [individual recipe entries](../scripts/README.md). The tooling test checks coverage against just and falls back to grouped recipes when just is unavailable. All 40 recipes passed dry runs. The coverage test passed with and without just. The fast check, CLI tests, rustfmt and CLI Clippy passed.

The training pane now budgets for the full “Background choice” label. The regression test failed before the fix. A disposable Linux PTY journey created a Tiefling Mage with Gravekeeper, inspected and selected the character, scrolled to the last item and recovered from an undersized terminal. Checked selection at 80×24, 106×26, 110×26 and 209×52. The isolated fixtures were removed. Windows Terminal was not exercised. No changes to realm state, protocol or browser rendering were required.

## Inherited pre-P4 assignment

Stage A b56f7e1 introduced [impact tiers](testing/checks.md) and disposable checks. Stage B 856bc17 added [commands](../scripts/README.md), [daily development](development.md), [configuration](configuration.md) and [operations](deployment.md). Stage C changed documentation only. Resume development with just doctor, just up and just status. Update web with just rebuild web. Test a focused decoder with just test-web Roster.

Linux evidence includes fast checks, pre-setup help and rejection with no executable search path, guarded command selection, generated declarations, targeted Clippy, Python syntax, filtered roster and real Mailpit delivery. Two concurrent isolated fixtures kept distinct SQL rows and inboxes. Forced failure removed one while the other stayed usable. No developer containers were started or stopped. The working realm tag and volumes remained in place.

Disposable setup twice, cluster backup with a synthetic row, readiness, status, CA copy, restart and down/up preserved the row, configuration bytes and public CA. A cached web build initially left the old container ID in use. Targeted recreation corrected it. Verified running image IDs for web and both realms. Native Caddy with Vite and a real account process returned HTTPS readiness and delivered a CSS update over verified WSS. The watcher, physical Windows console, PowerShell and external deployment remain unverified. See DX-02 and OPS-01/02. The combined CI path awaits CI. No full workspace, full deployment, gallery or P3 acceptance rerun. Documentation checks cover relative links, headings, stable IDs and sequencing.

## Inherited evidence and risks

The P3 handoff at 657ed7a records prior full workspace, PTY, Chromium, HTTPS, deployment and gallery results. The disappearance of working containers during P3 remains unexplained. Retained events confirm cleanup of a separate disposable project only. Never reproduce it against working data. Keep target/p3-before, target/review and target/p3-discussion.md. Preserve .env and matching database and CA state.

Deploy realms before character v3 clients. Admission remains v2. After interrupted confirmation inspect the roster before retrying. Larger catalogs must fit 4096-byte messages and maintain pinned releases. Legacy or oversized profiles retain basic inspection. Keep new effects explicitly unavailable until approved. For service changes use the smallest affected checks. Never repurpose a working stack as a fixture.
