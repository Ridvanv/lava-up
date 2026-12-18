//! Every route path in one place.
//!
//! Routers register these constants and `#[utoipa::path(path = ...)]` annotations
//! reference the same constants, so a path is changed in exactly one spot and the
//! API docs can never drift from the real routes.

/// Builds a full API path from a path relative to the versioned prefix.
macro_rules! api {
    ($path:literal) => {
        concat!("/api/v1", $path)
    };
}

pub const API_PREFIX: &str = api!("");
pub const OPENAPI_SPEC: &str = api!("/openapi.json");

pub mod health {
    /// The only health endpoint: database and Redis status plus database uptime.
    pub const CHECK: &str = "/";
}

pub mod auth {
    pub const LOGIN: &str = api!("/auth/login");
    pub const LOGIN_TWO_FACTOR: &str = api!("/auth/login/two-factor");
    pub const REFRESH: &str = api!("/auth/refresh");
    pub const LOGOUT: &str = api!("/auth/logout");
    pub const LOGOUT_ALL: &str = api!("/auth/logout-all");
    pub const ME: &str = api!("/auth/me");
    pub const PASSWORD_CHANGE: &str = api!("/auth/password/change");
    pub const PASSWORD_FORGOT: &str = api!("/auth/password/forgot");
    pub const PASSWORD_RESET: &str = api!("/auth/password/reset");
    pub const ACTIVATE: &str = api!("/auth/activate");

    /// Native clients (bearer tokens in the JSON body instead of cookies).
    pub const TOKEN: &str = api!("/auth/token");
    pub const TOKEN_TWO_FACTOR: &str = api!("/auth/token/two-factor");
    pub const TOKEN_REFRESH: &str = api!("/auth/token/refresh");

    pub const TWO_FACTOR_SETUP: &str = api!("/auth/two-factor/setup");
    pub const TWO_FACTOR_ENABLE: &str = api!("/auth/two-factor/enable");
    pub const TWO_FACTOR_DISABLE: &str = api!("/auth/two-factor/disable");
    pub const RECOVERY_CODES: &str = api!("/auth/two-factor/recovery-codes");
    pub const ACCESS: &str = api!("/auth/access");
}

pub mod users {
    pub const COLLECTION: &str = api!("/users");
    pub const ITEM: &str = api!("/users/{id}");
    pub const ROLE: &str = api!("/users/{id}/role");
    pub const SESSIONS: &str = api!("/users/{id}/sessions");
    pub const INVITATION: &str = api!("/users/{id}/invitation");
    pub const DEACTIVATE: &str = api!("/users/{id}/deactivate");
    pub const REACTIVATE: &str = api!("/users/{id}/reactivate");
    pub const TWO_FACTOR: &str = api!("/users/{id}/two-factor");
}

pub mod workspaces {
    pub const COLLECTION: &str = api!("/workspaces");
    pub const ITEM: &str = api!("/workspaces/{id}");
    pub const ARCHIVE: &str = api!("/workspaces/{id}/archive");
    pub const RESTORE: &str = api!("/workspaces/{id}/restore");
    pub const MEMBERS: &str = api!("/workspaces/{id}/members");
    pub const MEMBER: &str = api!("/workspaces/{id}/members/{user_id}");
    /// The story point values the workspace's tasks may be estimated with.
    pub const POINT_SCALE: &str = api!("/workspaces/{id}/point-scale");
    /// The IANA time zone the workspace counts days in.
    pub const TIME_ZONE: &str = api!("/workspaces/{id}/time-zone");
    /// The workspace's tag list (list and add).
    pub const TAGS: &str = api!("/workspaces/{id}/tags");
    /// A tag carried by the workspace itself.
    pub const APPLIED_TAG: &str = api!("/workspaces/{id}/applied-tags/{tag_id}");
    pub const MEMBER_ROLE: &str = api!("/workspaces/{id}/members/{user_id}/role");
    pub const FIELD_VISIBILITY: &str = api!("/workspaces/{id}/fields/visibility");
    pub const FEATURES: &str = api!("/workspaces/{id}/features");
    pub const FOLDERS: &str = api!("/workspaces/{id}/folders");
    pub const FOLDER: &str = api!("/folders/{id}");
    pub const FOLDER_ARCHIVE: &str = api!("/folders/{id}/archive");
    pub const FOLDER_RESTORE: &str = api!("/folders/{id}/restore");
    pub const HIERARCHY: &str = api!("/workspaces/{id}/hierarchy");
    /// The team space (one per instance, above all spaces).
    pub const TEAM: &str = api!("/team");
    /// The team space's planning list (overview per month and capacity).
    pub const PLANNING: &str = api!("/workspaces/{id}/planning");
    /// A member's weekly capacity (planning).
    pub const MEMBER_CAPACITY: &str = api!("/workspaces/{id}/members/{user_id}/capacity");
    /// "Plan": turns a prep task of the planning list into a planned sprint in a project.
    pub const PLAN_SPRINT: &str = api!("/planning/tasks/{id}/sprint");
}

