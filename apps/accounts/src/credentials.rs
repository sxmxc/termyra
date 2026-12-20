//! Credential work runs on bounded blocking workers, including dummy comparisons.
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::http::StatusCode;
use rand::{TryRng, rngs::SysRng};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct Passwords {
    slots: Arc<Semaphore>,
    dummy: String,
}

fn hash(password: &str) -> Result<String, StatusCode> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|v| v.to_string())
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)
}
impl Passwords {
    pub async fn new() -> anyhow::Result<Self> {
        let dummy = tokio::task::spawn_blocking(|| hash(&token()?))
            .await?
            .map_err(|_| anyhow::anyhow!("Password setup failed"))?;
        Ok(Self {
            slots: Arc::new(Semaphore::new(4)),
            dummy,
        })
    }

    async fn work<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T, StatusCode> + Send + 'static,
    ) -> Result<T, StatusCode> {
        let permit = self
            .slots
            .clone()
            .try_acquire_owned()
            .map_err(|_| StatusCode::TOO_MANY_REQUESTS)?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            work()
        })
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?
    }

    pub async fn create(&self, password: String) -> Result<String, StatusCode> {
        self.work(move || hash(&password)).await
    }

    pub async fn check(&self, password: String, stored: Option<String>) -> Result<(), StatusCode> {
        let known = stored.is_some();
        let encoded = stored.unwrap_or_else(|| self.dummy.clone());
        self.work(move || {
            let parsed =
                PasswordHash::new(&encoded).map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
            if Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
                && known
            {
                Ok(())
            } else {
                Err(StatusCode::UNAUTHORIZED)
            }
        })
        .await
    }
}

pub fn token() -> Result<String, StatusCode> {
    let mut bytes = [0u8; 16];
    SysRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}
pub fn digest(code: &str) -> Vec<u8> {
    Sha256::digest(code).to_vec()
}
pub fn valid_password(value: &str) -> bool {
    (15..=128).contains(&value.chars().count()) && !value.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn current_passwords_use_independent_salts_and_require_a_known_account() {
        let passwords = Passwords::new().await.unwrap();
        let password = token().unwrap();
        let first = passwords.create(password.clone()).await.unwrap();
        let second = passwords.create(password.clone()).await.unwrap();
        let salt = |hash: &str| PasswordHash::new(hash).unwrap().salt.unwrap().to_string();
        assert_ne!(salt(&first), salt(&second));
        assert!(first.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
        passwords
            .check(password.clone(), Some(first))
            .await
            .unwrap();
        assert_eq!(
            passwords.check(token().unwrap(), Some(second)).await,
            Err(StatusCode::UNAUTHORIZED)
        );
        assert_eq!(
            passwords.check(password, None).await,
            Err(StatusCode::UNAUTHORIZED)
        );
    }

    #[test]
    fn token_format_matches_existing_sessions() {
        let first = token().unwrap();
        assert!(protocol::valid_secret(&first));
        assert_ne!(first, token().unwrap());
        assert_eq!(digest(&first).len(), 32);
    }
}
