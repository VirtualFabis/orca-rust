//! Repository operations

use crate::Error;
use orca_core::{RepositoryId, Result, WorktreeId};
use async_trait::async_trait;
use gix::Repository as GixRepository;
use std::path::PathBuf;

/// Git repository wrapper
pub struct Repository {
    inner: GixRepository,
    id: RepositoryId,
    path: PathBuf,
    url: Option<String>,
}

impl Repository {
    pub fn open(path: &PathBuf) -> Result<Self> {
        let inner = GixRepository::discover(path)?;
        let id = RepositoryId::new();
        let url = inner.remote("origin").ok().and_then(|r| r.url().map(|u| u.to_string()));
        Ok(Self { inner, id, path: path.clone(), url })
    }

    pub fn init(path: &PathBuf) -> Result<Self> {
        let inner = GixRepository::init(path)?;
        let id = RepositoryId::new();
        Ok(Self { inner, id, path: path.clone(), url: None })
    }
}

#[async_trait]
impl orca_core::Repository for Repository {
    fn id(&self) -> RepositoryId {
        self.id
    }

    fn path(&self) -> &PathBuf {
        &self.path
    }

    fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    async fn worktrees(&self) -> Result<Vec<WorktreeId>> {
        // TODO: Implement worktree listing
        Ok(vec![])
    }

    async fn discover(&self) -> Result<Vec<RepositoryId>> {
        // TODO: Implement repository discovery
        Ok(vec![])
    }
}