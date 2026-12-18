//! The audited actions.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// What happened. Stored as the `audit_action` Postgres enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, sqlx::Type)]
#[sqlx(type_name = "ops.audit_action", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    UserInvited,
    UserActivated,
    UserRoleChanged,
    UserDeactivated,
    UserReactivated,
    SessionsRevoked,
    PasswordChanged,
    PasswordReset,
    AccountLocked,
    RefreshTokenReused,
    WorkspaceCreated,
    WorkspaceUpdated,
    WorkspaceArchived,
    WorkspaceRestored,
    WorkspaceMemberAdded,
    WorkspaceMemberRemoved,
    GroupCreated,
    GroupUpdated,
    GroupArchived,
    GroupRestored,
    GroupMemberAdded,
    GroupMemberRemoved,
    WorkspaceFolderCreated,
    WorkspaceFolderUpdated,
    WorkspaceFolderArchived,
    WorkspaceFolderRestored,
    GroupFolderChanged,
    TaskListLinkCreated,
    TaskListLinkRemoved,
    TwoFactorEnabled,
    TwoFactorDisabled,
    TwoFactorReset,
    RecoveryCodeUsed,
    RecoveryCodesRegenerated,
    ShareLinkCreated,
    ShareLinkRevoked,
    ShareGrantCreated,
    ShareGrantRevoked,
    WorkspaceMemberRoleChanged,
    FieldVisibilityChanged,
    FeatureGateChanged,
    TodoListCreated,
    TodoListUpdated,
    TodoListArchived,
    TodoListRestored,
    TodoItemCreated,
    TodoItemUpdated,
    TodoItemDeleted,
    TemplateCreated,
    TemplateUpdated,
    TemplateArchived,
    TemplateRestored,
    TemplateInstantiated,
    // The database spells these `github_…`/`onedrive_…`; snake_case would split the brand names.
    #[sqlx(rename = "github_branch_linked")]
    #[serde(rename = "github_branch_linked")]
    GitHubBranchLinked,
    #[sqlx(rename = "github_branch_unlinked")]
    #[serde(rename = "github_branch_unlinked")]
    GitHubBranchUnlinked,
    #[sqlx(rename = "github_branch_created")]
    #[serde(rename = "github_branch_created")]
    GitHubBranchCreated,
    #[sqlx(rename = "github_webhook_received")]
    #[serde(rename = "github_webhook_received")]
    GitHubWebhookReceived,
    #[sqlx(rename = "onedrive_backup_started")]
    #[serde(rename = "onedrive_backup_started")]
    OneDriveBackupStarted,
    #[sqlx(rename = "onedrive_backup_completed")]
    #[serde(rename = "onedrive_backup_completed")]
    OneDriveBackupCompleted,
    #[sqlx(rename = "onedrive_backup_failed")]
    #[serde(rename = "onedrive_backup_failed")]
    OneDriveBackupFailed,
    WorkspaceProfileUpdated,
    IntegrationSettingsUpdated,
}
