//! Application state: the composition root where services are wired together.
//!
//! Built once at startup (and once per integration test). Handlers extract only
//! what they need, e.g. `State<AuthService>`, via `FromRef`.

mod build;

use std::sync::Arc;

use axum::extract::FromRef;
use sqlx::PgPool;

use crate::{
    access::AccessService,
    audit::AuditService,
    auth::AuthService,
    automations::AutomationService,
    config::Config,
    dashboards::DashboardService,
    docs::{DocService, realtime::DocRealtimeService},
    epics::EpicService,
    groups::GroupService,
    infra::{cache::Cache, mailer::Mailer, rate_limit::RateLimiter, storage::FileStore},
    live::{EventHub, NotificationService},
    push::PushService,
    reporting::ReportingService,
    search::SearchService,
    sharing::ShareService,
    sprints::SprintService,
    statuses::StatusService,
    tasks::{
        TaskService, attachments::AttachmentService, checklists::ChecklistService,
        comments::CommentService, fields::FieldService, links::LinkService,
        recurrence::RecurrenceService, tracking::TimeService,
    },
    templates::TemplateService,
    todo_lists::TodoListService,
    users::UserService,
    workspaces::{WorkspaceService, folders::FolderService, tags::TagService},
};
use crate::{backup::OneDriveBackupService, integrations::github::GitHubService};

#[derive(Clone, FromRef)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: PgPool,
    pub access: AccessService,
    pub cache: Cache,
    pub auth: AuthService,
    pub users: UserService,
    pub audit: AuditService,
    pub workspaces: WorkspaceService,
    pub folders: FolderService,
    pub groups: GroupService,
    pub statuses: StatusService,
    pub sprints: SprintService,
    pub epics: EpicService,
    pub tags: TagService,
    pub tasks: TaskService,
    pub checklists: ChecklistService,
    pub comments: CommentService,
    pub links: LinkService,
    pub task_group_links: crate::tasks::group_links::TaskGroupLinkService,
    pub attachments: AttachmentService,
    pub fields: FieldService,
    pub tracking: TimeService,
    pub reporting: ReportingService,
    pub dashboards: DashboardService,
    pub recurrence: RecurrenceService,
    pub docs: DocService,
    pub docs_realtime: DocRealtimeService,
    pub sharing: ShareService,
    pub search: SearchService,
    pub notifications: NotificationService,
    pub push: PushService,
    pub automations: AutomationService,
    pub todo_lists: TodoListService,
    pub chat: crate::chat::ChatService,
    pub templates: TemplateService,
    pub github: GitHubService,
    pub onedrive_backup: OneDriveBackupService,
    pub settings: crate::settings::SettingsService,
    pub hub: EventHub,
}

/// Infrastructure adapters, swapped for in-memory versions in tests.
pub struct Adapters {
    pub mailer: Arc<dyn Mailer>,
    pub rate_limiter: Arc<dyn RateLimiter>,
    pub cache: Cache,
    pub files: Arc<dyn FileStore>,
}
