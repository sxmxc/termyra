# P4-A gameplay interface

**Approved direction and corrective implementation.** This is the canonical design for controlled play in both clients. The audit at revision 7e30445 describes the starting point. The [player guide](../../playing.md) describes the installed controls. The owner authorized the sequence below. Resolve substantive gameplay decisions before changing rules. Preserve authentication, realm choice, creation and roster management except for necessary entry and return integration.

## Reference set

Use the [interactive study](references/termyra/Termyra.html) and [contact sheet](references/termyra/Termyra.pdf). The paired PNGs and cell grids govern both sizes. Use one shared Rust implementation. Keep the study and its sample data outside release artifacts.

## Earlier P4-A design notes

The Termyra reference set takes precedence over these historical studies for all screens. Expeditions remain solo. The former overviews showed four scenes. In the rendered study, changing the board selection updates contract detail in place. Changing targets changes the attack preview. Opening spells replaces the action workspace while retaining tactical context. These transitions matter as much as the static frames. Names, counts, statistics, reward amounts and example abilities illustrate presentation only. Follow [approved gameplay](../../product/gameplay.md) and the pinned rules for actual play.

## Shared language and input

- Keep a compact header with configurable game identity, realm, location and current scene on the left, authenticated identity and actual connection state on the right. Reserve the bottom line for contextual bracketed keys and equivalent browser commands. Change hints with focus and mode.
- Use monospaced aligned columns, compact rows, quiet rules and distinct sections. Give the main task most space and keep related status close. Use flat surfaces without gradients, artwork, ornamental type, oversized cards, dashboard tiles or repeated panel frames.
- Use cyan for headings, keys and focus, a restrained selection fill with a leading marker, green for health, safety, readiness and success, violet for magic, amber for objectives, costs, gold and warnings, red for damage, danger and irreversible loss. Label class resources by their actual names. Use subdued secondary text. Always include numbers, words, cursor or focus indicators that survive loss of color.
- Up and Down browse lists. Enter activates the focused operation. A click on a selectable row has the same inspection effect as moving the cursor. Separate consequential actions from browsing. Keep selection by stable identity, scroll the active row into view and reset only details that changed. Preserve other offsets, drafts and focus on refresh and resize.
- Esc backs out one local layer and restores the invoking control. At the root Esc opens a menu and L explicitly releases control to the roster. Distinguish releasing control, leaving an expedition and abandoning rewards. Never bind a mutation to a redraw, timeout, focus change or disconnection. Cancel stale selections on authority loss, explain why and restore from committed state after reauthorization.
- The mnemonics below describe the target interaction. Offer only working operations with authoritative availability. Explain real unmet requirements. Omit unsupported services and categories. Never add inert controls to fill space. Keep editable fields, chat and browser shortcuts independent of gameplay input.

## Termyra acceptance

The paired grids and interactive reference supersede earlier proposals. Use [shared interface conventions](../../engineering/interface.md) for theme inheritance, tabs and dialogs. The PNGs are visual targets, never runtime assets. The [cell grids](references/termyra/cells/) define the palette and coordinates. The [live gallery procedure](../../testing/checks.md) uses the same Rust controllers as normal play.

At 80×24 the two columns begin at x=2 and 49 and span 46 and 29 cells. At 112×30 they begin at x=2 and 72 and span 69 and 38 cells. The rows begin at 1 and 11 or 1 and 14 respectively. Services and the character occupy the upper row. Chat and presence share the lower row. The current hero travels alone. There are no party controls.

## Four approved scenes

### Tavern

Land at the persistent named safe location when home. Resume an active expedition directly in its committed context. Give the left three fifths to location identity, a brief description and a **Services** list. Place the selected service hint below the list on the CLI and align concise summaries with rows on the web. Keep identity, class, ancestry, level, HP, class resource, armor, gold, party or solo status, conditions and recovery on the right.

B opens the board. R opens available rest options, C the live sheet and I inventory when available. Allow arrow selection and Enter. Selecting a service never spends a resource. Explain recovery effects and any cost before commitment. Return to the same service. Keep offers off the home screen.

### Dungeon board

Show comparable rows with dungeon identity, available level or difficulty guidance, known scope, threat and potential bounty. Keep the selected objective, known inhabitants, conditions and preparation advice distinct from readiness. Show actual party, HP, resources, supplies and relevant risk including permanent death. Distinguish estimates from guarantees. Omit undisclosed fields and explain unknown scope where useful.

At 80×24 use a full-width table and count above a rule, then selected contract left and readiness right. On desktop web keep the table and expedition party left, contract, reward, readiness and preparation control in a right rail. Switching between rows such as Bell Crypt and Salt Warren changes detail without accepting either offer. Handle empty and expired boards explicitly.

