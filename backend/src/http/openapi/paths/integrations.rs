use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(paths(
    crate::integrations::github::handlers::list_task_links,
    crate::integrations::github::handlers::create_task_link,
    crate::integrations::github::handlers::delete_task_link,
    crate::integrations::github::handlers::create_branch,
    crate::integrations::github::handlers::webhook,
    crate::backup::handlers::list_runs,
    crate::backup::handlers::trigger,
    crate::settings::handlers::profile,
    crate::settings::handlers::update_profile,
    crate::settings::handlers::integrations,
    crate::settings::handlers::update_github,
    crate::settings::handlers::disconnect_github,
    crate::settings::handlers::test_github,
    crate::settings::handlers::update_onedrive,
    crate::settings::handlers::disconnect_onedrive,
    crate::settings::handlers::update_fcm,
    crate::settings::handlers::disconnect_fcm,
    crate::settings::handlers::test_fcm,
    crate::settings::handlers::set_space_repo,
    crate::settings::handlers::clear_space_repo,
))]
pub struct IntegrationPaths;
