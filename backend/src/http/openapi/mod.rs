//! OpenAPI document, generated from the handler annotations.

mod errors;
mod operation_ids;
mod paths;
mod required_fields;
mod response_descriptions;

use axum::Json;
use utoipa::{
    Modify, OpenApi,
    openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use crate::error::{ErrorCode, ErrorResponse};
use errors::ErrorResponses;
use operation_ids::UniqueOperationIds;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Lava Up API",
        description = include_str!("description.md")
    ),
    components(schemas(
        ErrorResponse, ErrorCode,
        crate::sharing::dto::SharedDocResponse,
        crate::sharing::dto::SharedSprintResponse,
        crate::workspaces::folders::dto::FolderResponse,
        crate::workspaces::folders::dto::CreateFolderRequest,
        crate::workspaces::folders::dto::UpdateFolderRequest,
        crate::workspaces::folders::hierarchy::WorkspaceHierarchyResponse,
        crate::workspaces::folders::hierarchy::HierarchyFolder,
        crate::workspaces::folders::hierarchy::HierarchyGroup,
        crate::tasks::group_links::dto::TaskGroupLinkResponse,
        crate::tasks::group_links::dto::CreateTaskGroupLinkRequest,
        crate::todo_lists::dto::TodoListResponse,
        crate::todo_lists::dto::CreateTodoListRequest,
        crate::todo_lists::dto::UpdateTodoListRequest,
        crate::todo_lists::dto::TodoItemResponse,
        crate::todo_lists::dto::CreateTodoItemRequest,
        crate::todo_lists::dto::UpdateTodoItemRequest,
        crate::templates::dto::TemplateResponse,
        crate::templates::dto::CreateTemplateRequest,
        crate::templates::dto::UpdateTemplateRequest,
        crate::templates::dto::InstantiateTemplateRequest,
        crate::templates::model::TemplateKind,
        crate::integrations::github::dto::TaskGitHubLinkResponse,
        crate::integrations::github::dto::CreateTaskGitHubLinkRequest,
        crate::integrations::github::dto::CreateBranchRequest,
        crate::integrations::github::model::GitHubRefType,
        crate::backup::model::BackupRun,
        crate::backup::model::BackupStatus,
        crate::settings::dto::WorkspaceProfileResponse,
        crate::settings::dto::UpdateWorkspaceProfileRequest,
        crate::settings::dto::SecretState,
        crate::settings::dto::SpaceRepoResponse,
        crate::settings::dto::WebhookDeliveryResponse,
        crate::settings::dto::GitHubIntegrationResponse,
        crate::settings::dto::OneDriveIntegrationResponse,
        crate::settings::dto::PushIntegrationResponse,
        crate::settings::dto::EmailIntegrationResponse,
        crate::settings::dto::IntegrationsResponse,
        crate::settings::dto::UpdateGitHubRequest,
        crate::settings::dto::UpdateOneDriveRequest,
        crate::settings::dto::SpaceRepoRequest,
        crate::settings::dto::GitHubTestResponse,
        crate::settings::dto::UpdateFcmRequest,
        crate::settings::dto::FcmTestResponse,
        crate::settings::model::SettingSource,
        crate::docs::dto::PageBlocksResponse,
        crate::docs::dto::ReplacePageBlocksRequest,
        crate::docs::blocks::Block,
        crate::docs::blocks::BlockType,
        crate::docs::blocks::BlockAttrs,
        crate::docs::blocks::RichText,
        crate::docs::blocks::RichTextMark,
        crate::push::PushPlatform,
        crate::push::RegisterDeviceRequest,
        crate::push::PushDeviceResponse,
        crate::push::PushPreferenceResponse,
        crate::push::UpdatePushPreferenceRequest,
        // Referenced from query parameters and nested responses only, so
        // utoipa does not collect them on its own.
        crate::reporting::model::DateBucketKind,
        crate::tasks::order::TaskSort,
        crate::tasks::dto::SubtaskDepth,
        crate::automations::dto::AutomationRunResponse,
    )),
    security(("session_cookie" = []), ("bearer_token" = [])),
    tags(
        (name = "auth", description = "Login (browser cookies or native bearer tokens), sessions and passwords"),
        (name = "two-factor", description = "Two-factor authentication of the logged-in user"),
        (name = "users", description = "Users: viewing (users.view) and administration (users.manage)"),
        (name = "audit", description = "Security audit log (audit.view)"),
        (name = "workspaces", description = "Workspaces and members (workspaces.manage to change)"),
        (name = "prep_lists", description = "Reusable checklists for getting a sprint ready; a project can pick its default (sprints.manage to change)"),
        (name = "teams", description = "Company-wide teams of people, which can be added to groups (groups.manage to change)"),
        (name = "groups", description = "Groups inside a workspace and their members (groups.manage to change)"),
        (name = "statuses", description = "Each group's workflow statuses (statuses.manage to change)"),
        (name = "automations", description = "Group-owned typed rules and their run history (statuses.manage to change; work.view to read)"),
        (name = "sprints", description = "Sprints of a group: plan, start, complete (sprints.manage to change)"),
        (name = "epics", description = "Epics of a group with their progress (backlog.manage to change)"),
        (name = "tags", description = "Each workspace's tag list, and tags on workspaces and groups"),
        (name = "todo-lists", description = "Standalone workspace todo lists and items"),
        (name = "templates", description = "Reusable workspace templates and instantiation"),
        (name = "github", description = "GitHub branch links, create-branch action, and signed webhook ingestion"),
        (name = "backup", description = "Admin-triggered and scheduled OneDrive backups"),
        (name = "settings", description = "Workspace settings: profile and integrations"),
        (name = "fields", description = "Custom fields of a group and their values on tasks (statuses.manage to define)"),
        (name = "attachments", description = "Files on tasks and comments; uploads are the raw request body, downloads are attachments"),
        (name = "comments", description = "Comments on tasks with @mentions (comments.moderate to delete others')"),
        (name = "docs", description = "Docs: pages of Markdown (GitHub-flavoured; raw HTML refused) in a tree, with versions and files. Links: attachment:<id> for a file of the page, task:<KEY> for a task"),
        (name = "search", description = "Full-text search over tasks and doc pages, for what the caller can see"),
        (name = "recurrence", description = "Recurring tasks: a rule that creates the next occurrence on completion or on its own date (background jobs)"),
        (name = "time", description = "Time entries and timers on tasks, task estimates, and totals per user, day, week and task (days in the workspace time zone)"),
        (name = "reporting", description = "Week 19 read-only overviews, .xlsx exports and due-date board columns (work.view; scoped to what the caller can see)"),
        (name = "dashboards", description = "Week 21 user-built dashboards: typed widget configurations and data recomputed for the requesting viewer (work.view)"),
        (name = "checklists", description = "Checklists inside a task (whoever may edit the task changes them)"),
        (name = "tasks", description = "Tasks and subtasks of a group, my tasks (tasks.manage to create and organize)"),
        (name = "notifications", description = "Stored in-app notifications. Live events use the typed Connect RPC contract in proto/lavaup/live/v1/live.proto, not this document."),
        (name = "sharing", description = "Weeks 23a/23b: hashed public links and account grants; both resolve to a read-only view of one resource"),
    )
)]
pub struct ApiDoc;

