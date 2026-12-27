---
title: Adventures and exploration
sidebar:
  order: 5
---

## Choose an offer

At the Tin Bell, press <kbd>B</kbd> for the Adventure Board. Use the arrows or click a row to compare level, estimated rooms and threat. Choose what to do on this trip.

- <kbd>E</kbd> takes you to exploration. Visit the Crypt, Goblin Warrens, Abandoned Mine, Glass Garden or Drowned Archive. Each destination has its own estimated size and threat, independent of the posted quests. You can go looking for a hidden passage, pick a fight or leave with what you find. There’s no bounty or required objective.
- <kbd>Q</kbd> jumps to quests. Check the task before setting out. Surviving a hazard and disabling it are different outcomes. Use `objective` in the field to review what earns payment.
- <kbd>S</kbd> jumps to the first available Story row. [Campaign expeditions](/termyra/quests/fieldwork/) lead to particular places and can offer different ways home.

<kbd>Enter</kbd> opens preparation. <kbd>D</kbd> departs. <kbd>Esc</kbd> backs out. Talking or accepting a task leaves departure up to you.

Threat describes how much opposition can appear together, including specialists and elites. Higher threats favor assignments farther from the entrance or behind more patrols. Short routes and peaceful solutions remain possible. Bringing more experienced companions allows larger groups. Reserves stay out of the calculation. Resting or changing equipment leaves the offer intact.

The two tougher quest offers rise in threat at levels 10 and 15. Current quests keep their terms. See [how difficulty changes](/termyra/playing/rules/) before moving up a tier.

[Review the board and prepare](/termyra/interface/board/). In the field, use the [exploration screen](/termyra/interface/exploration/) to match names and exits to your commands.

## Find a command

1. Type `look` for the room and `objective` for the way home or your task. Choose a name from the description.
2. Try `examine statue` with the name you found. Read the [signs of movement](/termyra/playing/dungeon-master/) before acting. Use <kbd>Tab</kbd> to complete a partial name and <kbd>Shift+Tab</kbd> to go back. If two names match, use the full name or the number offered.
3. Type `actions statue` for available approaches. If an obstacle blocks access, check its own actions first. Look up an unfamiliar verb with `help`, for example `help search`.
4. Check `lead` before attempting a roll. Failure can close an approach. Changing the lead won’t restore it. Look for a new clue or another way through.

## Exploration commands

