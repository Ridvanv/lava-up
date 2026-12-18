use anyhow::Context;
use sqlx::PgPool;

use super::OneDriveBackupService;
use crate::{
    infra::BoxFuture,
    jobs::{self, Job},
};

pub struct OneDriveBackupJobHandler {
    service: OneDriveBackupService,
}

impl OneDriveBackupJobHandler {
    pub fn new(_db: PgPool, service: OneDriveBackupService) -> Self {
        Self { service }
    }
}

impl jobs::Handler for OneDriveBackupJobHandler {
    fn handle<'a>(&'a self, job: &'a Job) -> BoxFuture<'a, anyhow::Result<()>> {
        Box::pin(async move {
            let Job::OneDriveBackup(_) = job else {
                anyhow::bail!("unexpected job");
            };
            self.service
                .run_scheduled()
                .await
                .context("onedrive backup job")?;
            Ok(())
        })
    }
}