pub mod search {
    /// Tasks and doc pages of a workspace that match a query.
    pub const WORKSPACE_SEARCH: &str = api!("/workspaces/{id}/search");
}

pub mod live {
    /// Prefix of the typed `lavaup.live.v1.LiveService` routes.
    pub const RPC_PREFIX: &str = api!("/rpc");
    /// Stored notifications, newest first, cursor-paginated.
    pub const NOTIFICATIONS: &str = api!("/notifications");
    pub const UNREAD_COUNT: &str = api!("/notifications/unread-count");
    pub const NOTIFICATION_READ: &str = api!("/notifications/{id}/read");
    pub const NOTIFICATIONS_READ_ALL: &str = api!("/notifications/read-all");
}

pub mod push;

pub mod tags {
    pub const ITEM: &str = api!("/tags/{id}");
}

pub mod prep_lists {
    /// Company-wide prep lists (reusable sprint prep checklists).
    pub const COLLECTION: &str = api!("/prep-lists");
    pub const ITEM: &str = api!("/prep-lists/{id}");
}

pub mod teams {
    /// Company-wide teams of people.
    pub const COLLECTION: &str = api!("/teams");
    pub const ITEM: &str = api!("/teams/{id}");
    pub const MEMBER: &str = api!("/teams/{id}/members/{user_id}");
}

pub mod groups {
    /// The group overview of a workspace (list) and creating a group in it.
    pub const WORKSPACE_GROUPS: &str = api!("/workspaces/{id}/groups");
    pub const ITEM: &str = api!("/groups/{id}");
    pub const ARCHIVE: &str = api!("/groups/{id}/archive");
    pub const RESTORE: &str = api!("/groups/{id}/restore");
    pub const MEMBERS: &str = api!("/groups/{id}/members");
    pub const MEMBER: &str = api!("/groups/{id}/members/{user_id}");
    /// Teams on a group: their people are its members while they stay on it.
    pub const TEAMS: &str = api!("/groups/{id}/teams");
    pub const TEAM: &str = api!("/groups/{id}/teams/{team_id}");
    /// A tag carried by the group.
    pub const TAG: &str = api!("/groups/{id}/tags/{tag_id}");
}

pub mod statuses {
    /// A group's statuses (list) and adding one to it.
    pub const GROUP_STATUSES: &str = api!("/groups/{id}/statuses");
    pub const ORDER: &str = api!("/groups/{id}/statuses/order");
    pub const ITEM: &str = api!("/statuses/{id}");
    pub const ARCHIVE: &str = api!("/statuses/{id}/archive");
    pub const RESTORE: &str = api!("/statuses/{id}/restore");
    /// A space's statuses across all its lists: listing, adding and editing by name.
    pub const SPACE_STATUSES: &str = api!("/workspaces/{id}/statuses");
}

pub mod reporting {
    pub const GROUP_OVERVIEW: &str = api!("/groups/{id}/overview");
    pub const WORKSPACE_OVERVIEW: &str = api!("/workspaces/{id}/overview");
    pub const SPRINT_OVERVIEW: &str = api!("/sprints/{id}/overview");
    pub const EPIC_OVERVIEW: &str = api!("/epics/{id}/overview");
    /// Downloads the group overview as an `.xlsx` workbook.
    pub const GROUP_EXPORT: &str = api!("/groups/{id}/overview.xlsx");
    /// Downloads the workspace overview as an `.xlsx` workbook.
    pub const WORKSPACE_EXPORT: &str = api!("/workspaces/{id}/overview.xlsx");
    pub const GROUP_EXPORT_PDF: &str = api!("/groups/{id}/overview.pdf");
    pub const WORKSPACE_EXPORT_PDF: &str = api!("/workspaces/{id}/overview.pdf");
    /// The group board with columns generated from due dates.
    pub const DATE_BOARD: &str = api!("/groups/{id}/date-board");
}

