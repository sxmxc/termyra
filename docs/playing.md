# Playing on either client

## Install the native client

[Install Termyra](https://sxmxc.github.io/termyra/install/) and run `termyra`. Choose a client compatible with your installation.

## Connecting to a server

The initial address is [Official Termyra](https://termyra.voidmoose.net). A server is an installation with its own accounts. Realms are separate worlds inside that server. Press **S** before login, even offline. Use arrows and Enter to select and remember a server. **A** adds, **E** edits, **D** then **Y** removes and **Esc** cancels. Enter moves through name, HTTPS origin and optional CA path, then saves and connects. Check the actual address and trust label before typing secrets. Anyone can choose a similar name. Browsers always use the hosting site.

`termyra --server https://game.example.org` overrides ACCOUNT_ORIGIN, which overrides the saved preference. Add `--save-server` to remember it. For private TLS, ask the administrator for the public root from `just ca`. Compare `openssl x509 -in root.crt -noout -fingerprint -sha256` over a separate trusted channel. Use `termyra --server https://game.lan:9443 --ca root.crt --save-server` or set ACCOUNT_CA with ACCOUNT_ORIGIN. Keep this file available. If verification fails, check the name, clock and certificate with the operator. Never bypass verification.

Names, origins and CA paths live in termyra/connection.json under APPDATA or XDG_CONFIG_HOME (default ~/.config). Remembered logins are separate for each normalized origin and custom CA file digest. After changing a CA, sign in again. Removing a profile leaves vault entries in place. Sign out before removal or revoke all sessions through Account. If a realm reports incompatibility, check `termyra --version` and use the client release recommended by that installation, or reload its browser client.

## Settings and playback

Select **Settings** or press **P** at the opening menu, even offline. In play press **Esc** to open the game menu, then **P**. During playback press **P** directly. Use **Up/Down** to select a preference and **Left/Right** to change it. In the browser you can click a row. **Enter** applies changes, **Esc** cancels and **R** previews the defaults. Apply to keep them.

- **Theme** previews colors immediately. Terminal follows the native background. Termyra uses the game palette and is the browser default. Monochrome keeps selection markers. Native **Color depth** offers Auto, ANSI, 256 colors and True color.
- **Reduced motion** keeps the opening landscape still and limits highlights during play. Auto follows your browser preference. On and Off override automatic detection. Timing is separate.
- **Event speed** sets the usual pause between events. Choose Relaxed (0.9 seconds), Normal (0.55), Fast (0.25) or Instant. Longer field messages can stay longer.
- **Detailed rolls** shows dice and modifiers by default. Turn it off for shorter combat and field checks. Trap saves report success or failure and the consequence. **Effect timers** adds durations to the combat log. Expanded combat history keeps the calculations.

These choices stay on this device across servers and characters. Browsers use the site’s local storage under `termyra.settings`. Native clients keep `settings.json` beside `connection.json` in `$XDG_CONFIG_HOME/termyra/`, normally `~/.config/termyra/`, or `%APPDATA%\termyra\` on Windows. If settings are unreadable, the client uses defaults and keeps changes in memory. Repair the file or move it aside before restarting to save again.

## Account and realm access

Choose **Create account** and use a unique username, email you can access and a 15–128 character password. Use Enter in the terminal or Tab in the browser. On invite-only servers, enter the administrator’s one-use invitation as well. Closed servers allow existing users to log in. Copy the latest verification code from your inbox (or ask the operator for private mail delivery), re-enter the password and verify within 30 minutes. Resume under **Log in → Verify email**. Resend from verification.

Use the arrow keys and **Enter** or press **L** to log in, **C** to register or **P** for Settings. The native client also offers **Q** to quit. See [display and navigation](#display-and-navigation).

Choose **Log in** with a username or email. Use **Forgot password** to request a reset or resume with **Reset password**. Use the newest code within 15 minutes. Reset signs out all devices.

Remembering is off by default and lasts at most 30 days. Tab to Remember me and press Space. Native uses Windows Credential Manager or Linux Secret Service. On headless Linux or SSH, choose Save locally only on a trusted account. The token is **unencrypted**. Anyone who reads it could sign in. Esc cancels. Sign out with L in the realm directory to forget this login.

Set `TERMYRA_CREDENTIAL_STORE` in your shell before launching. `auto` prefers a system login, then a previously approved Linux file. It offers file storage if system storage is unavailable. `system` uses only the platform store, `file` uses only Linux files with confirmation, and `disabled` skips saved logins. If locked, unlock the system store and restart to restore that login. Changing stores does not transfer tokens. Sign out everywhere to revoke other logins.

Files live in `$XDG_STATE_HOME/termyra/credentials/` (default `~/.local/state/termyra/credentials/`). Termyra directories use 0700 and files use 0600. Each HTTPS origin has its own token. A connection or certificate failure leaves a saved login intact. A rejected refresh clears it. If saving fails, check the warning before exiting and sign in again if necessary.

Use arrows to inspect realms, then Enter or **Join**. Escape returns from a realm. Refresh with **Refresh** or R. The Version column shows each realm’s advertised server version. On narrow screens look in the selected realm’s details. A dash means the version is unavailable. The footer shows your client version and, after joining, the connected server version when the controls leave room. Use `/version` for build and protocol details.

In the native client open **Account** from realm selection or press **Esc** in play, then press **Q** for **Quit game**. This disconnects you and keeps your saved adventure and any remembered login. Ctrl+C also keeps the remembered login. **Log out** ends this session and forgets its login. **Log out everywhere** revokes your other sessions too. In the browser close the tab to leave without signing out.

See the [interface guide](../docs/engineering/interface.md) for terminal color, background and ASCII overrides.

## Create and manage characters

Choose Q for Quick creation or C for Custom. Pick race and class, then review the recommended build or edit it. Use Tab to move through identity fields and actions. Suggestions do not reserve names. At review, Y saves, Esc edits and X cancels. Use Page Up and Page Down for long character details. If a connection drops during confirmation, rejoin the realm and check the roster. Unconfirmed drafts end on disconnect.

Use A to switch between active and archived characters, R to refresh, N for the next page, F to return to the first and Esc to return to realms. Enter selects an active character and I inspects without taking control. Open M to manage the highlighted character. Choose D to delete, T to retire or U to restore a recoverable archive. Review the consequences before confirming.

### Live character sheet

Press **I** on the roster to inspect the highlighted character without taking control. Archived characters also support Enter. Before first play the sheet shows starting values. Press **C** at the tavern, on the board or during preparation. In exploration type **character**, **score** or **status**. During a manual combat decision choose **5 → Character Sheet → Enter**, or press **S** directly, including while choosing targets. **C** still inspects conditions.

Use **Left/Right** for tabs and **Up/Down** for rows. **Enter** opens inspection. Browse adjacent entries with **Up/Down** and scroll long details with **Page Up/Down**. **Esc** closes the dialog, then the sheet. In the browser, select tabs and rows directly. Inspection costs no time or actions.

- **Overview** explains defenses, attacks and conditions. On narrow screens use **End** to reach Status for identity, supplies and location. Carried gold remains at risk until settlement.
- **Attributes** separates chosen bonuses from base scores and shows save training. **Skills** starts with trained skills. **F** includes all skills or restores the trained list. Try inspecting Investigation before examining a chest.
- **Abilities** shows combat costs, actions, target requirements and ordinary damage before enemy modifiers. Affordable means you have the resource. You still need a legal combat decision and targets.
- **Equipment** distinguishes applied gear, carried possessions and packed supplies. In Inventory, choose Drink and use Left/Right to review eligible recipients. In combat only the acting member can drink. **Traits** shows knowledge, class features and field effects.

## First expedition

### Tavern

The first time you select a new character, the Dungeon Master tells your story. Press Enter to advance, Space to speed up or X to skip. The Journal lets you read it again.

The Tin Bell in Lastbridge is your home in every realm. Each realm has its own players and characters. Leaving on an expedition takes you out of Tavern chat until you return. Realm chat and whispers still work.

Select a character with **Enter**. At the tavern, **C** opens your sheet, **I** your inventory and **G** the Company tab and **L** the Advance tab. **R** reviews recovery. A second **R** confirms it.

![The Tavern with Services and People directly below the location and safety status](./public/tavern.png)

Switch between Services and People with Left and Right. People lists the six regulars at the Tin Bell and any available visitors. Edric offers a bed, Orla trades and stores gear, Mara has the board and Ysra can introduce recruits. Brother Cael and Nett have time for a conversation. You can always go straight to Services. A person you’ve met remembers your company, even after a restart. Adventurers lists other players. Select a person or reply with the arrows and Enter, click it in the browser or press a displayed reply number from 1 to 9. Read at your own pace with Page Up and Page Down. Esc ends the conversation. Leaving and returning preserves consequential checks. Between fights, arrival and `look` show visible people. Use `examine <name>`, `talk to <name>` or `people`. You can omit a professional title. If two people share a first name, try the full name. When `actions <name>` lists both Talk and Ask, use `ask <name>` for the witness’s account. A greeting alone gives no testimony. A service response opens its usual interface at the tavern. Esc returns to People. Select the person again to hear their current greeting.

Meet the Grey Lanterns at the Tin Bell to begin The Roads Below. Watch for new visitors as the story unfolds. Your founding class determines which personal campaign you can follow. Companions can help with checks and open other approaches. You can take ordinary work between assignments, after the ending and at level twenty.

**J** at the tavern and `journal` in exploration show undertakings, discoveries and recent results. The pack journal includes the latest receipt and up to eight earlier reports. Review the assignment, who travelled with you, findings and the outcome before planning another trip. In conversations, an asterisk marks an action, a dash marks narration and a chevron marks your actions. Page Up revisits earlier lines.

Press **B** for the Adventure board. **S** jumps to the first Story row when present. Talking or accepting a task leaves departure up to you. Use the arrows or click a row to compare the assignment, estimated size, danger and bounty. **Enter** opens preparation. **D** accepts and departs. **Esc** backs out.

People you help may send work to the board. A personal request can appear among ordinary contracts. Read the selected offer for its origin and circumstances. If you promise to help, check the Journal after returning. An unsuccessful trip pays no bounty and leaves a promised delivery open. You can choose other work first.

The Dungeon Master describes what you can see. Type a command and press **Enter**. `look` repeats the surroundings, `objective` reviews your assignment and `help` lists the vocabulary. Use `actions <target>` to review remaining options, risks and requirements, even after a failure. **Tab** completes verbs and names and **Up** recalls a command. See [exploration controls](#exploration-commands).

In combat the prompt gives way to [action categories](#tactical-combat). Press **1** through **5** to browse them, use the arrows to select and **Enter** to confirm. **Esc** backs out of a choice.

Reaching a destination may leave work outstanding. Check `objective` after decisions and changes of equipment. A specified possession must stay with you through extraction. Use `return` to settle a completed assignment. At the entrance after travelling, the same command lets you withdraw with collected loot but no bounty. Review the terms before pressing **Y**. For a break, press **Esc** at an empty prompt and **L** to release control. Select the same character to resume on either client. Nothing advances while disconnected.

Use `/version` in the tavern, exploration or combat to see the client build and available realm, accounts, gameplay and content versions. **V** works at the title and in the tavern or combat outside text entry. **Esc** closes the popup without spending an action. Unknown means the information is unavailable. If asked to update, refresh the browser or install the newer native client.

## Company

Open the character sheet with **C**. Its tabs are Overview, Attributes, Skills, Abilities, Equipment, Traits, Advance, Inventory and Company. Use **Q/E** to change members without losing the tab. **I** opens Inventory and **K** selects Equipment. Use Tab to filter inventory, Enter for item actions and **C** for comparison. In Equipment select a slot and press Enter to review replacements. Merchant storage remains at the Tin Bell.

Temperament describes a companion’s personality. It has no effect on rolls or loyalty.

Press **H** at the tavern to meet five private candidates. Use **S** for the read-only candidate sheet. Use Up and Down to compare kits and training. Enter reviews the fee and destination, Enter again confirms. Your first hire is free. Further hires cost eight gold each. Completing a contract refreshes the list. Rest and reconnect preserve candidates.

Press **G** at the tavern to open the Company tab. The header identifies the inspected member. Move the roster highlight with Up and Down and press **S** to inspect that member. Enter reviews deployment or reserve. Use **X**, select another member and press Enter to exchange positions. **R** changes a companion’s rank, **F** changes your rank and **D** reviews permanent dismissal. Esc cancels. Press **:** for commands such as `reserve Brunn` in Company or `hire Kelda` in Recruit.

![Company tab with front and back ranks, reserve membership and selected member details at 80 by 24](./public/company.png)

Use **S** to inspect a candidate or companion. From the roster, **G** compares gear from your pack with the selected adventurer’s equipment. Confirm to lend it. Removing or replacing a loan returns the same item to your pack. Make room before dismissal. Personal kit stays with its owner. Check the replacement list before confirming, especially when a weapon occupies both hands. Use **G** from another sheet tab to return to Company. Esc closes the sheet.

Type `company` between fights. Choose a deployed companion and press **G** to compare, lend or remove equipment. Use **R** for their rank and **F** for yours. Recruit, deploy, advance and dismiss at the tavern. A find stays at risk even when lent. Check the journal for loose items and carried finds before returning.

Type `lead` during exploration to see your party and `lead <name>` to change who faces checks and hazards. Use your character’s name or `lead player` to switch back. Reserves stay in town. Other trained adventurers can grant advantage. Changing lead never restores a spent approach. In combat the highlighted member acts. Front ranks screen the back. Melee attacks from behind an ally take a two-point penalty. Use **H** to rescue a downed ally. Choose a recipient for support with Up and Down, then press Enter. A surviving party can finish the battle even when you fall.

Ask Orla about finds and read your Journal before choosing work. Search beyond the objective for caches if you can afford another fight. Compare the wearer shown on the sheet. An inactive property can become useful after training or a loan. The base item still works. Consider red willow syrup for serious wounds or stillwater extract for a depleted caster. Brine remains useful for Fever.

Rare and better gear can reward consuming a Mark, interrupting a channel, defending or healing a companion. Compare the strongest bonus for each trigger before swapping. All-foe attacks retain accuracy but apply only half of positive damage modifiers. Check the next enemy intention before spending your remaining points.

## Exploration commands

The board offers Crypt, Goblin Warrens, Abandoned Mine, Glass Garden and Drowned Archive contracts. The room estimate is approximate. Compare the contract level with your own. It sets the usual level of opposition. Threat describes how much opposition can appear together, including specialists and elites. Higher threats favor assignments farther from the entrance or behind more patrols. Short routes and peaceful solutions remain possible. Bringing more experienced companions allows larger groups. Reserves stay out of the calculation. Resting or changing equipment leaves the offer intact.

| Intent | Commands |
| --- | --- |
| Move | `north`, `south`, `east`, `west`, initials or `go north`. Use `exits` and `map`. Esc closes the map. |
| Observe | `look` or `l`, `look at the altar`, `examine` or `x`, `inspect`, `search`, `investigate`, `read inscription`. Repeat an examination to recall details. |
| Interact | `open chest 2`, `close chest`, `unlock door with key`, `use key on gate`, `pick lock`, `force door`, `disarm trap`, `move debris`, `pull lever`, `push lever`, `pray`. Use the full name or a numbered match when asked. |
| Collect | `take key`, `get gold`, `take all` for loose supplies and safe open containers, `loot chest` or `loot compartment` for revealed contents, `drink` for a tonic. Keys expire with this run. |
| Review | `company`, `inventory` or `i`, `equipment` or `eq`, `character`, `score`, `status`, `objective` or `objectives`, `help`, `?`, `help search`. |
| Leave | `return`, `extract` or `abandon` as described in [withdrawal](#journal-and-withdrawal). Y confirms and Esc cancels. Esc then L from an empty prompt releases control and keeps the expedition. |
| Communicate | `/realm message`, `/whisper Name message` or `/w`, `/reply message` or `/r`, `/who`, `/mute Name`, `/unmute Name`. Away from home you see a realm count and can address known contacts. |

Tab and Shift+Tab cycle completions. Up and Down recall commands. Use Left, Right, Home, End, Delete and Backspace to edit. Page Up and Page Down read recent outcomes. Slash messages stay out of command history. Map symbols are @ you, E entrance, o visited, ? unexplored, + locked, : secret, ! hazard, $ supplies and B boss.

Use `~` to inspect the map without losing a draft. Arrows and Tab cycle visited rooms. The caption shows remembered details and a route from you to the entrance through known, passable links. Esc returns without moving. Use [ and ] to scroll a long room description.

Use names from the description. `examine the statue`, `look at the statue` and `x statue` mean the same thing. Short names work when they identify one target. If two objects match, use a full name or the number in the question.

Examination is safe. Read a document to learn its contents. A detected trigger names the object it belongs to. Use `seal` for `secure`, `intimidate` for `threaten` and `withdraw` for `return`. Page Up and Page Down scroll long confirmations. Other actions can involve a check, and a failed attempt may close off that approach. Type `help search` or `help` followed by another verb for its meaning. Depending on what you see, you can also `turn`, `repair`, `sneak past` or `pray at` something. For a tool and target, use a phrase such as `use a key on the door`.

### Field interactions

If a completed expedition supplied a unique item needed for delivery, you can store it or lend it out, but you can’t drop it in another expedition. To hand it over, return it to your pack, unequip it and clear its favorite mark.

Use `objective` to review the employer’s terms. Address the person, item or obstacle you see. Try `talk to <person>`, `read <object>`, `examine <target>` or `investigate <evidence>`. Other verbs include `help`, `calm`, `free`, `move`, `persuade`, `threaten`, `present`, `secure`, `disarm` and `take`. Use Tab for available targets. A failed approach may need new circumstances. A lead change alone won’t restore it.

After meeting the terms you can return immediately. Look for indications of better salvage before risking another fight. Deeper caches, locks and elite patrols improve your odds. The Warrens offer bows, the Mine hammers, the Archive books and harpoons, the Crypt blades and the Garden specialized gloves. In the Mine, Archive and Crypt, some equipment can turn up in lighter Mythril. Check the property description for a required class, specialization or action before choosing a wearer. A Keeper draws from rare or advanced bases. Quality still varies.

Actions change the site even when they’re optional. The company holds recovered subjects separately from your pack. When the assignment is complete, `return` shows field XP, completion XP, bonuses and bounty before you decide. Check the room cache before leaving. Open the journal with **J** in your pack.

### Keeper contracts

The board states what earns the bounty. Defeating a Keeper or exploring the map pays only if those terms appear on your offer. A battle victory alone doesn’t mean the assignment is complete. **I** reviews the room cache, **L** the battle log and **Enter** returns to exploration.

Leave the sheet and press **M** at the tavern to shop or use storage. **W** cycles the comparison wearer. Purchases enter your pack.

### Veteran contracts

The two tougher offers rise in threat at levels 10 and 15. Current contracts keep their terms. The [game reference](https://sxmxc.github.io/termyra/reference/) contains detailed mechanics. Its enemy and dungeon pages include spoilers.

## Tactical combat

Read LV alongside HP and the current intention. Inspect a foe to see armor, rank, role, visible variants and discoveries. A defender can cover an ally and a healer can restore one. Watch for changes in protection before committing a limited resource. Weapon accuracy, damage, armor and wards still matter against higher levels.

A hostile room suspends the command prompt. Read the order below the hero panel. Each living actor rolls initiative once. The realm resolves enemy turns up to your next decision. Take as long as you need. Brackets mark the current actor. The round number after the divider starts the next turn order. An asterisk marks a delayed foe. Summons join next round. Rally and Banner can queue a heavy attack for a later decision. They leave the announced move intact.

Watch actions, rolls, hits and conditions in order. **Space** speeds up the remaining exchange. **X** shows the final state immediately. Neither confirms a choice. During combat **L** pauses playback for history and **Esc** resumes. Reconnecting shows the saved decision. Use [Settings](#settings-and-playback) to change the pace.

Use **1** for weapon attack, **2** for class actions, **3** for tonics, **4** for Defend and **5** for More. Left and Right change category. Up and Down or a click change the highlighted row. **Enter** opens the choice or commits a final target or confirmation. **Esc** backs out. For a two-target ability, both foes are selected when only two qualify. Otherwise use Space to mark targets and Enter to confirm. Each adventurer remembers their last ability during a fight. Finale targets every living foe. A quick action can precede your main action once. Rowan cordial heals up to 5 HP and Pearl brine up to 3. Healing needs missing HP. A resource tonic can restore missing points at full HP. Check stock separately from the gain. History keeps the tonic name across actor changes.

**I** inspects the selected foe, **C** explains conditions and **L** opens recent history. Press L even over an outcome to review the finishing action. Use arrows, Page Up and Page Down, Home and End or the browser wheel. Esc restores your prior selection. The last 48 events can be retained. Rejoining may show fewer when the scene is large. Damage ranges exclude criticals, which double the dice. Unknown traits can change the result. Each discovery lasts through this expedition.

Compare [starting techniques and resource costs](https://sxmxc.github.io/termyra/reference/classes/) by class. Press **2** in combat to check the current cost for your character.

Warriors and Paladins gain one point on a weapon attack, free class attack or Defend. Rage clears when leaving combat. Rangers regain one Focus and Rogues two Energy per main action. Bards recover one Inspiration per channel interrupted on hit. Each Warlock can recover one missing Pact charge per encounter when a direct attack kills a foe bearing their curse, even on a companion’s turn. Mana lasts until rest.

**More → Flee** shows the destination and odds. Failure costs a turn. Escape keeps the expedition active. At zero HP, roll each death save manually. Three successes rescue you, three failures mean death. **Hardcore death is permanent.**

## Inventory and loot

Compare a back-slot implement before changing it. A Spellbook adds one to Arcana, a Glass Focus to Investigation and a Travel Lute to Performance. A Lockpick, Field Journal or Herb Pouch works from the pack, adding one to Sleight of Hand, Investigation or Medicine respectively. Spare copies give no further bonus. Check item details before selling or storing a tool.

Open **I** at the tavern or from a controlled sheet. In exploration type `inventory` or `i`. **Tab** changes category, **Up/Down** selects a row and **Enter** opens actions. **Left/Right** switches sheet tabs. **K** shows worn slots, **I** returns to the pack and **L** opens Advancement. Use **Q/E** to review the same item for another member when available. Select an eligible companion and confirm Equip to lend loose equipment. In the field type `loot` to list loose items here. **Esc** cancels. In a dialog, use **Page Up/Down** to read overflow. On the browser, select tabs and rows with the pointer. Scroll with the wheel.

- In the room cache press **:** or click **Command**. Type an item command, use **Tab** to complete it or **Up/Down** for history. **Enter** submits and **Esc** returns to selection. Details distinguish the item's own effects from your resulting totals. Starting implements occupy Back when worn. They give no extra bonus and your abilities work without them. In Equipment select a worn slot and choose Replace to compare items from your pack.
- Type `loot` to check the current room. Inspect a find before taking it. Try `inspect gravebound blade`, `compare warhammer`, `get sword`, `take 2 iron`, `drop 2 iron`, `drink rowan` or `use healing tonic`. Partial names work. Choose between matches with arrows and Enter. Use Left/Right on take and drop confirmations to adjust the quantity. Drop only unworn items in a dungeon. Return to the room to retrieve them.
- Use **C** to compare equipment. Try `wield sword`, `wear mail coat`, `equip ring`, `remove main hand` or `unequip shield`. A comparison of worn gear previews removal. Enter confirms the proposed change. Two-handed weapons return the shield to your pack. Choose Ring I or II with Left/Right. A blocked comparison explains missing training or an occupied hand. Equipment requirements follow your class training.
- Weight includes worn items once. Your limit is 20 plus twice your Strength score. Each tonic weighs one. Materials and valuables share a tab with personal possessions. Keys weigh nothing. **Take all** takes available gold and collects what fits in saved room order, including parts of stacks. Manage your pack and retry for leftovers.
- In tactical combat press **B** during a decision to inspect the pack. Gear changes and drops are locked. Use **3** for combat items or choose Drink in the pack. A tonic costs one quick action and targets the acting member. When a stack is mixed, drinking or dropping uses finds of that type first. Reconnecting keeps the action spent.
- Worn finds remain at risk. Fleeing a fight keeps the expedition active. **R** in the pack reviews an available exit. Only carried finds and gold come home. Dropped items stay behind. Only the advertised assignment or an explicitly listed alternative earns the bounty. A party wipe followed by rescue or Normal revival loses expedition gold and finds, leaving slots empty where lost gear was worn. Secured items still carried survive. Hardcore death remains permanent. Run keys expire. At the tavern use **I** then **R** for the last receipt before departing again.

## Merchant and storage

Press **M** in the tavern. **W** cycles the intended wearer through the company and back to your pack. Check training and Compare before purchase. You can buy incompatible gear for later. Purchases go to your pack. Use Left and Right to switch between Buy, Sell / Store, Buyback and Storage. Enter opens actions. Choose Compare to review equipment, or select a transaction and adjust quantity with Left and Right. Check gold and weight before pressing Enter to confirm. Esc cancels. Press **:** for commands such as `buy 2 rowan`, `sell silver`, `deposit sword`, `withdraw sword` or `buyback silver`.

Unequip items before selling or depositing them. Favorite protects a stack from sale, deposit and dropping. Select Favorite again to remove protection. Buyback keeps the ten most recent sales at the price paid. Storage starts at 30 stacks. Press **U** to review buying ten more. Stored items have no carried weight or equipment effects.

Purchases go to the player’s pack. Review the selected recipient, slot and displaced item before equipping or lending a purchase. Esc keeps it loose.

### Journal and withdrawal

Read live events from top to bottom. Use Page Up and Page Down to review, then End to return to the latest events. In chat, focus the tabs first. Use **L** for combat history.

Press **J** inside your pack to read recent expedition summaries, newest first. Use Left and Right to page through the last eight itemized receipts, including during another expedition. Esc returns to the summaries. **I** then **R** at the tavern opens the last itemized receipt until the next departure. In the field use `lead` to compare scouts with the arrow keys. Use `return` at the entrance after exploring to secure collected spoils without a bounty. Once the objective is complete, return from anywhere. Use `abandon` outside battle after travelling to leave immediately, forfeiting field loot and the bounty. Confirm with **Y** or cancel with Esc.

Guard, Ward and Counter expire at the recipient’s next turn after a foe acts. If no foe has acted, they survive one turn start and expire at the following one. Only a stronger grant renews this window. Combat effects clear after the encounter.

## Recovery

During exploration type `effects`, `conditions` or `effects Nim` with a deployed companion’s name. Tab completes names. On the character sheet, select a condition under Overview and press Enter. In combat press **C** and use Up and Down to read effects for both sides.

| Condition | Consequence | What to do |
| --- | --- | --- |
| Fever | −1 to weapon and ability attack rolls | Rest upstairs at the tavern. Drink Pearl brine, even at full HP. In combat the acting member drinks. Outside combat select yourself or a conscious deployed companion. |
| Exhaustion | −1 on skill checks after escape | Rest upstairs at the tavern. |
| Wounds | −1 to saves per wound, up to −2 | Rescue fallen allies with H before victory or escape. Anyone still down rallies with 1 HP and a wound. Rest before leaving again. |
| Downed | Cannot act | Rescue while allies stand. When nobody can act, roll death saves with Enter. Three successes stabilize the party. Three failures mean defeat. |

Review the projected cost before confirming force on an obstruction or danger. Costs depend on the target. A triggered trap calls for a DC 10 save. Strength resists hooks or falling shale and Dexterity avoids needles, spikes or blades. Constitution resists Fever from gas. Intelligence resists grave fog and Charisma resists a curse, both of which drain class points. Wisdom resists exhaustion from whispering thorns. Resting upstairs treats everyone, including reserves.

Pearl brine restores up to 3 HP and cures Fever even at full HP. Type `drink pearl brine` or `use pearl brine on Nim` with your companion’s name. In the pack choose Drink, use **Left/Right** to select a conscious deployed recipient, review the changes and press **Enter** to consume or **Esc** to cancel. In combat only the acting member can drink.

Ember tea costs eight gold and restores up to two HP and two points of the drinker’s class resource. At the usual prices, red willow syrup costs 38 gold for up to 28 HP. Stillwater extract costs 46 for up to eight HP and four resource points. A completed expedition replenishes special stock. A drink consumes your quick action in combat. Check the acting member and their meters before confirming.

### Death and Hardcore

**On Hardcore, three untreated wounds kill a companion at settlement.** Their personal kit leaves with them. Loans return to your pack, even if this requires unloading before the next departure. The journal records the death. If you fail three death saves on Hardcore, your character and company are permanently archived.

When nobody can act, press Enter to roll death saves until three successes or failures. Rescue after a wipe and Normal revival cost expedition spoils. Earned encounter and discovery XP survives rescue. Only completion pays a bounty.

## Level up

When the company earns levels, choose a member to advance or leave it for later. At the Tin Bell press **L** to return. From Company, **A** selects the highlighted member’s Advancement tab. Check who you are developing with **Q/E**. Deployed members earn full expedition XP and reserves half, with a floor two earned levels behind you. New prospects start at that floor.

Use Up and Down to follow the proposed levels. Compare alternatives with **[** and **]**. Changing an earlier choice restores the defaults for later levels. **R** restores all defaults. The first option is the catalogue default. Compare its effect with the other choices before committing. Use Page Up and Page Down for long descriptions. Space speeds up a reveal and **X** finishes it. Enter reviews the whole plan. Press Enter again to commit it for that member. Esc backs out.

At five, compare all three paths. A second technique follows at ten, a choice at fifteen and a capstone at twenty. Master one previously learned technique at each of levels 6, 9, 14 and 18. You can improve each only once. A second target is useful in a crowd but a pair attack needs two living foes. Lower cost can keep an emergency action available later.

Promote a different trained skill to Expert at 7 and 13. Choose one for Master at 17. At +6 proficiency these ranks contribute +9 and +12. Compare Skills before choosing who leads. See [advancement](product/mechanics.md#advancement) for the full schedule.

To reconsider a build, speak with Ysra Dain under People. Retrain from your original creation choices. The first change is free for each character. Later changes cost three gold per applied level. Retraining does not refill health or resources.

## Social tavern

Tab and Shift+Tab move between services, channels and adventurers. Press P to select a player, then Enter for Whisper, Inspect or Mute. A muted player remains available for Unmute after leaving. Public inspection shares character name, class and level.

In exploration type `/` and press Enter to open chat. Elsewhere press / to write. On the tab strip use Left and Right, then Enter. While writing, Tab and Shift+Tab change channels, Up and Down switch whispers, and Left and Right edit the draft. Page Up and Page Down read history. Enter sends. Escape returns to the strip, then to play. A star marks unread messages. System is read-only. Chat closes with the character session.

The board, exploration and combat support a chat overlay. Realm and Whisper remain available away from home. Tavern delivery ends on departure. Press / to chat in battle and Esc twice to resume your selection. Your expedition remains private even while you chat.

## Display and navigation

### Advanced native overrides

Shell overrides take precedence over saved preferences for this launch. They leave the saved values intact. Set `TERMYRA_REDUCED_MOTION=1` to disable highlights. The native default follows your terminal background. Set `TERMYRA_THEME=termyra` for the full browser palette or `TERMYRA_THEME=monochrome` for color-free focus. NO_COLOR still takes precedence. Use `TERMYRA_BACKGROUND=light` for a light terminal, `TERMYRA_ASCII=1` for simple borders and `TERMYRA_COLOR=ansi`, `256` or `truecolor` to override detection.

### Navigation

Use Left and Right to change class, review and character sheet tabs. Up and Down select choices. Page Up and Page Down scroll longer details. Each sheet tab remembers its own position. On narrow screens, find level, experience and supplies on Overview. In combat, numbers select categories and Enter confirms. Preparing a contract opens a dialog over the board. Esc returns to the highlighted row. Only D departs.

Browser buttons follow the terminal layout. Click a service to open it. Click another contract to select it, then click the selected contract to prepare. Use **Depart** or D to commit. Use native text selection and paste in fields. On the identity step choose **Review** after filling in the name and optional pronouns. Use Y to confirm, Esc to edit or X to cancel.

## Common questions

**Why did my attack miss?** Press **L** to compare the die and attack bonus with armor class. A natural 1 misses. Check Fever, rank and disadvantage with **C** and the sheet.

**Why can’t I try again?** Changing the lead won’t undo an attempt. New discoveries can change what’s possible. You can also withdraw.
