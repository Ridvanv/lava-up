use utoipa::OpenApi;

use crate::{ai, chat, planner};

#[derive(OpenApi)]
#[openapi(
    paths(
        chat::handlers::channels,
        chat::handlers::create,
        chat::handlers::direct,
        chat::handlers::update,
        chat::handlers::archive,
        chat::handlers::members,
        chat::handlers::add_member,
        chat::handlers::remove_member,
        chat::handlers::mark_read,
        chat::handlers::typing,
        chat::handlers::messages,
        chat::handlers::post,
        chat::handlers::edit,
        chat::handlers::delete,
        chat::handlers::mentions,
        chat::handlers::people,
        chat::emoji::emojis,
        chat::emoji::emoji_image,
        crate::tasks::work_notes::handlers::list,
        crate::tasks::work_notes::handlers::create,
        planner::handlers::overview,
        planner::handlers::set_capacity,
        planner::handlers::create_time_off,
        planner::handlers::delete_time_off,
        ai::handlers::status,
        ai::handlers::settings,
        ai::handlers::update_settings,
        ai::handlers::clear_settings,
        ai::handlers::models,
        ai::handlers::test,
        ai::handlers::create_delivery_document,
        ai::handlers::runs,
        ai::handlers::run,
        crate::people::handlers::presence,
        crate::people::handlers::heartbeat,
        crate::people::handlers::set_status,
        crate::people::handlers::clear_status,
        crate::people::handlers::update_profile,
        crate::people::handlers::profile,
        crate::people::handlers::activity,
        crate::people::handlers::tasks,
        crate::people::handlers::comments,
    ),
    components(schemas(chat::model::Mention, chat::model::MentionKind, chat::model::ChannelKind, planner::model::TimeOffKind, ai::model::AiProvider, ai::dto::DocumentLanguage, ai::dto::AiRunStatus)),
    tags(
        (name = "chat", description = "Realtime chat: channels for everyone or one space, private channels and direct messages, with structured mentions. Live hints arrive as chat_message and chat_typing events on the Connect stream."),
        (name = "people", description = "Statuses, presence (online while the app sends a heartbeat every minute) and a person's profile: their activity, open tasks and comments on tasks the caller can see."),
        (name = "ai", description = "AI features: the provider settings (Anthropic, OpenAI or Groq with a model an admin picks) and generated documents such as the delivery document."),
        (name = "planner", description = "Workload: everyone's capacity, working days, time off and scheduled work. Anyone edits their own; others need workspaces.manage."),
    )
)]
pub struct ChatPaths;
