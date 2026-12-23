---
title: Private service certificates
slug: certificates
---

For a player connecting to a private gateway use [the public gateway root](/termyra/networking/#connecting-players). The procedures here concern service-to-service connections.

| Check | Command |
| --- | --- |
| Which issuers and certificates are nearing expiry? | `just pki status` |
| Do the files agree with the pinned issuer? | `just pki verify` |
| Are the running listeners presenting those identities? | `just pki verify --live` |

## Protect the issuer

Use an access-controlled operator account with Node 24+ and OpenSSL 3. Restrict Windows ACLs to the operator before initialization. On Unix keep the private directory at 0700 and keys at 0600. Use a separate checkout per deployment. Keep the public ingress CA and keys separate. Never install the internal CA on player machines.

> **If the issuer is missing on an established deployment, stop and restore the matching [backup](/termyra/backups/).**

On a new installation setup initializes and pins the root in .env. Run `just pki init` with reconciled settings to initialize core identities separately and `just pki verify` before rollout. `just pki status` reports issuer, remaining days and renewal state. Initialization preserves valid credentials. Keep an encrypted backup of .runtime on separate protected storage, with the deployment's database and configuration backups. Record the CA fingerprint separately. Restore to an isolated location first, compare the fingerprint and verify all identities. Never run initialization against an empty replacement directory for a lost deployment.

### Distribute service trust

Use `just pki export-ca > internal-ca.crt` on a shell with ASCII or UTF-8 output. Use only this certificate for internal server trust. Only the provisioning account needs the issuer. Each service receives its own selected leaf and key. A 90-day certificate renews within 30 days of expiry. New material is validated before the active generation pointer changes atomically. Preserve previous generations for rollback. If interrupted, ensure there is no active writer before removing .runtime/pki.lock. Inspect any unpublished generation before retrying. Never delete signing state to recover from a failure.

## Maintenance

Run `just pki verify --live` to compare active listener certificates with the issued identities. This uses OpenSSL in the database container, PostgreSQL STARTTLS negotiation and private DNS. For stopped services use the file-only `just pki verify`. Run `node scripts/pki.mjs renew` daily with the deployment owner and a fixed working directory. For example install this in that user's crontab with the real directory and executable paths. Configure job failure mail or equivalent monitoring.

```text
17 3 * * * cd /srv/game && /usr/bin/node scripts/pki.mjs renew && /usr/bin/node scripts/pki.mjs verify
```

On Windows use Task Scheduler with the same working directory, account and commands. Check the exit status.

### Activate a replacement

The renewal command verifies each replacement and recreates the selected Compose service. For a realm it stops the previous instance, updates only a matching registry fingerprint and waits for health and registration.

- Existing players block a realm rotation. Drain that realm and rerun the command. Account and database replacement can briefly affect all realms. Schedule these operations in a maintenance window.
- A pending activating file records the old fingerprint. Retry the same renewal command after interruption.
- Remote and native services need equivalent operator-managed activation on their hosts.

Verify the new certificate fingerprint and hostname at the listener before retiring the old generation. Roll back an unsuccessful activation by restoring the previous valid generation pointer from the protected backup and reloading only that service.

### Respond to a compromise

1. For a suspected service compromise, disable its registry identity and terminate active access first.
2. Rotate the compromised credentials and use `node scripts/pki.mjs renew realm-normal --force` for targeted replacement.
3. Ensure the compromised credential is no longer authorized before enabling the service. File rotation alone cannot revoke a valid leaf.

### Replace the root

Plan replacement of the ten-year root well before expiry. Establish the new issuer in separate protected storage, distribute both public roots to verifiers, reissue each service with the new chain, verify every link, then retire the old trust anchor and archive the old signer securely. Isolate and recover from a compromised signing key without an overlap that trusts the compromised authority.
