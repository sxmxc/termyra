# Account HTTP service

Keep the TLS listener private behind the configured ingress. Trust only verified client certificate fingerprints for private registration and admission calls. Keep enrollment separate from heartbeat renewal and make directory reads independent of live upstream calls. Reject unexpected origins and non-JSON writes before processing credentials. Never log bodies, headers, URLs, SQL errors or SMTP details. Keep public HTTP schemas in sync with OpenAPI and exercise both clients. Account migrations belong to apps/accounts. Never point this service at a realm or expose private redemption routes through the public proxy.

Follow [ADR 005](../../docs/decisions/005-deployment.md). Keep the accounts artifact independent of ingress and browser assets. Share Rust build caches and reuse one realm image for all instances. Preserve scoped credentials and independent availability.

# Global accounts

Keep passwords, email delivery and session credentials inside the account boundary. Never add these modules to a realm executable. Map dependency errors to safe categories before logging or returning them. Keep SMTP tracing off. Exercise delivery against Compose Mailpit with synthetic recipients only. Keep migrations in apps/accounts/migrations. Test fresh and populated account databases independently of realm migrations.
