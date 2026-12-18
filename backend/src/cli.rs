//! Command-line interface.
//!
//! ```text
//! lava-up                                            # run the HTTP server
//! lava-up create-admin --email <email> --name <name> # invite the first admin
//! lava-up openapi                                    # print the OpenAPI document
//! ```

use anyhow::{Context, bail};

use crate::{
    audit::AuditContext,
    state::AppState,
    users::{
        model::Role,
        service::InviteUser,
        values::{DisplayName, Email},
    },
};

pub enum Command {
    Serve,
    CreateAdmin {
        email: Email,
        name: DisplayName,
    },
    /// Prints the OpenAPI document; needs no configuration or database.
    Openapi,
}

impl Command {
    pub fn parse(mut args: impl Iterator<Item = String>) -> anyhow::Result<Self> {
        match args.next().as_deref() {
            None | Some("serve") => Ok(Self::Serve),
            Some("openapi") => Ok(Self::Openapi),
            Some("create-admin") => {
                let (mut email, mut name) = (None, None);
                while let Some(flag) = args.next() {
                    let value = args
                        .next()
                        .with_context(|| format!("{flag} needs a value"))?;
                    match flag.as_str() {
                        "--email" => email = Some(value),
                        "--name" => name = Some(value),
                        other => bail!("unknown option {other}"),
                    }
                }
                let email = email.context("--email is required")?;
                let name = name.context("--name is required")?;
                Ok(Self::CreateAdmin {
                    email: Email::parse(&email)
                        .map_err(|error| anyhow::anyhow!("--email {error}"))?,
                    name: DisplayName::parse(&name)
                        .map_err(|error| anyhow::anyhow!("--name {error}"))?,
                })
            }
            Some(other) => {
                bail!("unknown command '{other}' (expected: serve, create-admin, openapi)")
            }
        }
    }
}

/// Invites an admin and prints the activation link, so the first admin can be
/// created even before email delivery is configured.
pub async fn create_admin(state: &AppState, email: Email, name: DisplayName) -> anyhow::Result<()> {
    let invitation = state
        .users
        .invite(
            AuditContext::system(),
            InviteUser {
                email,
                display_name: name,
                role: Role::Admin,
            },
        )
        .await?;
    println!(
        "Admin {} invited. Activation link (valid 72 hours, single use):\n{}",
        invitation.user.email, invitation.activation_link
    );
    Ok(())
}
