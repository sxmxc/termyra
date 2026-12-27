---
title: Items and equipment
---

A starting weapon needs a name and proficiency requirement, a place in the pack and a combat effect. Follow one ID through all three lists. These excerpts show one complete entry from each array.

## Define a weapon

### 1. Choose who can use it

[Creation weapons](https://github.com/sxmxc/termyra/blob/main/content/items/weapons.json) define the name and required training.

```json
{"id":"dirk","display_name":"Dirk","required_proficiencies":["blades"]}
```

Every listed [proficiency](https://github.com/sxmxc/termyra/blob/main/content/proficiencies/equipment.json) is required. Use an empty array for an unrestricted item. To issue a new weapon, give it a new ID and replace the weapon in a [package](https://github.com/sxmxc/termyra/blob/main/content/equipment/packages/rogue.json) for a proficient class. Each package needs exactly one weapon. Reference the package in the class’s `starting_packages`.

### 2. Describe carrying and wearing it

[Weapon goods](https://github.com/sxmxc/termyra/blob/main/content/play/goods/weapons.json) supply weight and slot. A two-handed weapon like the warhammer also sets `two` to true.

```json
{"id":"dirk","weight":1,"description":"Roll the weapon die and add your attack attribute.","slot":"Main"}
```

### 3. Set the actual effect

[Weapon gear](https://github.com/sxmxc/termyra/blob/main/content/play/gear/weapons.json) gives the dirk its attack style, weapon die and damage type. Changing the die changes play compatibility.

```json
{"id":"dirk","effect":{"Weapon":{"style":"Finesse","die":"D4"}},"element":"Piercing"}
```

Test with a proficient wearer and one without the training. Inspect the weapon comparison and the damage roll in combat. For items found only during play, supply the display name and proficiency keys directly in the goods list.

## Other effects

Main-hand power adds to attack and damage. A bane list grants two extra weapon damage against the named enemy IDs only. Magic modifies accuracy and damage for nonphysical techniques. It leaves Piercing, Bludgeoning and Slashing unchanged. Defense adds armor class. Skill equipment adds one to that check. Personal goods have no active effects. Materials stack to 20 per provenance and location.

A good with `"skill": "arcana"` adds one while worn. Without a slot it works while carried, once per skill. Omit skill for ordinary possessions.

## Consumable goods

Add `usage` to a good to make it consumable. For example, [Pearl brine](https://github.com/sxmxc/termyra/blob/main/content/play/goods/supplies.json) heals three HP and treats Fever. A conscious member with Fever can use it even at full HP.

```json
{
  "id": "brine", "name": "Pearl brine", "weight": 1, "stack": 54,
  "usage": {"combat": "Quick", "healing": 3, "treats": 1}
}
```

Supply at least one effect. `healing` restores HP, `restore` gives up to eight class points and `treats` names a condition by ID from [field.json](https://github.com/sxmxc/termyra/blob/main/content/play/field.json). Omit `slot`, `skill` and `description`. The loader derives the description from the effects.

Omit `combat` for use outside fights only. Choose `Quick` or `Main` to allow the acting member to spend that action on the item. The catalogue allows up to eight combat-usable goods. Reference the same good ID in shop listings and [family stock](/termyra/authoring/contracts/).

## Treasure and trade

[Family tables](https://github.com/sxmxc/termyra/blob/main/content/play/treasures/families.json) contain common, uncommon and rare pools. The seed, room and reward source determine the draw independently of combat. Threat, encounters and revealed caches favor better pools. Elite leads improve the odds of high-quality finds. Encounter rewards follow the defeated group. Walking into a room that a guard left earns no victory drop. Preserve IDs in released definitions.

[Market](https://github.com/sxmxc/termyra/blob/main/content/play/market.json) belongs to the gameplay snapshot. Reference one known item per listing and set its unit price in gold (2–1000). Basic goods are always stocked. Special goods sell once per stock refresh. Valuable goods can only be sold or bought back. The merchant rounds resale down unless the listing specifies a price. Omit personal effects that cannot be sold. The upgrade price buys ten additional storage slots, up to 90.

Optional advanced treasure pools join rare rolls from threat 3. Optional resale must be positive and below the listing price.

## Generated equipment

In [forge.json](https://github.com/sxmxc/termyra/blob/main/content/play/forge.json), `pools` controls base item thresholds, threat and source contributions, advanced tier and one-in-N chance. `tuning` controls generated quality separately. Set `modifier_strength`, `bane_damage` and `value_per_effect` for generated properties. [Market](https://github.com/sxmxc/termyra/blob/main/content/play/market.json) sets resale percentage and the referral discount in gold.

On a modifier, restrict eligible rolls with `bases` alongside slots. For example, `{"Path":["assassin","BreakMark",4]}` requires the Assassin path to use the bonus. `Class` takes a class ID in the same position. Supply only proficient bases for that class. `On` takes just the trigger and amount. A roll stores the resolved effect, never a pointer to a mutable pool.

In [forge.json](https://github.com/sxmxc/termyra/blob/main/content/play/forge.json) add eligible bases and families to a material. Mythril is available for selected bases in the mine, archive and crypt. The material adjusts weight and value independently of conditional effects. Cover each wearable family treasure, including advanced drops. Use signed weight adjustments from −3 through 3 and a value premium up to ten.

Set a positive modifier draw weight, eligible slots and a typed effect. A suffix changes short naming. Weapon banes against leads drawn for this visit and matching class and path effects get five times normal weight. Only the assignment prize gives this preference to a skill matching the request. Wearable uncommon and rare family bases with sale quotes can appear as forged consignments on completion.

For a unique, choose a base in the family’s rare or advanced pool and two to four compatible effects. Use at most one conditional property per relic. An ordinary modifier can use `{"On":["Brace",3]}` in its effect field. BreakMark, Brace and Rescue accept 1–4 and Disrupt accepts 1. Only Rare and higher ordinary rolls can draw one.

Compare [Fault Line](/termyra/reference/unique/fault-line/) for a weapon with a magic drawback. Check both wearers and sale prices before [validating the catalogue](/termyra/authoring/validation/).
