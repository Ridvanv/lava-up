//! In-memory mailer for tests: records every email instead of sending it.

use std::sync::{Mutex, PoisonError};

use super::{Email, Mailer};

#[derive(Default)]
pub struct InMemoryMailer {
    sent: Mutex<Vec<Email>>,
}

impl InMemoryMailer {
    pub fn sent(&self) -> Vec<Email> {
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The most recent email sent to `address`.
    pub fn last_to(&self, address: &str) -> Option<Email> {
        self.sent()
            .into_iter()
            .rev()
            .find(|email| email.to.email.to_string() == address)
    }
}

impl Mailer for InMemoryMailer {
    fn send(&self, email: Email) {
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(email);
    }
}
