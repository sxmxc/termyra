# Termyra · DIST-01 engineering complete

On 2026-12-20 UTC, after P5 closure at b537d23, the authorized minor increments landed in ec780ff. Native and browser client 0.7.0, Accounts 0.3.0 and unchanged realm 0.6.1. Gameplay 21, inventory 19, play content 9 and save format 2 remain unchanged. P6 is next and unstarted. The P5 record below describes its own checkpoint.

## Distribution evidence

- The owner tested the distributions on Windows and Linux and confirmed that both worked as expected. The report did not specify CPU architectures or installation methods.
- Cargo-dist 0.34.0 generated stable client-only CI. Checked generation, plan, version mismatch refusal and the Linux x86_64 archive with simulated release metadata and checksum. Ran the extracted binary outside the checkout. Verified offline first launch, profile editing and selection, CA isolation, session restoration and rotation, 80×24 and larger screens and resizing.
- Verified native and WASM builds, focused Clippy, protocol and Accounts tests, tooling, PKI and versions. The native vault rotation test rejected the host /tmp/.git marker and passed with the same binary in an offline container with a clean temporary directory. Integrated `just check` and `just hygiene` passed with the account recipe documented.
- Rehearsed [installation and upgrade](deployment.md#self-hosting-archive) outside the checkout on Linux amd64 with two local image sets, from a pre-bump rehearsal build to ec780ff. Verified open, invite and closed modes with Mailpit, invalid, expired, revoked, concurrent and replayed invites, rollback after failed signup and existing access. Chromium created a character and the native archive entered an expedition. Verified restart, backup, third realm provisioning and upgrade with matching CA roots, realm bindings and resumed play. Removed disposable services, volumes and trial images. The local archive in target/server-package is rehearsal-only and depends on those removed images.
- The local rehearsal did not change a live installation, publish artifacts or exercise a fresh VM, public registry or GitHub-hosted release. macOS and ARM execution remain unconfirmed. Follow the [owner release procedure](development.md#application-versions) after rights and permissions review. Verify native artifacts and anonymous multi-platform pulls before approving a bundle.

---

# Termyra · P5 closure

P0–P4 remain accepted, including P4 at 72f5f5b. P5 closed on 2026-12-20 UTC under the owner's conditional authorization after corrections and a focused replay. This records agent verification. It does not attribute the replay or a new visual review to the owner.

Started on main at af82206. Cargo-dist hygiene landed in 0415d00. The concurrent 5fc9bef commit includes the initial field and release changes alongside distribution work. Closing gameplay revision f250147, patch preparation ec7ee2d. Client and browser 0.6.1, realm 0.6.1, Accounts 0.2.1. Gameplay 21, inventory 19, save 2, creation 1, play content 9. Preserve historical books. An issued offer keeps its original placement through settlement.

DIST-01 is concurrently in progress. Preserve its packaging, registration and client work. [P6](roadmap.md#p6--living-campaign-and-rpg-depth) is unstarted. P7 and P8 remain planned.

## Corrective replay

Seven starts and seven settlements on disposable Ashenfall with verified TLS, Chromium and the native terminal. Used the existing isolated journey harness with interactive controls in place of scripted adventures. Quick-created Aster, a dwarf Bard. Added 1,600 XP and 65 gold once at home, verified play release 9 and used ordinary promotions to reach level 12. Hired through Company and promoted Tal with earned training options. No offer, seed, position, roll, enemy or outcome edits. Early hires were low level. The later mixed company included a veteran Ranger. All examples below are from the pre-bump build. Final wording and regression tests followed.

| Contract | What changed the decision |
| --- | --- |
| Twice Buried, Hard, Glass Garden | Canceled Force at Rina's 8 → 7 HP preview. History 13 vs 14 and Investigation 8 vs 10 both failed. The remaining choice was Force or an alternate bounty. Read the writ, stopped the pollen sac and signed the lower altar accord. Continued from browser in the terminal. The receipt paid 26 gold, spared the keeper and left false deaths undone. |
| Breath of Rust, Standard, Mine | Vented the pump. Helping the healer earned sworn proof about fertilizer. Escaped the Deep Borer, returned to the job and filed the spore report without a roll. The journal named the ally referral. |
| The Dead Post, Deadly, Mine | Selected that keeper-free referral. Talking to the courier immediately proved the dispatch case. Persuasion won support. Failed Secure left only Force at the pump. Accepted the alert instead, fought through armored patrols and filed the report after seven visited rooms. |
| The Empty Wagon, Standard, Mine | Bypassed the carter and searched branches. Physical investigation failed. Engineering with origin training still resolved the cargo report for two bonus gold. |
| A Price in Salt, Deadly, Archive | Forced the hidden sentry at 70 HP. Lost one HP, gained fever, removed a patrol and earned automatic resolution. The receipt recorded a perimeter around the hostage camp without claiming rescue. |
| Two Keys, Hard, Archive | Tal secured the spillway for four gold. The deed split surface and underground rights. Physical proof allowed the report without a second roll. |
| The Last Knock, Hard, Mine | Aster recognized the sawn props through training. Persuading the foreman brought the Athletics DC to 9 with proof. Switched lead to Vara for the rescue. The journal recorded the crew climbing out and another referral. |

Rina remained selected after reserve and Gear. After redeployment the merchant comparison named Rina and showed Sword to Warhammer, 1d8 to 1d10. The loan equipped and her sword and shield stayed in her kit. Corrected the two-hand warning to avoid assigning her shield to the player. Live history identified the two rats, targets, misses, guard, costs and damage in order. Expanded history showed all three Rain of Arrows rolls.

The jobs gave different decisions and understandable consequences, especially the choice between an accord and forcing the original task. Four reports in seven still felt repetitive. Rain often swept a group but cost two Focus. One armored rat survived a miss and crushed Vara for eight after Cutting Note missed too. A Sentinel resisted piercing and survived at one HP. Rina's hammer exploited its weakness in another fight. Free Pinning Shot recovered Focus. Defend granted Guard but the warned foe fell first. Most later fights ended in round one. No demonstrated need for a tonic, sustained scarcity or new summoning case. I would take another referral to follow the ally. P6 can deepen that relationship, spending decisions and case variety. Leave long-run balance to P8.

## Verification

Focused pre-bump P5 source isolated from concurrent DIST-01 work. Engine, content including 40 expedition tests, protocol, native and WASM Clippy and both server scene budgets passed. Sample envelopes reached 3,962 bytes in combat and 3,403 in exploration. The isolated PostgreSQL legacy upgrade passed. Forty native tests passed directly. The same vault rotation binary passed separately in an offline container with a clean sticky /tmp after rejecting the host /tmp/.git marker. The P5 change did not touch vault policy. The P5 snapshot passed `just check` and the actual checkout passed `just hygiene`. During concurrent DIST-01 development the shared `just check` flagged missing documentation for the new account recipe.

Across the same 24 generated boards per configuration, shortest open route ranges for short, medium and long jobs changed from 1–6, 1–5 and 1–5 steps to 1–6, 1–8 and 1–14. These placement observations are separate from player evidence. No full gallery, deployment or broad campaign rerun. No owner installation changes. For a P5-only maintenance window check vacancy with `just realm list`, run `just db-backup`, `just rebuild realms`, `just rebuild web` and `just status`. Launch `just cli` and reload the browser. Retain matching data and images for rollback. Review DIST-01 separately before using a shared checkout.

## Focused replay · 2026-12-19 UTC

Historical release 8 evidence at af82206 includes arranged Twice Buried cases, both Force previews at 1 HP, repeated rejection, survey and patrol settlement, referral restore, eight disposable PostgreSQL cases and a seeded cross-client journey with an arranged injury and realm restart. Keep the existing field gallery and earlier P4 approvals, balance tables and deployment evidence in that revision. The independent P4 report in artifacts/playtest and P5 report at fcdaa63 in the sibling termyra-playtest-p5 directory both scored 6/10 over 15 starts. P5 had five additional focused outings, two handoffs and only one keeper across the sample. The shorter corrective replay is unscored and cannot replace either evaluation.
