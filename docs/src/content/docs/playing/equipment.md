---
title: Equipment, trade and storage
sidebar:
  order: 7
---

Press **I** at the inn or type `inventory` between fights. A worn item still appears in the pack and counts towards weight once. Check the **state** of the stack before you move it. A find from this expedition is still at risk, even on a companion.

## Inspect and compare

1. Use **Tab** to change category and **Up/Down** to highlight an item. **Enter** opens its actions. Check [the item’s own properties](/termyra/interface/inventory/) first.
2. Use **Q/E** to choose a wearer, then **C** to compare. The new totals belong to that member. Comparing something already worn previews taking it off.
3. Check which slot would change and what would come off. If blocked, check the required [proficiencies](/termyra/reference/proficiencies/) and whether both hands are free. **Esc** cancels.

[![Steel Pit Helmet compared with an empty head slot](/termyra/screens/compare.webp)](/termyra/screens/compare.webp)

*The green +1 belongs to armor class. The proposed attack stays the same.*

## Equip or replace a piece

Choose **Equip** and confirm with **Enter**. For a ring choose I or II with **Left/Right**. A two-handed weapon puts your shield back in the pack. To start from a slot, press **K**, select the worn piece and choose **Replace**. **I** returns to inventory.

## Lend gear and recover a loan

Select a loose item, switch to an eligible companion and confirm **Equip**. To get it back, open **Company**, select the borrower and press **G**. Remove or replace the loan. The same piece returns to your pack. Leave room before dismissing someone. A companion’s personal kit goes with them.

In the field type `company` to reach a deployed borrower. Wait until the fight ends to change gear. In combat **B** lets you inspect the pack and **3** lets the acting member [drink a tonic](/termyra/playing/recovery/#treat-a-member).

## Inventory and loot

Type `loot` to see what’s in the room. Press **:** in the cache to enter a command. **Tab** completes a name and **Up/Down** recalls previous commands. Short names work. If several things match, select one with the arrows and **Enter**.

| Task | Example |
| --- | --- |
| Inspect or compare a find | `inspect gravebound blade`, `compare warhammer` |
| Collect or put down a quantity | `take 2 iron`, `drop 2 iron`. Adjust with Left/Right before confirming. |
| Change equipment | `wield sword`, `wear mail coat`, `equip ring`, `unequip shield`, `remove main hand` |
| Review the exit and later the receipt | **R** in the pack, then **I** and **R** at the inn before the next departure |

Capacity is 20 plus twice your Strength score. Each tonic weighs one. Keys weigh nothing and expire on return. **Take all** collects gold and what fits in room order, including partial stacks. Make space and try again for the rest.

Only unworn items can be dropped in a dungeon. Return to that room to retrieve them before leaving. Drinking or dropping from a mixed stack uses finds first. [Check settlement](/termyra/playing/exploration/#journal-and-withdrawal) before giving up a trip. Rescue or Normal revival loses expedition gold and finds, leaving empty slots where those finds were worn.

## Tools and generated properties

Starting implements grant their skill bonus **while worn on the back**. A [Travel Lute](/termyra/reference/equipment/travel-lute/) adds one to Performance. A Spellbook aids Arcana and a Glass Focus aids Investigation. Your class abilities still work with the slot empty.

[Tools](/termyra/reference/equipment/#tools) work from the pack. A Lockpick adds one to Sleight of Hand, a Field Journal to Investigation and a Herb Pouch to Medicine. Spare tools for the same skill give no further bonus. Stored items have no effect.

Inspect the full list of [materials and modifiers](/termyra/reference/forge/). A property may require a particular action, class or specialization. A bonus for interrupting one target needs a successful interrupt. Another wearer can still use the base item.

## Merchant and storage

Press **M** at the inn. Switch tabs with **Left/Right**. **Enter** opens actions. Adjust quantity with **Left/Right**, check weight and the total price, then confirm with **Enter** or cancel with **Esc**. Press **:** to use the commands below.

| Goal | Tab and procedure | Command |
| --- | --- | --- |
| Buy | **Buy**. Cycle wearers with **W** and compare first. You can buy gear you can’t wear yet. It goes to the pack. Cancel the equipment prompt to keep it loose. | `buy 2 rowan` |
| Store | **Sell / Store**. Unequip and deposit to remove the weight without selling. | `deposit sword` |
| Retrieve | **Storage**. Check your load before withdrawing. **U** reviews ten more slots beyond your current capacity, initially 30 stacks. | `withdraw sword` |
| Sell | **Sell / Store**. Remove the item and clear Favorite first. Check the sale amount. | `sell silver` |
| Recover a sale | **Buyback**. The last ten sales are available at the price paid. | `buyback silver` |

[![Sell or Store tab with equipped and personal items](/termyra/screens/sell.webp)](/termyra/screens/sell.webp)

*Favorite prevents sale, deposit and dropping. Choose Favorite again to remove protection.*

[Inventory and Equipment screens](/termyra/interface/inventory/) · [Merchant and Storage screens](/termyra/interface/merchant/)
