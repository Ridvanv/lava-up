use super::{Adapters, AppState};
use crate::{
    access::AccessService,
    audit::AuditService,
    auth::{AuthService, session::SessionCache, two_factor::SecretCipher},
    automations::{AutomationDeps, AutomationService},
    config::Config,
    dashboards::DashboardService,
    docs::{DocService, realtime::DocRealtimeService},
    epics::EpicService,
    groups::GroupService,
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
use sqlx::PgPool;
use std::sync::Arc;

impl AppState {
    pub fn new(config: Arc<Config>, db: PgPool, adapters: Adapters) -> Self {
        let session_cache = SessionCache::new(adapters.cache.clone());
        let rate_limiter = adapters.rate_limiter.clone();
        let users = UserService::new(db.clone(), adapters.mailer.clone(), &config.public_url);
        let auth = AuthService::new(
            db.clone(),
            adapters.mailer,
            rate_limiter.clone(),
            users.clone(),
            session_cache,
            config.session.clone(),
            SecretCipher::new(&config.two_factor_key),
        );
        let audit = AuditService::new(db.clone());
        let access = AccessService::new(db.clone(), adapters.cache.clone());
        let workspaces = WorkspaceService::new(db.clone());
        let folders = FolderService::new(db.clone());
        let groups = GroupService::new(db.clone());
        let statuses = StatusService::new(db.clone(), adapters.cache.clone());
        let sprints = SprintService::new(db.clone());
        let epics = EpicService::new(db.clone());
        let tags = TagService::new(db.clone(), adapters.cache.clone());
        let tasks = TaskService::new(db.clone(), adapters.files.clone());
        let checklists = ChecklistService::new(db.clone(), tasks.clone());
        let comments = CommentService::new(db.clone(), tasks.clone(), adapters.files.clone());
        let links = LinkService::new(db.clone(), tasks.clone());
        let task_group_links = crate::tasks::group_links::TaskGroupLinkService::new(
            db.clone(),
            tasks.clone(),
            groups.clone(),
        );
        let attachments = AttachmentService::new(
            db.clone(),
            tasks.clone(),
            adapters.files.clone(),
            config.attachments,
        );
        let hub = EventHub::default();
        let fields = FieldService::new(db.clone(), adapters.cache.clone(), hub.clone());
        let tracking = TimeService::new(db.clone(), tasks.clone());
        let reporting = ReportingService::new(db.clone(), access.clone());
        let dashboards =
            DashboardService::new(db.clone(), access.clone(), reporting.clone(), tasks.clone());
        let recurrence = RecurrenceService::new(db.clone(), tasks.clone());
        let push = PushService::new(db.clone(), &config.push);
        let notifications = NotificationService::new(db.clone(), hub.clone(), push.clone());
        let docs = DocService::new(
            db.clone(),
            access.clone(),
            tasks.clone(),
            attachments.clone(),
            notifications.clone(),
        );
        let sharing = ShareService::new(
            db.clone(),
            access.clone(),
            adapters.cache.clone(),
            rate_limiter,
            workspaces.clone(),
            groups.clone(),
            tasks.clone(),
            docs.clone(),
            sprints.clone(),
        );
        let search = SearchService::new(db.clone());
        let docs_realtime =
            DocRealtimeService::new(db.clone(), hub.clone(), docs.clone(), access.clone());
        let automations = AutomationService::new(
            db.clone(),
            access.clone(),
            AutomationDeps {
                groups: groups.clone(),
                tasks: tasks.clone(),
                checklists: checklists.clone(),
                comments: comments.clone(),
                fields: fields.clone(),
                sprints: sprints.clone(),
                notifications: notifications.clone(),
            },
        );
        let todo_lists = TodoListService::new(db.clone());
        let chat = crate::chat::ChatService::new(db.clone(), hub.clone());
        let templates = TemplateService::new(db.clone());
        let settings =
            crate::settings::SettingsService::new(db.clone(), config.clone(), push.clone());
        let github = GitHubService::new(db.clone(), settings.clone(), tasks.clone());
        let onedrive_backup = OneDriveBackupService::new(
            db.clone(),
            config.clone(),
            adapters.files.clone(),
            settings.clone(),
        );
        Self {
            config,
            db,
            access,
            cache: adapters.cache,
            auth,
            users,
            audit,
            workspaces,
            folders,
            groups,
            statuses,
            sprints,
            epics,
            tags,
            tasks,
            checklists,
            comments,
            links,
            task_group_links,
            attachments,
            fields,
            tracking,
            reporting,
            dashboards,
            recurrence,
            docs,
            docs_realtime,
            sharing,
            search,
            notifications,
            push,
            automations,
            todo_lists,
            chat,
            templates,
            github,
            onedrive_backup,
            settings,
            hub,
        }
    }
}
