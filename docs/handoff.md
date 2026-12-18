# P4-A checkpoint 2 and P4-INFRA

The owner approved the tavern and dungeon board at c77aa1b, recorded in 05f08d7. Keep the structured v5 contract, existing saves, both clients and the [approved direction](design/gameplay/README.md). Hold checkpoint 3, party work and new mechanics until the owner decides on browser architecture.

## Infrastructure

[ADR 007](decisions/007-realm-provisioning.md) governs the new deployment. Use [development commands](development.md), [lifecycle operations](../scripts/README.md#core-services-and-independent-realms), [PKI maintenance](pki.md) and [backup and rollback](deployment.md#database-migrations). The old service definitions are migration inputs only. Never use a working installation as a test fixture. The local development stack was upgraded after backup and isolated restoration. Preserve .env, .runtime, the database and ingress CA together. Notify the owner before interruption.

## Evidence

On Linux the offline cluster and public CA archives were restored twice under separate volume names. The migrated and rollback copies matched 142 accounts and credentials, 19 characters, 76 items, one saved state, 46 history entries and both realm bindings. The public root fingerprint matched after upgrade. No private account credentials were used to play.

Disposable development tests covered setup, repeated startup, restart, container recreation, TLS 1.3 database sessions, refused plaintext, incorrect hostname, wrong-realm identity, duplicate registration, draining, disabling, crash expiry and independent restart. OpenSSL checks covered expiration and foreign trust. A synthetic Ashenfall battle advanced during Frosthold provisioning. Both clients reached the approved scenes, Frosthold retained a character and its certificate changed without restarting other containers. A separate network reached all three realms during individual service outages. Tested Caddy and Nginx ingress. The latter used a disposable certificate, local bridge DNS and the existing WSS Origin policy.

Earlier checkpoint evidence covered visual comparisons, v5 protocol validation, deterministic expedition tests and save compatibility. See the [player guide](playing.md#first-expedition). No production deployment, external SMTP delivery, Windows runtime or production CA rotation was attempted. Scheduled renewal requires operator installation. Infrastructure completion is recorded at 088c6da.

The deployment suite passed including remote outages and recovery. The native HTTPS journey passed in focused stages, including nine-entry navigation, admission races, character recovery, dungeon settlement and account reset. The lifecycle probe load exposed competition with the heartbeat readiness check. They now have independent bounds. Thirteen configuration, tooling and PKI tests and targeted server and transport Clippy passed. Live certificate checks matched all six synthetic listeners. No single combined CI or production run is claimed.

## Browser architecture decision

Branch `evaluation/ratzilla` preserves the existing clients and adds the [isolated comparison](ratzilla.md). Keep the regular stack and the review project separate. Both are available for hands-on review. The local gallery at `.evaluation/review/index.html` has 27 captures, including 150% Chromium zoom. The evaluation uses actual Rust tavern and board code and returns to the existing browser for expeditions. No production routing or gameplay changes are intended.

Focused evidence on Linux includes a locked WASM release build and Clippy, native CLI tests and Clippy, browser typecheck, tests, production build and scoped Biome checks. Disposable authenticated sessions covered control loss, rest, pointer and keyboard interactions, departure, reload, realm interruption and re-entry. Browser accessibility, other engines and mobile remain open evaluation risks. Retaining the independent clients is recommended. Await the owner’s decision before any additional P4 work.