/// The two ways to authenticate. Endpoints that need no login say `security(())`.
struct SecuritySchemes;

impl Modify for SecuritySchemes {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "session_cookie",
            SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::with_description(
                "lavaup_session",
                "Browser session cookie (`__Host-lavaup_session` over HTTPS). \
                 State-changing requests also need the `X-CSRF-Token` header.",
            ))),
        );
        components.add_security_scheme(
            "bearer_token",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .description(Some(
                        "Non-browser clients: the `access_token` from /auth/token or /auth/token/refresh.",
                    ))
                    .build(),
            ),
        );
    }
}

/// The whole document: the API description and both path lists, with the
/// security schemes and the error responses applied to every operation.
pub fn document() -> utoipa::openapi::OpenApi {
    let mut document = ApiDoc::openapi();
    document.merge(paths::AccessPaths::openapi());
    document.merge(paths::AutomationPaths::openapi());
    document.merge(paths::CorePaths::openapi());
    document.merge(paths::WorkPaths::openapi());
    document.merge(paths::DashboardPaths::openapi());
    document.merge(paths::LivePaths::openapi());
    document.merge(paths::PushPaths::openapi());
    document.merge(paths::SharingPaths::openapi());
    document.merge(paths::IntegrationPaths::openapi());
    document.merge(paths::ChatPaths::openapi());
    SecuritySchemes.modify(&mut document);
    ErrorResponses.modify(&mut document);
    UniqueOperationIds.modify(&mut document);
    required_fields::require_response_fields(&mut document);
    response_descriptions::describe_responses(&mut document);
    document
}

pub async fn spec() -> Json<utoipa::openapi::OpenApi> {
    Json(document())
}

#[cfg(test)]
mod tests {
    // utoipa keeps one schema per name, so two DTOs with the same name
    // silently document one operation with the other's body.
    #[test]
    fn share_links_and_task_links_have_their_own_request_schemas() {
        let document = serde_json::to_value(super::document()).unwrap();
        let body = |path: &str| {
            document["paths"][path]["post"]["requestBody"]["content"]["application/json"]["schema"]
                ["$ref"]
                .clone()
        };
        assert_eq!(
            body("/api/v1/shares/links"),
            "#/components/schemas/CreateShareLinkRequest"
        );
        assert_eq!(
            body("/api/v1/tasks/{id}/dependency-links"),
            "#/components/schemas/CreateLinkRequest"
        );
    }
}
