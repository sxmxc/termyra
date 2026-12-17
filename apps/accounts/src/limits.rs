//! Bound both work per minute and the memory used by source and identifier keys.
use axum::http::StatusCode;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

pub struct Limits(Mutex<Window>);
struct Window {
    start: Instant,
    hits: HashMap<[u8; 32], u32>,
}
impl Limits {
    pub fn new() -> Self {
        Self(Mutex::new(Window {
            start: Instant::now(),
            hits: HashMap::new(),
        }))
    }
    pub fn admit(&self, scope: &str, value: &str, max: u32) -> Result<(), StatusCode> {
        let mut window = self.0.lock().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        if window.start.elapsed() >= Duration::from_secs(60) {
            window.start = Instant::now();
            window.hits.clear();
        }
        let key = Sha256::new()
            .chain_update(scope)
            .chain_update([0])
            .chain_update(value)
            .finalize()
            .into();
        if window.hits.len() >= 8192 && !window.hits.contains_key(&key) {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        let hits = window.hits.entry(key).or_default();
        if *hits >= max {
            return Err(StatusCode::TOO_MANY_REQUESTS);
        }
        *hits += 1;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separates_scopes_and_rejects_excess() {
        let limits = Limits::new();
        assert!(limits.admit("register", "key", 1).is_ok());
        assert_eq!(
            limits.admit("register", "key", 1),
            Err(StatusCode::TOO_MANY_REQUESTS)
        );
        assert!(limits.admit("resend", "key", 1).is_ok());
    }
}
