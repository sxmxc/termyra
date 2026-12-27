---
title: Developing Termyra
---

Shared combat arithmetic lives in `rpg`. Termyra’s turn rules live in `termyra-game`. A change to the way players choose an attack belongs in the shared client. If you’re unsure which parts of the game a change will affect, [follow a session through the system](/termyra/development/architecture/) from login to the realm database and back.

## Make your first change

1. Read [Contributing](/termyra/contributing/) and choose a small, testable change.
2. [Set up a development environment](/termyra/development/setup/). If you only need a local copy of this site, follow [Maintaining the documentation](/termyra/website/) instead.
3. [Select checks for the parts you changed](/termyra/development/testing/). Use a disposable installation for work that touches accounts, saves or running services.

## Find the right part of the project

| What you want to change | Where to begin |
| --- | --- |
| A conversation, encounter or item | [Creating Content](/termyra/authoring/) explains which changes need only game data. |
| A screen or keyboard action | [Shared client](/termyra/development/client/) covers both platforms. |
| How an action changes the world | [RPG engine](/termyra/development/rpg-engine/) covers checks, effects, movement and replay. |
| What appears in a generated place | [Dungeon Master](/termyra/authoring/dungeon-master/) explains geography, populations and optional work. |
| A login, network request or saved record | Check [security and persistence](/termyra/development/security/) and [content compatibility](/termyra/authoring/validation/) before changing stored data. |

For day-to-day tasks see the [developer commands](/termyra/development/commands/). Before preparing a build for distribution, check [releases and versioning](/termyra/development/releases/). To run a released server, start with [Self-Hosting](/termyra/self-hosting/).
