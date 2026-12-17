# 004 Environment independence and deployment portability

Accepted. Applies across the project and supersedes local-only deployment assumptions in ADR 003.

## Context

A developer may operate Linux services remotely from Windows. Sharing Mailpit's network namespace made loopback tests pass while tying ingress and realm lifetimes to a disposable mail catcher. A sandbox may also lack DNS, certificate stores, desktop services or administrative permissions.

## Decision

The development environment must accommodate the application architecture. The application architecture must not be constrained by the agent's development environment.

Support native loopback development, private LAN hosts and IP addresses, and public domains including nonstandard ports and upstream proxies. Deploy services independently on ordinary networks. Scope private plaintext to explicitly trusted isolated networks. Protect other links with TLS. Keep separate settings for binds, service discovery, proxy upstreams, canonical public HTTPS origin, trusted browser origins and client preferences. Serve assets and account requests together. Publish WSS endpoints through the authenticated directory. A realm outage must leave ingress, accounts and other realms usable.

Keep database credentials scoped, durable storage and certificate state independent of container lifetime and development utilities optional. Supply real SMTP separately from development mail capture. Never bypass certificate or origin checks, share network namespaces, substitute ephemeral storage, embed workstation paths or require a desktop keyring for ordinary login to satisfy a harness.

## Evidence and trade-offs

Exercise changed addresses, remote clients, unavailable services, rejection and recreation with structured deployment checks and disposable fixtures. Investigate tool failures, adapt isolated test infrastructure, continue independent work and report gaps. A container cannot prove Windows integration or public ACME issuance. Operators own routing, DNS, trust distribution, backups and consistency between advertised endpoints and listeners. This costs more setup and test time but permits independent upgrades and failures.
