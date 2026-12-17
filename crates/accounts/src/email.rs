//! Account email delivery. The caller owns credential generation, expiry and redemption.
use crate::identity::Email;
use lettre::{
    Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    transport::smtp::authentication::Credentials,
};
use std::{num::NonZeroU16, time::Duration};

type Transport = AsyncSmtpTransport<Tokio1Executor>;

pub struct Mailer {
    sender: Address,
    transport: Transport,
}

pub enum Purpose {
    VerifyEmail,
    ResetPassword,
}

/// Never propagate SMTP diagnostics, which can contain addresses or secrets.
#[derive(Debug, PartialEq, Eq)]
pub enum MailError {
    Configuration,
    InvalidMessage,
    Unavailable,
    Timeout,
}

impl Mailer {
    /// Read account-service settings once at startup. Never fall back to plaintext.
    pub fn from_env() -> Result<Self, MailError> {
        Self::configure(|name| std::env::var(name).ok())
    }

    fn configure(get: impl Fn(&str) -> Option<String>) -> Result<Self, MailError> {
        let required = |name| get(name).ok_or(MailError::Configuration);
        let sender = required("SMTP_FROM")?;
        let host = required("SMTP_HOST")?;
        let port: NonZeroU16 = required("SMTP_PORT")?
            .parse()
            .map_err(|_| MailError::Configuration)?;
        match required("SMTP_MODE")?.as_str() {
            "local" if get("SMTP_USERNAME").is_none() && get("SMTP_PASSWORD").is_none() => {
                Self::local(
                    &sender,
                    host.parse().map_err(|_| MailError::Configuration)?,
                    port,
                )
            }
            "mailpit"
                if host == "mailpit"
                    && port.get() == 1025
                    && get("SMTP_USERNAME").is_none()
                    && get("SMTP_PASSWORD").is_none() =>
            {
                Ok(Self {
                    sender: sender.parse().map_err(|_| MailError::Configuration)?,
                    transport: Transport::builder_dangerous(host).port(port.get()).build(),
                })
            }
            "starttls" => Self::relay(
                &sender,
                &host,
                port,
                required("SMTP_USERNAME")?,
                required("SMTP_PASSWORD")?,
            ),
            _ => Err(MailError::Configuration),
        }
    }

    /// Allow unauthenticated plaintext only on an explicit IPv4 loopback address.
    fn local(sender: &str, host: std::net::Ipv4Addr, port: NonZeroU16) -> Result<Self, MailError> {
        if !host.is_loopback() {
            return Err(MailError::Configuration);
        }
        Ok(Self {
            sender: sender.parse().map_err(|_| MailError::Configuration)?,
            transport: Transport::builder_dangerous(host.to_string())
                .port(port.get())
                .build(),
        })
    }

    /// Require authenticated SMTP with verified STARTTLS, including on custom ports.
    fn relay(
        sender: &str,
        host: &str,
        port: NonZeroU16,
        user: String,
        password: String,
    ) -> Result<Self, MailError> {
        if user.is_empty() || password.is_empty() || host.is_empty() {
            return Err(MailError::Configuration);
        }
        Ok(Self {
            sender: sender.parse().map_err(|_| MailError::Configuration)?,
            transport: Transport::starttls_relay(host)
                .map_err(|_| MailError::Configuration)?
                .port(port.get())
                .credentials(Credentials::new(user, password))
                .build(),
        })
    }

    /// Success means the relay accepted the message. A timeout leaves delivery uncertain.
    pub async fn send(
        &self,
        recipient: &str,
        purpose: Purpose,
        credential: &str,
    ) -> Result<(), MailError> {
        let recipient = Email::parse(recipient)
            .map_err(|_| MailError::InvalidMessage)?
            .0;
        if credential.is_empty()
            || credential.len() > 256
            || !credential.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err(MailError::InvalidMessage);
        }
        let (subject, action) = match purpose {
            Purpose::VerifyEmail => ("Verify your email address", "verify your email address"),
            Purpose::ResetPassword => ("Reset your password", "reset your password"),
        };
        let message = Message::builder()
            .from(self.sender.clone().into())
            .to(recipient.into())
            .subject(subject)
            .body(format!("Enter this code in the game to {action}.\n\n{credential}\n\nDo not share this code. If you did not request it, ignore this message."))
            .map_err(|_| MailError::InvalidMessage)?;
        tokio::time::timeout(Duration::from_secs(10), self.transport.send(message))
            .await
            .map_err(|_| MailError::Timeout)?
            .map_err(|_| MailError::Unavailable)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    const FROM: &str = "accounts@example.invalid";
    const TO: &str = "player@example.invalid";

    fn local_settings(name: &str) -> Option<String> {
        Some(
            match name {
                "SMTP_MODE" => "local",
                "SMTP_FROM" => FROM,
                "SMTP_HOST" => "127.0.0.1",
                "SMTP_PORT" => "1025",
                _ => return None,
            }
            .into(),
        )
    }

    #[test]
    fn invalid_settings_never_downgrade() {
        for (key, value) in [
            ("SMTP_MODE", "unknown"),
            ("SMTP_MODE", "starttls"),
            ("SMTP_PORT", "0"),
            ("SMTP_HOST", "smtp.example.invalid"),
            ("SMTP_PASSWORD", "synthetic"),
            ("SMTP_FROM", "bad"),
        ] {
            let result = Mailer::configure(|name| {
                if name == key {
                    Some(value.into())
                } else {
                    local_settings(name)
                }
            });
            assert!(matches!(result, Err(MailError::Configuration)));
        }
    }

    #[tokio::test]
    async fn mailpit_accepts_both_purposes() {
        let mailer = Mailer::configure(|name| match name {
            "SMTP_PORT" => std::env::var("MAIL_SMTP_PORT").ok(),
            _ => local_settings(name),
        })
        .unwrap();
        for purpose in [Purpose::VerifyEmail, Purpose::ResetPassword] {
            mailer.send(TO, purpose, "synthetic-fixture").await.unwrap();
        }
    }

    #[tokio::test]
    async fn fail_closed() {
        let port = NonZeroU16::new(1025).unwrap();
        assert!(Mailer::local(FROM, Ipv4Addr::UNSPECIFIED, port).is_err());
        assert!(
            Mailer::relay(
                FROM,
                "smtp.example.invalid",
                port,
                "test".into(),
                String::new()
            )
            .is_err()
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port().try_into().unwrap();
        let mailer = Mailer::local(FROM, Ipv4Addr::LOCALHOST, port).unwrap();
        assert_eq!(
            mailer.send(TO, Purpose::VerifyEmail, "bad\ncode").await,
            Err(MailError::InvalidMessage)
        );
        let reject = async {
            drop(listener.accept().await.unwrap());
        };
        let (result, ()) = tokio::time::timeout(Duration::from_secs(3), async {
            tokio::join!(
                mailer.send(TO, Purpose::VerifyEmail, "synthetic-fixture"),
                reject
            )
        })
        .await
        .unwrap();
        assert_eq!(result, Err(MailError::Unavailable));
    }
}
