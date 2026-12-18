//! SMTP mailer (Mailpit in development, a real provider in production).

use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, MultiPart},
    transport::smtp::authentication::Credentials,
};
use tokio_util::task::TaskTracker;

use super::{Email, Mailer};
use crate::config::{SmtpConfig, SmtpTls};

pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
    /// Sends run as tracked tasks so shutdown can wait for them instead of dropping emails.
    tasks: TaskTracker,
}

impl SmtpMailer {
    pub fn new(config: &SmtpConfig, tasks: TaskTracker) -> anyhow::Result<Self> {
        type Transport = AsyncSmtpTransport<Tokio1Executor>;
        let builder = match config.tls {
            SmtpTls::None => Transport::builder_dangerous(&config.host),
            SmtpTls::StartTls => Transport::starttls_relay(&config.host)?,
            SmtpTls::Tls => Transport::relay(&config.host)?,
        }
        .port(config.port);

        let builder = match (&config.username, &config.password) {
            (Some(user), Some(pass)) => {
                builder.credentials(Credentials::new(user.clone(), pass.clone()))
            }
            _ => builder,
        };

        Ok(Self {
            transport: builder.build(),
            from: config.from.clone(),
            tasks,
        })
    }
}

impl Mailer for SmtpMailer {
    fn send(&self, email: Email) {
        let message = Message::builder()
            .from(self.from.clone())
            .to(email.to)
            .subject(email.subject)
            .multipart(MultiPart::alternative_plain_html(email.text, email.html));

        let message = match message {
            Ok(message) => message,
            Err(error) => {
                tracing::error!(error = %error, "failed to build email");
                return;
            }
        };

        let transport = self.transport.clone();
        self.tasks.spawn(async move {
            if let Err(error) = transport.send(message).await {
                tracing::error!(error = %error, "failed to send email");
            }
        });
    }
}
