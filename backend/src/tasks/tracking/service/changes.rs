//! Logging, editing and deleting time entries.

use time::OffsetDateTime;
use uuid::Uuid;

use super::{TimeService, ensure_may_change, lock_active_task, reload};
use crate::{
    error::{AppError, AppResult},
    tasks::{
        service::TaskEditor,
        tracking::{
            model::{EntryFields, TimeEntry},
            repository,
            values::{ManualSpan, ensure_order},
        },
    },
    workspaces::model::Viewer,
};

/// The changes of an entry. A field left out stays as it is. A note of
/// `Some(None)` clears the note.
#[derive(Debug, Clone, Default)]
pub struct EntryChanges {
    pub started_at: Option<OffsetDateTime>,
    pub ended_at: Option<OffsetDateTime>,
    pub note: Option<Option<String>>,
}

impl TimeService {
    /// Logs a finished entry on the task. `404` if the task is not visible;
    /// `409` if it is archived.
    pub async fn log_manual(
        &self,
        viewer: Viewer,
        task_id: Uuid,
        span: ManualSpan,
        note: Option<&str>,
    ) -> AppResult<TimeEntry> {
        let mut transaction = self.db.begin().await?;
        let task = lock_active_task(&mut transaction, viewer, task_id).await?;
        let fields = EntryFields {
            started_at: span.started_at,
            ended_at: Some(span.ended_at),
            note,
        };
        let id = repository::entries::insert(
            &mut *transaction,
            task.id,
            task.group_id,
            viewer.user_id,
            &fields,
        )
        .await?;
        let entry = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(entry)
    }

    /// Changes an entry. The owner or a manager (`403`); `409` if the task is
    /// archived; `422` if the entry would end before it starts.
    pub async fn update(
        &self,
        editor: TaskEditor,
        id: Uuid,
        changes: EntryChanges,
    ) -> AppResult<TimeEntry> {
        let mut transaction = self.db.begin().await?;
        let task_id = repository::entries::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?
            .task_id;
        lock_active_task(&mut transaction, editor.viewer, task_id).await?;
        let current = reload(&mut transaction, id).await?;
        ensure_may_change(editor, &current)?;
        let started_at = changes.started_at.unwrap_or(current.started_at);
        let ended_at = changes.ended_at.or(current.ended_at);
        ensure_order(started_at, ended_at)
            .map_err(|message| AppError::field("ended_at", message))?;
        let note = changes.note.unwrap_or(current.note);
        let fields = EntryFields {
            started_at,
            ended_at,
            note: note.as_deref(),
        };
        repository::entries::update(&mut *transaction, id, &fields).await?;
        let entry = reload(&mut transaction, id).await?;
        transaction.commit().await?;
        Ok(entry)
    }

    /// Deletes an entry for good. The owner or a manager (`403`); `409` if
    /// the task is archived.
    pub async fn delete(&self, editor: TaskEditor, id: Uuid) -> AppResult<()> {
        let mut transaction = self.db.begin().await?;
        let task_id = repository::entries::find(&mut *transaction, id)
            .await?
            .ok_or(AppError::NotFound)?
            .task_id;
        lock_active_task(&mut transaction, editor.viewer, task_id).await?;
        let current = reload(&mut transaction, id).await?;
        ensure_may_change(editor, &current)?;
        repository::entries::delete(&mut *transaction, id).await?;
        transaction.commit().await?;
        Ok(())
    }
}