Enter or Prepare opens review. A distinct **Depart** submits the selected offer identity and revision. Esc returns through review to board to tavern. Opening, inspecting and returning consume no turns, draws or writes. If availability changes, refresh and require a fresh choice. Never generate a hidden layout to satisfy a preview.

### Exploration

P4-A6 supersedes the old exploration selection model. Keep the dungeon and room, description, visible objects, exits and objective above a separate scrolling Dungeon Master history. Pair the discovered graph with hero meters, carried gold, tonics and expedition keys. Pin the editable prompt and hints below. At narrow widths use the map command and character or inventory views for secondary information.

Draw only disclosed edges. Show unknown endpoints without disclosing the total, lock or secret state until known. A movement command follows a cardinal edge. Discovery can change available commands and edges. Enter submits one command. Tab cycles visible completions and Up recalls recent commands. Keep slash chat separate. Combat suspends editing until control returns. See the [command reference](../../playing.md#exploration-commands).

The room footer reserves exits, objective and loose supplies. Use [ and ] for long room text and Page Up or Page Down for history. The shared Ratatui widget keeps the cardinal grid fixed, scales cell spacing and clips to a cursor-centered viewport when necessary. Cycle visited rooms with arrows or Tab and inspect the full name below the chart. The route starts at the hero and excludes fog and closed gates.

The [tui-nodes 0.10 manifest](https://docs.rs/crate/tui-nodes/0.10.0/source/Cargo.toml) allows Ratatui 0.30 with default features disabled. Our map needs exact terminal cells, symbols on partial edges, a selected coordinate and labels that fit the available spacing. Drawing directly to a [Ratatui buffer](https://docs.rs/ratatui/0.30.2/ratatui/widgets/) keeps this logic shared with WASM and avoids adding a graph dependency. Existing panels, wrapped paragraphs, meters, scrollbar and textarea handle the surrounding interface.

### Combat

P4-A7 uses the owner-supplied Termyra Combat Pack for the tactical screen. Compare the 80×24 native and 112×30 Ratzilla pairs in artifacts/review/index.html. The [controls and class menus](../../playing.md#tactical-combat) follow the pinned discipline. At small widths shorten actor labels and retain duplicate numbers. Keep full names in inspection. Enemy responses appear immediately in history. There is no extra acknowledgment turn. Outcome panels dim the resolved battlefield, hide stale actions and let L open final history. Split initiative at the round boundary and mark delayed actors with an asterisk. Emphasize changes together for 850 ms using shared Ratatui styles and one timer per exchange. Reduced motion skips the emphasis. Keep the record available in both modes.

Keep a dedicated tactical screen even for one hero and one enemy. Lead with round, active actor and room. Upper left shows enemy rows with target marker, HP, known defenses and disclosed intent. Show the selected action, legal target, authoritative hit chance, damage and cost where known. Upper right keeps party resources and ordered initiative with the active actor marked in text. Separate target, acting combatant and keyboard focus visually.

Below both columns retain a full-width scrollable history with actor, action, roll against defense, amount and outcome. Keep the reader's position when new events arrive and indicate unread results. Below history use a horizontal action strip and persistent contextual footer. Reference categories are [1] Attack, [2] Spells, [3] Items, [4] Defend and [5] More. Adapt to real class actions and quick-action availability. Numbers select categories locally.

Opening spells replaces the upper-left list with ability, cost and effect rows. Keep party, order, history and strip in place. Change the footer to describe spell selection. Return to target choice for targeted actions. Arrows or a click select a legal target and refresh the preview. A sole target may be highlighted automatically. Enter explicitly confirms the chosen action. Esc cancels locally, L focuses history and inspection must be keyboard accessible. Keep native browser Tab traversal. Never auto-submit a player turn. Surface rejection, unavailable resources and lost control without advancing combat.

## Additional layouts

The owner authorized these interfaces together at checkpoint 5. No supplied frame defines them. Each needs its own controller, return path and subsequent rendered review. Proposed layouts follow.

| Scene | Primary workspace | Supporting information and return |
| --- | --- | --- |
| Live character sheet | Current identity, attributes, defenses, resources and conditions | Equipment, abilities and grant sources in inspectable detail. Keep creation point costs out of play. Return to caller without a turn. |
| Inventory | Carried stacks, quantities and equipped state | Selected item effects, restrictions and legal operations. Inspect freely and confirm use in its actual context. |
| Encounter resolution | Outcome, decisive events and consequences | Remaining resources, gains or losses and next legal step. Return to room or follow the terminal outcome. |
| Expedition completion | Objective result and route summary | Distinguish completion and extraction, show carried gains and link to the receipt. |
| Defeat and recovery | Cause, survival status and consequences | Show only authorized Normal recovery or final Hardcore memorial and roster return. Never suggest recovery after permanent death. |
| Reward settlement | Read-only committed receipt with itemized changes | Show resulting balances and history identity. Return home or to the appropriate roster. Reopening never grants rewards. |

## Platform adaptation

**Native.** Use terminal cells and grapheme-aware clipping. Design first at 80×24 with aligned split panes, ASCII dividers, > selection, labeled gauges such as [####----] and numeric values. Spend extra rows on choices, map and history, extra columns on descriptions and comparisons. Below baseline stack or switch panes with visible navigation, keeping identity, danger, active turn, resources, selection and confirm/cancel reachable. Restore layout and selection when enlarged. Respect terminal font, palette, default background, ANSI and monochrome. Require no font installation, emoji, special glyph widths, pixel metrics, true color or terminal reconfiguration.

**Browser.** Preserve the same composition with Ratzilla, named controls, keyboard and pointer selection, accessible text and a visible focus outline. Check zoom, resize and high-density scaling.

## Changes by subsystem

| Boundary | Current constraint and proposed correction |
| --- | --- |
| Engine and content | Separate home services from the four-slot offer array. Give opportunities, features, exits, actors and actions stable identities. Derive legal choices, requirements and previews from the same rules as execution. Track discovered topology durably. Expose per-actor initiative, committed intent, known traits and structured outcomes for each encounter. Keep narrative content separate from mechanical fields. |
| Realm and storage | Replace formatting in apps/server/src/characters/play/scene.rs with authorized, visibility-filtered projections. Derive owner, realm and control epoch from trusted state. Supply bounded read-only history and receipts. Revalidate identity, target, cost and revision on submission. Keep atomic state, RNG, history, progression and settlement, deduplicated retries and acknowledgment after commit. |
| Protocol | Keep explicit play v11 compatibility checks in crates/protocol/src/play.rs. Replace generic Scene strings, 8 details, 6 log entries, 9 choices and Depart0–3 with typed scene variants, stable action and subject IDs, optional disclosed facts and structured event pages. Retain message byte limits through bounded paging tied to revisions. Validate the shared decoder on both targets, errors and retry behavior. |
| Native client | Move play out of accounts/roster.rs and accounts/view/roster.rs. Route controlled state to independent scene controllers and cell layouts. Reuse shell, focus, gauge and scrolling primitives. Keep roster acquisition and return separate. |
| Web client | Share all Ratatui controllers and rendering. Project focus, text input and accessible pointer targets through the browser adapter. |
| Compatibility | Retain legacy readers, pinned content and rules, seed, algorithm, draw state, ordered command history and release-specific behavior. Adapt existing saves without rerolls. Keep absent historical facts unknown. Prove old tavern, dungeon, mid-turn, completed and fallen saves across resume and retry. Never silently repin or rewrite history. |

## Decisions and scope

- **Controls.** Checkpoint 2 uses C for sheet and I for inventory at home. Enter prepares and D departs. The existing installation retains its original controls. Review the corrected interaction with both layouts.
- **Board and discovery.** The current Bell Crypt family has four fixed threat and reward bands and generates five through eight rooms at departure. Keep world difficulty fixed and assess readiness separately. Resolve new modifiers, frontier disclosure and missing discovery history when needed. Separate a configurable content range from the current construction restriction.
- **Interactions.** Existing pickups and hazards support a limited interaction list. Descriptive features do not implement the study's chalk inspection, skill checks or locks. Approve any new effects, failure alternatives, objectives and costs before adding them.
- **Tactics and balance.** Current duels have two initiative values, one paid class ability, basic attack, defense and quick tonic. The study's multiple enemies, companions, intent examples, free Fire Bolt and spell values confer no new rules. Decide depleted Mage options, zero-damage hits, odds and intent disclosure, log depth and timing of expanded targeting. Keep existing manual play and defer later party systems to their authorized phase.
- **Progression and releases.** Decide when existing characters pinned even at home may opt into new content, how to handle incompatible saves and which secondary scenes can ship with existing mechanics. Review the six designs together. Preserve current rules until a compatible transition is approved.

## Private character inspection

Use the supplied Termyra Sheet Pack for the six tabs and inspection overlays. Compare all 16 pairs per platform under P4-A8 in artifacts/review/index.html. Keep one active table, a contextual explanation, persistent meters where space allows and a centered, scrollable dialog. On compact displays inspect Status on Overview. Show the actual package, chosen skill source, inventory, dungeon and current resource state. A row describes a capability without casting, equipping or advancing play. See [sheet controls](../../playing.md#live-character-sheet).

## Corrective sequence and acceptance

1. **P4-A0** — Foundation and compatibility are authorized. Resolve decisions needed for the next increment before changing code. Characterize old saves, rejection, retries and visibility. Establish typed contracts and adapters incrementally with the first scene.
2. **P4-A4** — Tavern and controlled entry or resume. Prove service navigation, recovery feedback and safe return.
3. **P4-A5** — Board, changing selection, preparation, cancellation, stale offer and explicit departure. Compare state and RNG before and after browsing.
4. **P4-A6** — Exploration, interactions, legal exits, map disclosure, backtracking and resume.
5. **P4-A7** — Solo combat, selection, preview, cancellation, manual confirmation, history, depleted resources and interrupted turn.
6. **P4-A8** — Owner approved the live sheet at 85fb450. Review A9 inventory separately before encounter resolution, completion, defeat and recovery, then settlement. Preserve existing controls and mechanics.
7. **P4-A14** — Review the integrated journey across clients, including reconnect, restart, rejection and exactly-once settlement. Reconcile outstanding gaps before proposing resumption of P4-INFRA or later gameplay. No cutover is authorized here.

Checkpoints 1–4 are accepted through 927463b. A9 retains the accepted layout and awaits final owner review. Check cache command entry, duplicate equipment, conditional effects and return selection. Compare all 24 native and browser pairs under inventory in artifacts/review/index.html. Preserve the six-tab sheet for inspection, with a separate confirmed operation for any change. For each remaining review, provide the following evidence together.

1. Identify the approved frame or approved additional design, revision, state or fixture, dimensions, display mode and client.
2. Capture actual production CLI output and browser rendering using real play or deterministic fixtures through production presentation code. Label reconstructed PTY cells. Exclude credentials. A study rendering or independent mock cannot establish acceptance.
3. Pair each client capture side by side with its own reference at comparable scale. Include meaningful alternate selections and constrained states. Explain deviations, interaction results, remaining limitations and unverified cases.
4. Check CLI at 80×24, 100×30, 120×40 and 160×50, ASCII, ANSI, monochrome and below-baseline shrink and recovery. Check browser desktop, narrow and zoomed views, keyboard, pointer, focus, independent scrolling and text selection. Exercise long, empty, unavailable and interrupted states where relevant.
5. Record the owner's decision and any required revisions. Use focused checks while iterating. Reserve wider isolated journeys for meaningful integration boundaries. Passing automation alone cannot close a visual checkpoint.

## Audit traceability

The baseline is the implementation audit at revision 7e30445. Evidence below covers a72586a and native layout revisions 962153b and 786dd45. The owner approved checkpoint 2 at c77aa1b. No additional deferrals have been approved.

| Finding | Correction and evidence | Remaining work |
| --- | --- | --- |
| Tavern tied to four offers, numbered departures | Home, services and private board separated. Six-offer engine test reorders IDs. Both clients select the second row and submit ID 17 only after review. | Checkpoint 2 approved. Current release still authors four offers for one theme. |
| Pinning, migration and durable retries | v1 home and mid-turn adapters, v2 writes. Disposable PostgreSQL checks preserve pinned board and RNG through rejected departure and duplicate rest, session replacement, rollback and settlement. | Rehearse archived outcome and legacy history playback across versions before rollout. Content upgrade policy remains open. |
| Roster rendering and generic wire state | Dedicated native and web gameplay controllers, typed v5 tavern, board and rest projections. Strict decoder and generated declaration checks. | Replace formatted expedition details, actions and latest event strings during checkpoints 3–5. |
| Threat and variety | Display fixed world tier separately from current HP, resource totals, supplies and recovery. Rest preview tested across kits. | Progression-aware opportunity selection and wider objective variety remain open. No silent scaling. |
| Decorative features, room limits and map | Explicit family graphs, optional leaves, deterministic discovery and guaranteed boss. | Approved at 927463b. |
| Duel, single paid ability, incomplete feedback | Legacy duels retained for pinned runs. | Tactical combat approved at 927463b. |
| Live data and outcome presentation | A8 private reads and A9 paged inventory replace fixed package assumptions. Controlled changes use the saved revision and the same gear calculation as comparisons. | Review A9, then later outcome milestones. |

Use the [Ratatui 0.30.2 layout API](https://docs.rs/ratatui/0.30.2/ratatui/layout/struct.Layout.html) and [widgets](https://docs.rs/ratatui/0.30.2/ratatui/widgets/) as in the native tavern. Keep list selection and table viewport separate from simulation. For exploration and combat reserve stable regions for the current decision and resources, let history or map detail scroll independently and use an overlay only when it preserves essential context. Preserve numeric gauges and ASCII focus markers across color modes.
