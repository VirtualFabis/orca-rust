//! Worktree operations

use crate::Error;
use orca_core::{WorktreeId, RepositoryId, Result, WorktreeStatus, Worktree as WorktreeTrait};
use async_trait::async_trait;
use gix::Repository as GixRepository;
use std::path::PathBuf;

/// Git worktree wrapper
pub struct Worktree {
    id: WorktreeId,
    path: PathBuf,
    repo_id: RepositoryId,
    branch: String,
}

impl Worktree {
    pub fn new(id: WorktreeId, path: PathBuf, repo_id: RepositoryId, branch: String) -> Self {
        Self { id, path, repo_id, branch }
    }
}

#[async_trait]
impl WorktreeTrait for Worktree {
    fn id(&self) -> WorktreeId {
        self.id
    }

    fn path(&self) -> &PathBuf {
        &self.path
    }

    fn repository_id(&self) -> RepositoryId {
        self.repo_id
    }

    fn branch(&self) -> &str {
        &self.branch
    }

    async fn status(&self) -> Result<WorktreeStatus> {
        // TODO: Implement status checking
        Ok(WorktreeStatus {
            is_clean: true,
            ahead: 0,
            behind: 0,
            untracked_files: vec![],
            modified_files: vec![],
        })
    }

    async fn create(&self, branch: &str, base: Option<&str>) -> Result<WorktreeId> {
        // TODO: Implement worktree creation
        Ok(WorktreeId::new())
    }

    async fn delete(&self, force: bool) -> Result<()> {
        // TODO: Implement worktree deletion
        Ok(())
    }

    async fn switch(&self, branch: &str) -> Result<()> {
        // TODO: Implement branch switching
        Ok(())
    }
}