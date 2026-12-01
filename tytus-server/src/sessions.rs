use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub const LIFETIME: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const TOKEN_LEN: usize = 32;

#[derive(Clone, Default)]
pub struct Sessions(Arc<Mutex<HashMap<String, Instant>>>);

impl Sessions {
    pub fn create(&self) -> String {
        let mut token_bytes = [0u8; TOKEN_LEN];
        getrandom::fill(&mut token_bytes).expect("OS random source");
        let token: String = token_bytes.iter().map(|b| format!("{b:02x}")).collect();

        let now = Instant::now();
        let mut sessions = self.0.lock().expect("sessions lock");
        sessions.retain(|_, expires_at| *expires_at > now);
        sessions.insert(token.clone(), now + LIFETIME);
        token
    }

    pub fn is_valid(&self, token: &str) -> bool {
        let mut sessions = self.0.lock().expect("sessions lock");
        match sessions.get(token).copied() {
            Some(expires_at) if expires_at > Instant::now() => true,
            Some(_) => {
                sessions.remove(token);
                false
            }
            None => false,
        }
    }

    pub fn remove(&self, token: &str) {
        self.0.lock().expect("sessions lock").remove(token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_session_is_valid() {
        let sessions = Sessions::default();
        let token = sessions.create();
        assert!(sessions.is_valid(&token));
    }

    #[test]
    fn unknown_token_is_invalid() {
        let sessions = Sessions::default();
        assert!(!sessions.is_valid("not-a-token"));
    }

    #[test]
    fn removed_session_is_invalid() {
        let sessions = Sessions::default();
        let token = sessions.create();
        sessions.remove(&token);
        assert!(!sessions.is_valid(&token));
    }

    #[test]
    fn expired_session_is_invalid_and_removed() {
        let sessions = Sessions::default();
        let token = sessions.create();
        let past = Instant::now() - Duration::from_secs(1);
        sessions.0.lock().unwrap().insert(token.clone(), past);

        assert!(!sessions.is_valid(&token));
        assert!(!sessions.0.lock().unwrap().contains_key(&token));
    }
}
