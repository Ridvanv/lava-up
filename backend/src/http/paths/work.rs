//! Paths of the planning and task API (sprints, epics, tasks and what hangs off them).

pub mod sprints {
    /// A group's sprints (list) and creating a sprint in it.
    pub const GROUP_SPRINTS: &str = api!("/groups/{id}/sprints");
    pub const ITEM: &str = api!("/sprints/{id}");
    pub const START: &str = api!("/sprints/{id}/start");
    pub const COMPLETE: &str = api!("/sprints/{id}/complete");
    /// Hiding the sprint's story points from chosen people.
    pub const POINT_LOCK: &str = api!("/sprints/{id}/point-lock");
    /// Planning tasks into the sprint.
    pub const TASKS: &str = api!("/sprints/{id}/tasks");
    /// Returning tasks of a group to its backlog.
    pub const BACKLOG: &str = api!("/groups/{id}/backlog");
    /// Hiding the story points of a space's backlog from chosen people.
    pub const BACKLOG_POINT_LOCK: &str = api!("/workspaces/{id}/backlog/point-lock");
}

pub mod epics {
    /// A group's epics (list) and creating an epic in it.
    pub const GROUP_EPICS: &str = api!("/groups/{id}/epics");
    pub const ITEM: &str = api!("/epics/{id}");
    pub const ARCHIVE: &str = api!("/epics/{id}/archive");
    pub const RESTORE: &str = api!("/epics/{id}/restore");
}

pub mod tasks {
    /// A group's tasks (list) and creating a task or subtask in it.
    pub const GROUP_TASKS: &str = api!("/groups/{id}/tasks");
    pub const ITEM: &str = api!("/tasks/{id}");
    pub const ARCHIVE: &str = api!("/tasks/{id}/archive");
    pub const RESTORE: &str = api!("/tasks/{id}/restore");
    /// The task's place among its siblings.
    pub const POSITION: &str = api!("/tasks/{id}/position");
    pub const SUBTASKS: &str = api!("/tasks/{id}/subtasks");
    pub const ASSIGNEE: &str = api!("/tasks/{id}/assignees/{user_id}");
    pub const TAG: &str = api!("/tasks/{id}/tags/{tag_id}");
    /// The task's epic.
    pub const EPIC: &str = api!("/tasks/{id}/epic");
    /// A task by its key (e.g. `WEB-142`) within a workspace.
    pub const BY_KEY: &str = api!("/workspaces/{id}/tasks/{key}");
    pub const WATCHERS: &str = api!("/tasks/{id}/watchers");
    /// The caller following the task.
    pub const MY_WATCH: &str = api!("/tasks/{id}/watchers/me");
    /// The task's history.
    pub const ACTIVITY: &str = api!("/tasks/{id}/activity");
    /// A group's tasks as board columns, one per status.
    pub const BOARD: &str = api!("/groups/{id}/board");
    /// The caller's assigned tasks across every group ("my tasks").
    pub const MINE: &str = api!("/me/tasks");
    pub const GROUP_LINKS: &str = api!("/tasks/{id}/links");
    pub const GROUP_LINK: &str = api!("/tasks/{id}/links/{group_id}");
}

pub mod comments {
    /// A task's comments (list) and commenting on it.
    pub const TASK_COMMENTS: &str = api!("/tasks/{id}/comments");
    pub const ITEM: &str = api!("/comments/{id}");
}

pub mod attachments {
    /// A task's files (list) and uploading one to it.
    pub const TASK_FILES: &str = api!("/tasks/{id}/attachments");
    /// Uploading a file to a comment.
    pub const COMMENT_FILES: &str = api!("/comments/{id}/attachments");
    pub const ITEM: &str = api!("/attachments/{id}");
    /// The file itself (download).
    pub const CONTENT: &str = api!("/attachments/{id}/content");
}

pub mod links {
    /// A task's dependency links (list) and linking it to another task.
    pub const TASK_LINKS: &str = api!("/tasks/{id}/dependency-links");
    pub const ITEM: &str = api!("/task-links/{id}");
    /// Links touching a group's tasks (the timeline's dependencies).
    pub const GROUP_LINKS: &str = api!("/groups/{id}/task-links");
}

