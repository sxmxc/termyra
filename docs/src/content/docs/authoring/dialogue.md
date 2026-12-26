---
title: Creating an NPC and branching dialogue
---

[Ysra Dain](/termyra/characters/ysra/) can introduce recruits, remember a confidence and teach a Sailor something about buckles. Her JSON record tells the realm where to find her. One native Dramaturge YAML file contains every conversation, including later campaign visits.

## Place the person

In a disposable copy of `content`, find [Ysra’s record](https://github.com/sxmxc/termyra/blob/main/content/play/npcs/ysra.json) and [her script](https://github.com/sxmxc/termyra/blob/main/content/play/dialogue/ysra.yaml). For this exercise replace those two files with the shortened versions below. These are complete practice files using existing lines. A live realm needs the full conversation and its existing operations.

```json
[
  {
    "id": 5,
    "name": "Ysra Dain",
    "title": "Retired adventurer",
    "description": "A woman in her late forties with close-cut hair and a level gaze. A short travelling cape just covers her broad shoulders. A narrow tool sheath hangs at her hip.",
    "tavern": true,
    "dialogue": "ysra",
    "journal": [
      {"source": {"text": "Ysra introduces recruits and takes companies through the guild drills."}}
    ]
  }
]
```

For a new person choose a fresh positive numeric ID and a unique conversation key. The catalogue permits forty NPCs including witnesses. Here `tavern` places Ysra at the Tin Bell. For a field appearance, link one person to a world `entity` or put their ID in an authored room’s `people` list. Reuse the same person across locations. Optional [requirements](/termyra/authoring/quests/#requirements) in `when` limit availability.

## Write the first visit and a return

Set `with` to the JSON dialogue key. A new speaker gets one file in `content/play/dialogue/`. Here the player can try the strap or open recruitment. Only a Sailor can suggest the longer loop.

```yaml
with: ysra
start: [return, welcome]
nodes:
  return:
    when: met_5
    say: Mind the awl. It rolls. Give it here and we’ll have another go at this strap.
    next: topics
  welcome:
    say: Ysra Dain. Hold that buckle for me, would you? Just till I get the end through.
    lines:
      - speaker: action
        say: On the table lies a travelling pack with one strap cut clean through. A bent awl rolls up against your sleeve.
    next: topics
  topics:
    say: ''
    options:
      - id: buckle
        say: Will that strap hold?
        go: buckle
      - id: recruit
        say: Who’s looking for a company?
        when: tavern
        then: [{service: recruit}]
        go: end
  buckle:
    say: It’ll hold. See if you can get it off. One hand. Pretend the other one’s pinned.
    options:
      - id: stitches
        say: I can’t get a finger under it.
        go: stitches
      - id: length
        when: background_sailor and not remembers(ysra, loop)
        say: On a boat we’d leave a long loop.
        remember: [loop]
        go: length
  stitches:
    speaker: action
    say: Ysra unpicks two stitches with the point of the awl.
    lines:
      - speaker: ysra
        say: My fault. Cold hands would have no chance. Try again.
    next: topics
  length:
    say: Show me how long. I want room for a glove, but I’d like to get through the woods without hanging myself up on every branch.
    next: topics
```

Dramaturge tries `start` in order before recording the meeting. Finish with an unconditional entry. For a first-visit test that depends on the absence of a meeting, use a silent entry (`say: ''`) with `next` pointing to the actual greeting. See [Nett](https://github.com/sxmxc/termyra/blob/main/content/play/dialogue/nett.yaml). Only the entry needs that guard. The conversation sees the new meeting. The People journal reads the same meeting record.

Use `go` for an option’s destination and `next` for automatic continuation. `next: end` leaves the final line on screen. Keep automatic chains within twelve steps and their destinations unconditional. Use a spoken node as the destination of a question. To revisit a topic, point the choice back to its named node. Put common options on a silent node and point several exchanges at it, as in [Edric](https://github.com/sxmxc/termyra/blob/main/content/play/dialogue/edric.yaml). An empty filtered menu still permits leaving.

## Choose what to remember

`remember: [loop]` records what this character has discussed with Ysra. The condition on `length` consults that memory. Without the condition the question would still appear. The full conversation uses `told` to offer a different follow-up after a personal question.

Use `when` with `and`, `or`, `not` and parentheses to query the game. Examples include `trained_survival`, `active_21` and `outcome_20_1`. A hired Bard satisfies `member_bard` even in reserve. Use `companion_bard` for a deployed one.

A speaker cannot infer what the player has seen elsewhere. Let the player report it first, or show why the speaker already knows. Keep a discovery or reward on a deliberate [gameplay operation](/termyra/authoring/quests/#dialogue-operations) with its own direct condition. Use a separate repeatable question for the explanation.

A recorded meeting adds an entry even when the person leaves. Keep the name, title and description safe to reveal at first contact. An optional NPC `journal` array holds up to twelve notes. Each has an optional ordinary `when` and a `source` such as `{"discovery":107}`, `{"outcome":[40,2]}` or `{"text":"A newly learned detail."}`. References appear only after that discovery or exact outcome. Gate new information in literal notes with explicit conditions. See [Brin](https://github.com/sxmxc/termyra/blob/main/content/play/npcs/brin.json). These notes never grant knowledge.

## Change speakers

The first `say` defaults to the conversation owner. Use `lines` for ordered exchanges. A speaker can be another NPC’s dialogue key, `player`, `action`, `player_action` or `narration`. See [Brin](https://github.com/sxmxc/termyra/blob/main/content/play/dialogue/brin.yaml). Use a YAML literal block with `|-` for paragraphs. A list under `say` can contain a default line and conditional fragments. Use `replaces: true` on a fragment to replace earlier text. Put the highest priority replacement last. For variation use a stable fragment `key` and a native mode such as `cycle` with `variants`. Progress advances when the player acts or leaves. Redrawing never advances it.

This [tested node excerpt](https://github.com/sxmxc/termyra/blob/main/crates/content/tests/sources.rs) alternates speech with actions. A guest uses the key from their NPC definition. Only include a guest on a path that may disclose their name. Speaking in someone else’s scene does not record a separate meeting.

```yaml
bound:
  say: One moment.
  lines:
    - {speaker: player, say: Thank you.}
    - {speaker: action, say: The binder opens the book.}
    - {speaker: player_action, say: You take it.}
    - {speaker: narration, say: Rain starts.}
    - {speaker: edric, say: Mind the pages.}
  next: end
```

## Open a service or make a check

In the example, `then` asks the game to open recruitment. Use a single service operation and `go: end`.

Services include `board`, `rest`, `sheet`, `merchant`, `recruit`, `retrain` and `journal`. Normal location and authorization rules apply. A service may be visited again.

[The workshop](https://github.com/sxmxc/termyra/blob/main/crates/content/tests/fixtures/conversation/dialogue/printer.yaml) checks the press with this option excerpt.

```yaml
- id: fault
  say: Show me the press.
  when: active_2
  then:
    - check: {skill: investigation, dc: 13}
  go: fault
```

Start `then` with the skill and DC (1–30). Add `assist: true` to use the best bonus among the founder and conscious deployed companions. The same command always uses the recorded result. Gate text and follow-ups on `passed_fault` and `not passed_fault`. See [Iven](https://github.com/sxmxc/termyra/blob/main/content/play/dialogue/iven.yaml) for a success-only discovery and two different continuations. A check with a mechanical grant spends its opportunity on either result. A rejected exchange spends nothing.

## Resume interrupted exchanges

Keep option labels within 120 bytes. Use at most twelve options. Use a meaningful option key unique within the file, up to 48 lowercase ASCII letters, digits or underscores. Keep the key for a check or grant even if you move it. For example, Brin’s `join_supper` can coexist with another speaker’s `join_supper`. Keep a node key to resume visits there. Removing it closes the exchange on next load. Keep personal memory keys and variant owners stable to retain those recollections and readings.

For a committed scene, a silent `start` entry can use `when: leaving_bench or leaving_door` and `next` to point to a short reminder with the outstanding choice. Each suffix names the first saved node of a visible exchange. Include the reminder itself to handle repeated Back. Only use positive alternatives of existing node keys on these entries. Before commitment and after the final reply, leave normally. See [Brin](https://github.com/sxmxc/termyra/blob/main/content/play/dialogue/brin.yaml). Test each interruption, including resumption with no previous client history.

## Test the conversation

1. Validate the practice tree with the [reference generator](/termyra/authoring/validation/), which loads both catalogues.
2. In a disposable realm, greet Ysra as a Sailor, ask about the strap and suggest a loop. Return to the question. The stitches reply remains and the loop suggestion disappears.
3. Leave and return. Check the new greeting, the People entry and recruitment. Resume after interruption and check that the memory survives. Repeat with a different background and confirm that the Sailor choice never appears.
4. Restore the full conversation and NPC record before running the content suite. For a production change, test both clients with `just verify people`. The unrelated workshop in `just verify story` exercises the dialogue system in isolation. See [testing prerequisites](/termyra/development/testing/).
