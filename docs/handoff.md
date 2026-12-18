# Termyra review

TERM-01 builds on the shared Rust client and P4-INFRA. The [approved brief](design/gameplay/references/termyra/Termyra-Implementation.md) governs both clients. Checkpoint 2 approval predates this redesign. Keep P4-A6–14 open and adventures solo.

## Current installation

The owner decommissioned the previous installation. The previous environment was moved to private storage outside the checkout. Historical backups were left in place. Fresh `just setup` and `just up` created the termyra stack with separate Normal and Hardcore realm projects. Preserve its environment, volumes and both trust domains. See [development](development.md) and [playing](playing.md).

## Evidence

- This increment passed native and WASM lint, client and protocol tests, targeted server social checks and `just check`. The earlier P4-INFRA populated migration evidence is inherited. No old installation was migrated.
- The disposable three-account social journey covered PTY and Chromium chat, private delivery, mute, control release and return, and typing in combat. Inspect target/termyra-review/index.html for 32 pairs at 80×24 and 112×30. Captures precede final compatibility and scrolling refinements.
- The broader review reached browser settlement and native reward display. A native wait matched the tavern behind the rest dialog. f0bec28 requires dismissal before advancing. That correction and the remainder of the journey await verification.

## Remaining work

Review the gallery with the owner. Compare real roster information, creation prompts, contract selection, combat choices and log wrapping against the examples. The live rules support a solo crypt and limited abilities. Keep proposed mechanics separate. Physical terminal variations, transport reconnect under load and crowded channel behavior remain unverified. Next isolate the native post-settlement management sequence.