pub mod docs {
    /// A workspace's docs (list the ones the caller sees; create one).
    pub const WORKSPACE_DOCS: &str = api!("/workspaces/{id}/docs");
    pub const ITEM: &str = api!("/docs/{id}");
    pub const ARCHIVE: &str = api!("/docs/{id}/archive");
    pub const RESTORE: &str = api!("/docs/{id}/restore");
    /// A doc's top-level pages, or the children of a page (`parent_page_id`); creating a page.
    pub const PAGES: &str = api!("/docs/{id}/pages");
    pub const PAGE: &str = api!("/pages/{id}");
    pub const PAGE_MOVE: &str = api!("/pages/{id}/move");
    pub const PAGE_ARCHIVE: &str = api!("/pages/{id}/archive");
    pub const PAGE_RESTORE: &str = api!("/pages/{id}/restore");
    /// A page's earlier versions.
    pub const REVISIONS: &str = api!("/pages/{id}/revisions");
    pub const REVISION: &str = api!("/pages/{id}/revisions/{version}");
    pub const REVISION_RESTORE: &str = api!("/pages/{id}/revisions/{version}/restore");
    pub const PAGE_BLOCKS: &str = api!("/pages/{id}/blocks");
    /// The live pages that link to a task.
    pub const TASK_BACKLINKS: &str = api!("/tasks/{id}/doc-pages");
    /// A page's files (list, and upload).
    pub const PAGE_FILES: &str = api!("/pages/{id}/attachments");
    /// One of a page's files (delete).
    pub const PAGE_FILE: &str = api!("/pages/{id}/attachments/{attachment_id}");
}

pub mod recurrence {
    /// A task's recurrence rule: read, set, and stop.
    pub const TASK_RECURRENCE: &str = api!("/tasks/{id}/recurrence");
}

pub mod tracking {
    /// A task's time entries (list) and logging a finished entry on it.
    pub const TASK_ENTRIES: &str = api!("/tasks/{id}/time-entries");
    /// Starting a timer on a task.
    pub const TASK_TIMER: &str = api!("/tasks/{id}/timer");
    /// The task's estimate and its time totals, subtasks included.
    pub const TASK_TIME: &str = api!("/tasks/{id}/time");
    pub const TASK_ESTIMATE: &str = api!("/tasks/{id}/time-estimate");
    /// The month a task is planned in (planning overview).
    pub const TASK_PLANNED_MONTH: &str = api!("/tasks/{id}/planned-month");
    /// One time entry: edit and delete.
    pub const ENTRY: &str = api!("/time-entries/{id}");
    /// Stops a running timer.
    pub const ENTRY_STOP: &str = api!("/time-entries/{id}/stop");
    /// The caller's own entries across the workspaces they can see.
    pub const MY_ENTRIES: &str = api!("/me/time-entries");
    /// The caller's own totals per day, week and task.
    pub const MY_TOTALS: &str = api!("/me/time-totals");
}

pub mod checklists {
    /// A task's checklists (list) and adding one to it.
    pub const TASK_CHECKLISTS: &str = api!("/tasks/{id}/checklists");
    pub const TASK_CHECKLIST_ORDER: &str = api!("/tasks/{id}/checklists/order");
    pub const ITEM: &str = api!("/checklists/{id}");
    /// A checklist's items (adding one).
    pub const ITEMS: &str = api!("/checklists/{id}/items");
    pub const ITEM_ORDER: &str = api!("/checklists/{id}/items/order");
    pub const CHECKLIST_ITEM: &str = api!("/checklist-items/{id}");
}

pub mod fields {
    /// A group's custom fields (list) and adding one to it.
    pub const GROUP_FIELDS: &str = api!("/groups/{id}/fields");
    pub const GROUP_FIELD_ORDER: &str = api!("/groups/{id}/fields/order");
    pub const ITEM: &str = api!("/fields/{id}");
    pub const ARCHIVE: &str = api!("/fields/{id}/archive");
    pub const RESTORE: &str = api!("/fields/{id}/restore");
    pub const OPTIONS: &str = api!("/fields/{id}/options");
    pub const OPTION_ORDER: &str = api!("/fields/{id}/options/order");
    pub const OPTION: &str = api!("/field-options/{id}");
    /// A task's value of one field.
    pub const TASK_VALUE: &str = api!("/tasks/{id}/fields/{field_id}");
    /// A space's fields across all its lists: listing, adding and renaming by name.
    pub const SPACE_FIELDS: &str = api!("/workspaces/{id}/fields");
}

pub mod todo_lists {
    pub const WORKSPACE_TODO_LISTS: &str = api!("/workspaces/{id}/todo-lists");
    pub const TODO_LIST: &str = api!("/todo-lists/{id}");
    pub const ARCHIVE: &str = api!("/todo-lists/{id}/archive");
    pub const RESTORE: &str = api!("/todo-lists/{id}/restore");
    pub const ITEMS: &str = api!("/todo-lists/{id}/items");
    pub const ITEM: &str = api!("/todo-items/{id}");
}

pub mod templates {
    pub const WORKSPACE_TEMPLATES: &str = api!("/workspaces/{id}/templates");
    pub const TEMPLATE: &str = api!("/templates/{id}");
    pub const ARCHIVE: &str = api!("/templates/{id}/archive");
    pub const RESTORE: &str = api!("/templates/{id}/restore");
    pub const INSTANTIATE: &str = api!("/templates/{id}/instantiate");
}

pub mod audit {
    pub const COLLECTION: &str = api!("/audit-events");
}
