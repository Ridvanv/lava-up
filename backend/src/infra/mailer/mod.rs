//! Outgoing email (port + adapters).

mod memory;
mod smtp;
pub mod templates;

pub use memory::InMemoryMailer;
pub use smtp::SmtpMailer;

use lettre::message::Mailbox;

/// A rendered email, sent as `multipart/alternative` (plain text + HTML).
#[derive(Debug, Clone)]
pub struct Email {
    pub to: Mailbox,
    pub subject: String,
    pub text: String,
    pub html: String,
}

/// Sends email without blocking the request.
///
/// Fire-and-forget: delivery happens in the background and failures are logged.
/// This also keeps response times identical whether or not an email was sent,
/// which prevents account enumeration through timing.
pub trait Mailer: Send + Sync + 'static {
    fn send(&self, email: Email);
}
