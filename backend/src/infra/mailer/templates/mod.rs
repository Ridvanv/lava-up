//! Email templates: MJML for the HTML part, plain text for the text part.
//!
//! Templates live in `backend/templates/email/` and are compiled into the binary
//! by `askama`, which checks every variable at build time and HTML-escapes values
//! in the MJML templates. `mrml` then turns the filled-in MJML into email-safe HTML.
//!
//! Adding an email: a context struct, an `.mjml` + `.txt` pair extending the
//! layouts, two template structs, and a public function below.

use anyhow::{Context, anyhow};
use askama::Template;
use lettre::message::Mailbox;

use super::Email;

#[cfg(test)]
mod tests;

struct Invitation<'a> {
    name: Option<&'a str>,
    link: &'a str,
    valid_hours: u64,
}

#[derive(Template)]
#[template(path = "email/invitation.mjml", escape = "html")]
struct InvitationHtml<'a> {
    email: &'a Invitation<'a>,
}

#[derive(Template)]
#[template(path = "email/invitation.txt", escape = "none")]
struct InvitationText<'a> {
    email: &'a Invitation<'a>,
}

struct PasswordReset<'a> {
    name: Option<&'a str>,
    link: &'a str,
    valid_minutes: u64,
}

#[derive(Template)]
#[template(path = "email/password_reset.mjml", escape = "html")]
struct PasswordResetHtml<'a> {
    email: &'a PasswordReset<'a>,
}

#[derive(Template)]
#[template(path = "email/password_reset.txt", escape = "none")]
struct PasswordResetText<'a> {
    email: &'a PasswordReset<'a>,
}

struct PasswordChanged<'a> {
    name: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "email/password_changed.mjml", escape = "html")]
struct PasswordChangedHtml<'a> {
    email: &'a PasswordChanged<'a>,
}

#[derive(Template)]
#[template(path = "email/password_changed.txt", escape = "none")]
struct PasswordChangedText<'a> {
    email: &'a PasswordChanged<'a>,
}

struct TwoFactorChanged<'a> {
    name: Option<&'a str>,
    change: &'a str,
}

#[derive(Template)]
#[template(path = "email/two_factor_changed.mjml", escape = "html")]
struct TwoFactorChangedHtml<'a> {
    email: &'a TwoFactorChanged<'a>,
}

#[derive(Template)]
#[template(path = "email/two_factor_changed.txt", escape = "none")]
struct TwoFactorChangedText<'a> {
    email: &'a TwoFactorChanged<'a>,
}

/// What happened to the user's two-factor authentication.
#[derive(Debug, Clone, Copy)]
pub enum TwoFactorChange {
    Enabled,
    Disabled,
    ResetByAdmin,
}

impl TwoFactorChange {
    fn describe(self) -> &'static str {
        match self {
            Self::Enabled => "turned on",
            Self::Disabled => "turned off",
            Self::ResetByAdmin => "reset by an administrator",
        }
    }
}

pub fn invitation(to: Mailbox, link: &str, valid_hours: u64) -> anyhow::Result<Email> {
    let name = to.name.clone();
    let email = Invitation {
        name: name.as_deref(),
        link,
        valid_hours,
    };
    build(
        to,
        "You have been invited to Lava Up",
        &InvitationHtml { email: &email },
        &InvitationText { email: &email },
    )
}

pub fn password_reset(to: Mailbox, link: &str, valid_minutes: u64) -> anyhow::Result<Email> {
    let name = to.name.clone();
    let email = PasswordReset {
        name: name.as_deref(),
        link,
        valid_minutes,
    };
    build(
        to,
        "Reset your Lava Up password",
        &PasswordResetHtml { email: &email },
        &PasswordResetText { email: &email },
    )
}

pub fn password_changed(to: Mailbox) -> anyhow::Result<Email> {
    let name = to.name.clone();
    let email = PasswordChanged {
        name: name.as_deref(),
    };
    build(
        to,
        "Your Lava Up password was changed",
        &PasswordChangedHtml { email: &email },
        &PasswordChangedText { email: &email },
    )
}

pub fn two_factor_changed(to: Mailbox, change: TwoFactorChange) -> anyhow::Result<Email> {
    let name = to.name.clone();
    let email = TwoFactorChanged {
        name: name.as_deref(),
        change: change.describe(),
    };
    build(
        to,
        &format!("Lava Up two-factor authentication {}", change.describe()),
        &TwoFactorChangedHtml { email: &email },
        &TwoFactorChangedText { email: &email },
    )
}

fn build(
    to: Mailbox,
    subject: &str,
    html: &impl Template,
    text: &impl Template,
) -> anyhow::Result<Email> {
    let mjml = html
        .render()
        .context("failed to fill in the MJML template")?;
    let text = text
        .render()
        .context("failed to fill in the text template")?;
    Ok(Email {
        to,
        subject: subject.to_owned(),
        text,
        html: mjml_to_html(&mjml)?,
    })
}

/// Renders MJML into HTML that works in Outlook, Gmail and mobile clients.
fn mjml_to_html(mjml: &str) -> anyhow::Result<String> {
    let parsed = mrml::parse(mjml).map_err(|error| anyhow!("invalid MJML: {error}"))?;
    parsed
        .element
        .render(&mrml::prelude::render::RenderOptions::default())
        .map_err(|error| anyhow!("MJML rendering failed: {error}"))
}
