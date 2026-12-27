---
title: Equipment, trade and storage
sidebar:
  order: 10
---

A better piece for one member can be a poor trade for another. A two-handed weapon might cost your front fighter a shield. A lighter helmet might free enough weight to bring a tonic home. Check what changes for the wearer as well as what fits in the pack.

Press <kbd>I</kbd> at the inn or type `inventory` between fights. A worn item still appears in the pack and counts towards weight once. Check the **state** of the stack before you move it. A find from this expedition is still at risk, even on a companion.

| Task | Start here |
| --- | --- |
| Inspect a stack or compare wearers | [Inventory actions](#inspect-and-compare) |
| Equip an item or replace a slot | [Equipment](#equip-or-replace-a-piece) |
| Lend or retrieve a piece | [Company loans](#lend-gear-and-recover-a-loan) |
| Sell, buy back or store | [Orla’s counter](#merchant-and-storage) |

## Inspect and compare

1. Use <kbd>Tab</kbd> to change category and <kbd>Up</kbd> / <kbd>Down</kbd> to highlight an item. <kbd>Enter</kbd> opens its actions. Check [the item’s own properties](/termyra/interface/inventory/) first.
2. Use <kbd>Q</kbd> / <kbd>E</kbd> to choose a wearer, then <kbd>C</kbd> to compare. The new totals belong to that member. Comparing something already worn previews taking it off.
3. Check which slot would change and what would come off. If blocked, check the required [proficiencies](/termyra/reference/proficiencies/) and whether both hands are free. <kbd>Esc</kbd> cancels.

[![Steel Pit Helmet compared with an empty head slot](/termyra/screens/compare.webp)](/termyra/screens/compare.webp)

*The green +1 belongs to armor class. The proposed attack stays the same.*

## Equip or replace a piece

- **From the pack**, choose **Equip**. For a ring choose I or II with <kbd>Left</kbd> / <kbd>Right</kbd>. Confirm with <kbd>Enter</kbd>. A two-handed weapon puts your shield back in the pack.
- **From a slot**, press <kbd>K</kbd>, select the worn piece and choose **Replace**. <kbd>I</kbd> returns to inventory.

## Lend gear and recover a loan

1. Select a loose item, switch to an eligible companion and confirm **Equip**.
2. To get it back, open **Company**, select the borrower and press <kbd>G</kbd>.
3. Remove or replace the loan. The same piece returns to your pack.

Leave room before dismissing someone. A companion’s personal kit goes with them.

In the field type `company` to reach a deployed borrower. Wait until the fight ends to change gear. In combat <kbd>B</kbd> lets you inspect the pack and <kbd>3</kbd> lets the acting member [use an item](/termyra/playing/recovery/#treat-a-member).

## Inventory and loot

Type `loot` to see what’s in the room. Press <kbd>:</kbd> in the cache to enter a command. <kbd>Tab</kbd> completes a name and <kbd>Up</kbd> / <kbd>Down</kbd> recalls previous commands. Short names work. If several things match, select one with the arrows and <kbd>Enter</kbd>.

| Task | Example |
| --- | --- |
| Inspect or compare a find | `inspect gravebound blade`, `compare warhammer` |
| Collect or put down a quantity | `take 2 iron`, `drop 2 iron`. Adjust with <kbd>Left</kbd> / <kbd>Right</kbd> before confirming. |
| Change equipment | `wield sword`, `wear mail coat`, `equip ring`, `unequip shield`, `remove main hand` |
| Review the exit and later the receipt | <kbd>R</kbd> in the pack, then <kbd>I</kbd> and <kbd>R</kbd> at the inn before the next departure |

Capacity is 20 plus twice your Strength score. Each tonic weighs one. Keys weigh nothing and expire on return. **Take all** collects eligible loot in room order, including gold and partial stacks. Use a [targeted command](/termyra/playing/exploration/#field-interactions) for story choices. Make space and try again for the rest.

Only unworn items can be dropped in a dungeon. Return to that room to retrieve them before leaving. Finds and supplies brought from home occupy separate stacks. Choose which stack to use or drop. [Check settlement](/termyra/playing/exploration/#journal-and-withdrawal) before giving up a trip. Rescue or Normal revival loses expedition gold and finds, leaving empty slots where those finds were worn.

## Tools and generated properties

Starting implements grant their skill bonus **while worn on the back**. A [Travel Lute](/termyra/reference/equipment/travel-lute/) adds one to Performance. A Spellbook aids Arcana and a Glass Focus aids Investigation. Your class abilities still work with the slot empty.

[Tools](/termyra/reference/equipment/#tools) work from the pack. A Lockpick adds one to Sleight of Hand, a Field Journal to Investigation and a Herb Pouch to Medicine. Spare tools for the same skill give no further bonus. Stored items have no effect.

Two pit helmets can weigh different amounts. Steel lightens a helmet and iron makes it heavier. Rarity tells you how many modifiers a rolled piece carries. The short name can show only one, so inspect the full list before selling.

Read any conditions on a property. For example, a ring **of the Guardian** grants a Ward when a Guardian defends. A different wearer can use the ring without gaining that protection. Check the [materials and modifiers](/termyra/reference/forge/) alongside the wearer’s [specialization](/termyra/reference/specializations/).

## Merchant and storage

Before buying, compare the cost with [hiring another companion](/termyra/playing/company/) or [retraining](/termyra/playing/characters/#retraining). Resting at the inn is free. A tonic is most useful when you need treatment away from home.

After you complete a job, check the top of Orla’s Buy tab for up to two forged pieces. Each is sold once. Compare the actual bonuses for your intended wearer before spending gold. If you leave a piece on the counter, completing another expedition replaces the selection. Resting, withdrawing or reconnecting keeps it available.

1. Press <kbd>M</kbd> at the inn.
2. Switch tabs with <kbd>Left</kbd> / <kbd>Right</kbd>. <kbd>Enter</kbd> opens actions.
3. Adjust quantity with <kbd>Left</kbd> / <kbd>Right</kbd>, check weight and the total price, then confirm with <kbd>Enter</kbd> or cancel with <kbd>Esc</kbd>. Press <kbd>:</kbd> to use the commands below.

| Goal | Tab and procedure | Command |
| --- | --- | --- |
| Buy | **Buy**. Cycle wearers with <kbd>W</kbd> and compare first. You can buy gear you can’t wear yet. It goes to the pack. Cancel the equipment prompt to keep it loose. | `buy 2 rowan` |
| Store | **Sell / Store**. Unequip and deposit to remove the weight without selling. | `deposit sword` |
| Retrieve | **Storage**. Check your load before withdrawing. <kbd>U</kbd> reviews ten more slots beyond your current capacity, initially 30 stacks. | `withdraw sword` |
| Sell | **Sell / Store**. Remove the item and clear Favorite first. Check the sale amount. | `sell silver` |
| Recover a sale | **Buyback**. The last ten sales are available at the price paid. | `buyback silver` |

[![Sell or Store tab with equipped and personal items](/termyra/screens/sell.webp)](/termyra/screens/sell.webp)

*Favorite prevents sale, deposit and dropping. Choose Favorite again to remove protection.*

[Inventory and Equipment screens](/termyra/interface/inventory/) · [Merchant and Storage screens](/termyra/interface/merchant/)

At the merchant, highlight a spare item and use <kbd>S</kbd> to review a sale or <kbd>D</kbd> to review storage. <kbd>C</kbd> opens a comparison for equipment. Check the wearer, displaced equipment and price before confirming. <kbd>Esc</kbd> cancels.
