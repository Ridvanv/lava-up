pub mod github {
    pub const TASK_LINKS: &str = "/api/v1/tasks/{id}/github-links";
    pub const TASK_LINK: &str = "/api/v1/tasks/{id}/github-links/{link_id}";
    pub const CREATE_BRANCH: &str = "/api/v1/tasks/{id}/github/create-branch";
    pub const WEBHOOK: &str = "/api/v1/webhooks/github";
}

pub mod backup {
    pub const ONEDRIVE_RUNS: &str = api!("/admin/backups/onedrive");
    pub const ONEDRIVE_TRIGGER: &str = api!("/admin/backups/onedrive/trigger");
}

pub mod settings {
    /// The workspace's name and colour.
    pub const PROFILE: &str = api!("/workspace-profile");
    /// Every integration's state, for the settings page.
    pub const INTEGRATIONS: &str = api!("/admin/integrations");
    pub const GITHUB: &str = api!("/admin/integrations/github");
    pub const GITHUB_TEST: &str = api!("/admin/integrations/github/test");
    pub const ONEDRIVE: &str = api!("/admin/integrations/onedrive");
    pub const FCM: &str = api!("/admin/integrations/fcm");
    pub const FCM_TEST: &str = api!("/admin/integrations/fcm/test");
    /// The GitHub repository a space creates branches in.
    pub const SPACE_REPO: &str = api!("/workspaces/{id}/github-repo");
}

pub mod ai {
    /// Whether AI features can be used.
    pub const STATUS: &str = api!("/ai/status");
    /// Provider, model and API key (admins).
    pub const SETTINGS: &str = api!("/admin/ai");
    /// The models a key can use (admins).
    pub const MODELS: &str = api!("/admin/ai/models");
    /// Sends a short request with the saved settings (admins).
    pub const TEST: &str = api!("/admin/ai/test");
    pub const DELIVERY_DOCUMENTS: &str = api!("/ai/delivery-documents");
    /// The caller's AI documents being written or done.
    pub const RUNS: &str = api!("/ai/runs");
    pub const RUN: &str = api!("/ai/runs/{id}");
}
