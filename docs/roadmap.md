# Roadmap

Use [TODO](../TODO.md) for state and acceptance criteria. Ship small increments across both clients. Security, regression coverage, accessibility, observability and maintainability apply to every milestone.

| Milestone | Outcome |
| --- | --- |
| P0 | Repository foundation and reproducible quality checks |
| P1 | Real server connectivity, protocol compatibility and connection resilience |
| P2 | Global accounts, authentication and authorized realm selection |
| P3 | Realm-owned characters, versioned rulesets and persistence |
| P4 | Headless mechanics, checks and dice |
| P5 | Adventure lifecycle, saves and deterministic command processing |
| P6 | Exploration, inventory and interactions |
| P7 | Turn-based combat and class abilities |
| P8 | Procedural adventure generation and solvability checks |
| P9 | Automated game master and narrative consequences |
| P10 | Guild, tavern and asynchronous social systems |
| P11 | Progression, rewards and ruleset-specific death |
| P12 | Daily challenges, rankings and adventure history |
| P13 | Balancing, operational testing and release hardening |

The P1 slice pulls forward realm identity and ruleset binding from P3 so the welcome message describes validated server state. P5 should start with a small authored test adventure to verify replay before generation.