| Intent | Commands |
| --- | --- |
| Move | `north`, `south`, `east`, `west`, initials or `go north`. Use `exits` and `map`. <kbd>Esc</kbd> closes the map. |
| Face a group | `wait` lets a turn pass. Use `attack <name>` or the listed number, as in `attack 1`, then <kbd>Y</kbd> to fight or <kbd>Esc</kbd> to cancel. |
| Observe | `look` or `l`, `look at the altar`, `examine chest` or `x chest`, `inspect door`, `search chest`, `investigate ledger`, `read inscription`. Repeat an examination to recall details. |
| Interact | `open chest 2`, `close chest`, `unlock door with key`, `use key on gate`, `pick lock`, `force door`, `disarm trap`, `move debris`, `pull lever`, `push lever`, `pray at altar`. Use the full name or a numbered match when asked. |
| Collect | `take key`, `get gold`, `take all` or `get all` for loose supplies, loose keys and safe open containers, `loot chest` or `loot compartment` for revealed contents, `use` to open supplies or `use pearl brine` to [treat a member](/termyra/playing/recovery/#treat-a-member). Keys expire with this run. |
| Review | `company`, `inventory` or `i`, `equipment` or `eq`, `character`, `score`, `status`, `objective` or `objectives`, `help`, `?`, `help search`. |
| Leave | `return`, `extract` or `abandon` as described in [withdrawal](#journal-and-withdrawal). <kbd>Y</kbd> confirms and <kbd>Esc</kbd> cancels. <kbd>Esc</kbd> then <kbd>L</kbd> from an empty prompt releases control and keeps the expedition. |
| Communicate | `/realm message`, `/whisper Name message` or `/w`, `/reply message` or `/r`, `/who`, `/block Name`, `/unblock Name`. Away from home you see a realm count and can address known contacts. |

<kbd>Up</kbd> and <kbd>Down</kbd> recall commands. Use <kbd>Left</kbd>, <kbd>Right</kbd>, <kbd>Home</kbd>, <kbd>End</kbd>, <kbd>Delete</kbd> and <kbd>Backspace</kbd> to edit. <kbd>Page Up</kbd> and <kbd>Page Down</kbd> read recent outcomes. Slash messages stay out of command history.

## Read the map

| Map | Symbols |
| --- | --- |
| Position | `@` you, `E` entrance |
| Rooms | `o` visited, `?` unexplored |
| Access | `+` locked or closed, `:` secret |
| Encounters and finds | `!` hazard, `$` supplies, `B` group led by an elite |

Type `map` or press <kbd>~</kbd> at an empty prompt. In a browser, typing <kbd>~</kbd> in a draft adds it to the text. In the native client the shortcut opens the map and keeps your draft. Arrows and <kbd>Tab</kbd> cycle visited rooms. The caption shows remembered details and a route from you to the entrance through known, passable links. <kbd>Esc</kbd> returns without moving. With the prompt empty, use <kbd>[</kbd> and <kbd>]</kbd> to scroll a long room description.

[![Map with the entrance to the west and an unknown exit north](/termyra/screens/map.webp)](/termyra/screens/map.webp)

*An unknown destination stays marked with a question mark until you visit.*

### When wording gets in the way

`look at the statue` and `x statue` also examine it. For a tool and target try `use a key on the door`. Use `actions` followed by the lock’s name to see which key it needs and whether you have it. A detected trigger names its object. Read a document to learn its contents. Other options include `sound`, `turn`, `repair`, `sneak past` and `pray at`. The game accepts `seal` for `secure`, `intimidate` for `threaten` and `withdraw` for `return`.

## Field interactions

Name the target even if you see only one. `take all` leaves story decisions and special objects alone. To take one of those objects, use `take` followed by its name.

Use `objective` to review your goal if you have one. Address the person, item or obstacle you see. Try `talk to <person>` or `speak to <person>`, `read <object>`, `examine <target>` or `investigate <evidence>` (also `study`). Other verbs include `help`, `calm`, `free`, `move`, `persuade`, `threaten`, `present`, `secure`, `disarm` and `take`. Use <kbd>Tab</kbd> for available targets. A failed approach may need new circumstances. A lead change alone won’t restore it.

Use `show <item> to <target>` when the item and the person are both here. If you found the supporting information elsewhere, use `present <target>` when Present appears in their actions.

### Investigation and testimony

When a person is visible, try `people`, `examine <name>` and `talk to <name>`. Use a full name if two people share a first name. When both Talk and Ask appear, `ask <name>` requests a witness’s account. A greeting alone gives no testimony.

### Collect your finds

If a completed expedition supplied a unique item needed for delivery, you can store it or lend it out, but you can’t drop it in another expedition. To hand it over, return it to your pack, unequip it and clear its favorite mark.

After meeting the terms you can return immediately. Look for indications of better salvage before risking another fight. Caches behind a key or on a lower floor and elite patrols improve your odds. The Warrens offer bows, the Mine hammers, the Archive books and harpoons, the Crypt blades and the Garden specialized gloves. In the Mine, Archive and Crypt, some equipment can turn up in lighter Mythril. Check the property description for a required class, specialization or action before choosing a wearer. Quality still varies.

Actions change the site even when they’re optional. The company holds recovered subjects separately from your pack. Use `return` to check your field XP, carried gold and any keys that will expire. If you completed an assignment, you can also check the payment and any XP bonuses before you decide. Check the room cache before leaving. Open the journal with <kbd>J</kbd> in your pack.

## Victory and quest credit

The board states what earns the bounty. Drawing a guard away can open a route. If another group defeats it, your company gets no victory credit. A battle victory alone doesn’t mean the assignment is complete. <kbd>I</kbd> reviews the room cache, <kbd>L</kbd> the battle log and <kbd>Enter</kbd> returns to exploration.

## Journal and withdrawal

Read live events from top to bottom. Use <kbd>Page Up</kbd> and <kbd>Page Down</kbd> to review, then <kbd>End</kbd> to return to the latest events. In chat, focus the tabs first. Use <kbd>L</kbd> for combat history.

Press <kbd>J</kbd> inside the pack for expedition summaries, newest first. Use <kbd>Left</kbd> / <kbd>Right</kbd> for the last eight receipts and <kbd>Esc</kbd> to return to summaries. At the inn <kbd>I</kbd> then <kbd>R</kbd> shows the last receipt until departure.

If you’ve just arrived, you can pause immediately. To return or abandon the expedition, you must first visit a room beyond the entrance. Disconnecting leaves the same expedition open.

You keep experience already earned in the field when you return or abandon an expedition. Look for **Returned from exploration** on a free trip. Complete an assignment and return to earn its promised payment. Check the room for uncollected items before you leave.

| Situation | How to leave | What you keep |
| --- | --- | --- |
| Assignment complete | `return` anywhere outside battle | Carried finds, gold and promised payment |
| Exploring freely or leaving unfinished work | Go back to the entrance and `return` | Carried spoils without the bounty |
| After visiting another room, even away from the entrance | `abandon` outside battle | No expedition loot or bounty |

Returning or abandoning ends that expedition. The next visit to an exploration row gives you a fresh map. Reconnecting during the trip preserves the map and everyone’s position.

If you’re in a fight, [fleeing](/termyra/playing/combat/#leaving-a-fight) gets you out of combat only. [Rescue after the company falls](/termyra/playing/recovery/#death-and-hardcore) costs the trip’s gold and finds.

For a voluntary exit, check the preview and press <kbd>Y</kbd> to confirm or <kbd>Esc</kbd> to stay.

For a break, press <kbd>Esc</kbd> at an empty prompt and <kbd>L</kbd> to release control. Select the same character to resume on either client. Nothing advances while disconnected.
