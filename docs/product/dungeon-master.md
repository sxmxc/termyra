# Authoring adventures

Start with [Director](../../crates/engine/src/adventure/director.rs) and [director.json](../../content/play/director.json). The realm loads a validated [play book](../../crates/content/src/play.rs). Issue a new play release for changed data, update the loader and compatible realm ceiling together and retain old books. Issued offers and adventures keep their digest through settlement. No live reload.

1. Board generation draws families and seeds. `Director::issue` prefers compatible [cases](../../content/play/field.json) outside the most recent four departures, then goals absent earlier on the board. Increase `memory` to six to discourage repeats over a longer run. A small pool permits repeats.
2. `situation` replays a separate seed stream. Cause weights are relative. Optional danger and witness chances are 80% and 75%. Without danger, containment falls back to direct work. Without a witness, evidence is physical. Testimony moves guards away from the entrance where possible. Containment skips locked branches.
3. [Generation](../../crates/engine/src/adventure/generation.rs) builds the map. `Director::place` delegates to [Field](../../crates/engine/src/adventure/field.rs) on open routes excluding the keeper. `placement` varies the candidate window. The job always exists. An audit accepts proof and a cordon accepts a stopped danger without a final roll. Failed checks leave Force available.
4. Distinct visited rooms, alarm and safety determine pressure. An alarm or an unresolved danger at `alert_room` alerts new contacts. Safety overrides both. `guard_limit` caps armored attackers in eligible patrols. No clock ticks or rewrites of committed plans. [Settlement](../../crates/engine/src/adventure/inventory.rs) records the successful route. Friendly completions have an 85% seeded referral chance via `followup_percent`. The guide opens side paths and provides proof on conversation.

## Examples for a new release

- Append `{"name":"Forged invoices","skill":"investigation","weight":2}` to causes. A matching background can turn a conversation into proof.
- Append `{"family":"mine","name":"ore tripwire","skill":"sleight_of_hand","effect":"Snare","warning":"Cut the wire to disarm linked traps."}` to field hazards. Each family and peril pair must be unique.
- Copy the rat in [mine enemies](../../content/play/enemies/mine.json) as `ore_rat`, name it Ore Rat, set allies to `["beetle"]` and add its ID to [mine inhabitants](../../content/play/families/mine.json). Weight controls selection. Reuse the validated pattern.
- Append `{"name":"Honed","slots":["Main"],"effect":"Edge","weight":1,"suffix":false}` to [Forge](../../content/play/forge.json) modifiers. It competes with Keen on eligible weapons. Duplicate effects cannot stack. Treasure picks the base first. Forge adds source and per-threat bonuses to a 0–99 draw. Raising the second threshold from 85 to 90 makes a second modifier less likely. Check eligible relics separately. Relevance multiplies matching skill and bane weights.

Run `just test content`. The temporary-data test `content_only_danger_toggle_changes_available_actions` changes only danger chance between zero and 100. Seed 5, offer 0 gains a playable Secure action.