pub mod automations {
    pub const GROUP_AUTOMATIONS: &str = api!("/groups/{id}/automations");
    pub const AUTOMATION: &str = api!("/automations/{id}");
    pub const ENABLED: &str = api!("/automations/{id}/enabled");
    pub const RUNS: &str = api!("/automations/{id}/runs");
    pub const TASK_RUNS: &str = api!("/tasks/{id}/automation-runs");
    pub const TEST: &str = api!("/automations/{id}/test");
}

pub mod dashboards {
    pub const WORKSPACE_DASHBOARDS: &str = api!("/workspaces/{id}/dashboards");
    pub const DASHBOARD: &str = api!("/dashboards/{id}");
    pub const ARCHIVE: &str = api!("/dashboards/{id}/archive");
    pub const RESTORE: &str = api!("/dashboards/{id}/restore");
    pub const WIDGETS: &str = api!("/dashboards/{id}/widgets");
    pub const WIDGET: &str = api!("/widgets/{id}");
    pub const LAYOUT: &str = api!("/dashboards/{id}/layout");
    pub const DATA: &str = api!("/dashboards/{id}/data");
    pub const WIDGET_DATA: &str = api!("/widgets/{id}/data");
}

pub mod chat {
    pub const CHANNELS: &str = api!("/chat/channels");
    pub const DIRECT: &str = api!("/chat/direct");
    pub const CHANNEL: &str = api!("/chat/channels/{id}");
    pub const ARCHIVE: &str = api!("/chat/channels/{id}/archive");
    pub const MEMBERS: &str = api!("/chat/channels/{id}/members");
    pub const MEMBER: &str = api!("/chat/channels/{id}/members/{user_id}");
    pub const READ: &str = api!("/chat/channels/{id}/read");
    pub const TYPING: &str = api!("/chat/channels/{id}/typing");
    pub const MESSAGES: &str = api!("/chat/channels/{id}/messages");
    pub const MESSAGE: &str = api!("/chat/messages/{id}");
    pub const MENTIONS: &str = api!("/chat/mentions");
    pub const PEOPLE: &str = api!("/chat/people");
    pub const EMOJIS: &str = api!("/chat/emojis");
    pub const EMOJI_IMAGE: &str = api!("/chat/emojis/{id}");
}

pub mod people {
    pub const PRESENCE: &str = api!("/people/presence");
    pub const HEARTBEAT: &str = api!("/people/me/heartbeat");
    pub const MY_STATUS: &str = api!("/people/me/status");
    pub const MY_PROFILE: &str = api!("/people/me/profile");
    pub const PROFILE: &str = api!("/people/{id}/profile");
    pub const ACTIVITY: &str = api!("/people/{id}/activity");
    pub const TASKS: &str = api!("/people/{id}/tasks");
    pub const COMMENTS: &str = api!("/people/{id}/comments");
}

pub mod work_notes {
    pub const NOTES: &str = api!("/tasks/{id}/work-notes");
}

pub mod planner {
    pub const PLANNER: &str = api!("/planner");
    pub const CAPACITY: &str = api!("/planner/members/{user_id}/capacity");
    pub const TIME_OFF: &str = api!("/planner/time-off");
    pub const TIME_OFF_ITEM: &str = api!("/planner/time-off/{id}");
}

pub mod sharing {
    /// Lists shares for one resource.
    pub const COLLECTION: &str = api!("/shares");
    pub const LINKS: &str = api!("/shares/links");
    pub const GRANTS: &str = api!("/shares/grants");
    pub const GRANT_VIEW: &str = api!("/shares/grants/view");
    pub const PUBLIC_VIEW: &str = api!("/shares/public/view");
    pub const ITEM: &str = api!("/shares/{id}");
}

mod integrations;
pub use integrations::{ai, backup, github, settings};

#[cfg(test)]
mod tests;

mod work;

pub use work::{
    attachments, audit, checklists, comments, docs, epics, fields, links, recurrence, sprints,
    tasks, templates, todo_lists, tracking,
};
