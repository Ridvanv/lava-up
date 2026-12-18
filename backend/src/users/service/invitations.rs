//! Inviting users and (re)sending activation links.

use serde_json::json;
use uuid::Uuid;

use super::{ACTIVATION_TOKEN_TTL, UserService, issue_token};
use crate::{
    audit::{self, AuditAction, AuditContext, NewAuditEvent},
    db,
    error::{AppError, AppResult},
    infra::mailer::templates,
    users::{
        model::{Role, TokenPurpose, User, UserStatus},
        repository,
        values::{DisplayName, Email, mailbox},
    },
};

pub struct InviteUser {
    pub email: Email,
    pub display_name: DisplayName,
    pub role: Role,
}

/// Result of creating an invited user: the user and their activation link.
pub struct Invitation {
    pub user: User,
    pub activation_link: String,
}

impl UserService {
    /// Creates an invited user and emails them an activation link.
    pub async fn invite(
        &self,
        context: AuditContext,
        command: InviteUser,
    ) -> AppResult<Invitation> {
        let mut transaction = self.db.begin().await?;
        let user = repository::insert_invited(
            &mut *transaction,
            command.email.as_str(),
            command.display_name.as_str(),
            command.role,
        )
        .await
        .map_err(|error| {
            if db::is_unique_violation(&error, "users_email_key") {
                AppError::conflict("A user with this email already exists.")
            } else {
                error.into()
            }
        })?;
        let token = issue_token(
            &mut transaction,
            user.id,
            TokenPurpose::Activation,
            ACTIVATION_TOKEN_TTL,
        )
        .await?;
        let event = NewAuditEvent::new(context, AuditAction::UserInvited, user.id)
            .with_details(json!({ "role": user.role }));
        audit::repository::record(&mut *transaction, &event).await?;
        transaction.commit().await?;

        let activation_link = self.send_invitation(&user, &token)?;
        tracing::info!(user_id = %user.id, role = ?user.role, "user invited");
        Ok(Invitation {
            user,
            activation_link,
        })
    }

    /// Issues a fresh activation link for a user who has not activated yet.
    pub async fn resend_invitation(&self, id: Uuid) -> AppResult<User> {
        let mut transaction = self.db.begin().await?;
        let user = repository::find_by_id(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?;
        if user.status != UserStatus::Invited {
            return Err(AppError::conflict(
                "Only users who have not activated their account can be re-invited.",
            ));
        }
        let token = issue_token(
            &mut transaction,
            user.id,
            TokenPurpose::Activation,
            ACTIVATION_TOKEN_TTL,
        )
        .await?;
        transaction.commit().await?;

        self.send_invitation(&user, &token)?;
        tracing::info!(user_id = %user.id, "invitation re-sent");
        Ok(user)
    }

    fn send_invitation(&self, user: &User, token: &str) -> AppResult<String> {
        let link = self.link("activate", token);
        let to = mailbox(&user.email, Some(&user.display_name))?;
        let hours = ACTIVATION_TOKEN_TTL.as_secs() / 3600;
        self.mailer.send(templates::invitation(to, &link, hours)?);
        Ok(link)
    }
}
