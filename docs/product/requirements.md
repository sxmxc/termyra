# Approved direction

Players use a keyboard-first native or browser terminal to play private, action-driven adventures and join a shared realm community. Prioritize enjoyable play, reliability, maintainability, extensibility, client parity, operational simplicity and accessibility.

## Intended flow

Local menu → connect → register or authenticate → choose a realm → select or create a character → Adventurers’ Guild → adventure or social activity. Only connection and disconnection work today. The local server identifies its configured realm for diagnostics. This grants no access to characters.

- One account spans official realms. Each realm has persistent identity, independent state, community and a predefined versioned ruleset. No transfers, cross-realm trading, inventories or progression.
- Allow multiple persistent characters within realm slot limits. Players explicitly choose a class. Validate names, ownership and identifying data server-side.
- Normal permits recovery from death. Hardcore permanently archives dead characters in a memorial, freeing active slots. Gameplay flags cannot override these rules.
- Each character initially has at most one active solo adventure. Generate from a seed, define an objective and completion conditions, save and resume without offline progress. Apply outcomes once, transactionally. Retain completed, failed and abandoned history.
- An authored, rule-driven game master responds to deterministic commands. Support contextual help, aliases, autocomplete and available actions. Keep social state separate. No LLM, continuous shared simulation or synchronous group runs.
- Both clients need persistent drafts, history, scrollback, independent adventure/chat/status areas, resize support, visible focus and reconnection. Use structured events and readable typography. Never fabricate activity.

## Deferred and open

Guild, tavern, presence, messaging, discoveries, memorials, rankings, shared seeds and daily challenges follow core play. Seasons remain an independent future option. Open decisions include account identifiers and recovery, character naming policy, class roster, progression, equipment retention, Normal penalties and moderation. See [mechanics](mechanics.md). Local limits and example slot counts are engineering defaults.
