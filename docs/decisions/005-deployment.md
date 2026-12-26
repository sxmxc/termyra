# ADR 005 · Independent application images

Accepted. Supersedes direct file serving at ingress in ADR 003. Preserve the same public origin and trust model under [ADR 004](004-environment-independence.md).

Independently deployed applications own their build artifacts and replacement schedules. Keep assets and binaries out of unrelated infrastructure, proxies, databases and development utilities. Share source libraries and Rust build caches. Build one realm image and configure each instance separately. Scope credentials to each consumer.

[ADR 007](007-realm-provisioning.md) replaces the original private HTTP hop with verified TLS. Gateway (Compose service `gateway`) uses the pinned Caddy image and owns TLS and routing with mounted configuration and persistent certificate storage. The web image owns static delivery with unprivileged Nginx. This costs one upstream hop on the trusted bridge. It lets operators replace the browser without interrupting realm sockets or rebuilding ingress, and use their own proxy. A proxy restart can disconnect clients. Keep probes independent and test unavailable upstreams, address changes and socket continuity. See the [operator guide](../src/content/docs/hosting/updates.md#independent-updates).

Application releases are independent. Accounts now owns mail, identity and migrations directly. Realm instances advertise contract versions with registration. Running image provenance is read per container from immutable image IDs. See [upgrade order](../src/content/docs/development/releases.md#coordinated-update-and-rollback).
