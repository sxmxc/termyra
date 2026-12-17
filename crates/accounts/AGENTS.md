# Global accounts

Keep passwords, email delivery and session credentials inside the account boundary. Never add this crate to a realm executable. Map dependency errors to safe categories before logging or returning them. Keep SMTP tracing off. Exercise delivery against Compose Mailpit with synthetic recipients only. Keep migrations in crates/accounts/migrations. Test fresh and populated account databases independently of realm migrations.
